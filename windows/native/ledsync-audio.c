// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//
// ledsync-audio.exe: captures what the PC is playing (WASAPI loopback of the default output) or the
// default microphone (--mic) and writes it to stdout as raw 16-bit mono PCM at 48 kHz, which is what the
// LedSync analyser expects. Status lines go to stderr ("device <name>", "error <text>").
//
// - Any mix format is accepted: float or integer samples, any channel count, any sample rate (resampled).
// - When nothing is playing Windows delivers no loopback packets at all, so silence is generated to keep
//   the 50 frames per second going.
// - If the default output changes (headphones, HDMI, Bluetooth) or the device disappears, capture
//   restarts on the new default by itself.
// - Exits when stdout is closed (LedSync stopped or closed).
#define COBJMACROS
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <initguid.h>
#include <mmdeviceapi.h>
#include <audioclient.h>
#include <functiondiscoverykeys_devpkey.h>
#include <mmsystem.h>
#include <stdio.h>
#include <stdint.h>
#include <io.h>
#include <fcntl.h>

#define OUT_RATE 48000
#define OUT_CHUNK 480          /* 10 ms of output samples per write */

static HANDLE out;
static int16_t outBuf[OUT_CHUNK * 8];
static int outLen;
static double srcPos;          /* fractional read position for the resampler, in source frames */
static float lastSample;       /* previous source sample, for interpolation across packets */
static long long emitted;      /* output samples written since the stream (re)started */

static void status(const char *kind, const wchar_t *text) {
    char utf8[512];
    WideCharToMultiByte(CP_UTF8, 0, text, -1, utf8, sizeof utf8, NULL, NULL);
    fprintf(stderr, "%s %s\n", kind, utf8);
    fflush(stderr);
}

static int flushOut(void) {
    DWORD done;
    if (outLen == 0) return 1;
    if (!WriteFile(out, outBuf, outLen * 2, &done, NULL)) return 0;   /* LedSync closed the pipe */
    emitted += outLen;
    outLen = 0;
    return 1;
}

static int put(float v) {
    if (v > 1) v = 1;
    if (v < -1) v = -1;
    outBuf[outLen++] = (int16_t) (v * 32767);
    return outLen < OUT_CHUNK || flushOut();
}

/* Resamples a block of mono source samples to OUT_RATE (linear interpolation, state kept across calls). */
static int resample(const float *src, int n, int rate) {
    double step = (double) rate / OUT_RATE;
    while (srcPos < n) {
        int i = (int) srcPos;
        double f = srcPos - i;
        float a = i == 0 ? lastSample : src[i - 1];
        float b = src[i];
        if (!put((float) (a + (b - a) * f))) return 0;
        srcPos += step;
    }
    srcPos -= n;
    if (n > 0) lastSample = src[n - 1];
    return 1;
}

static int isFloat(const WAVEFORMATEX *wf) {
    if (wf->wFormatTag == WAVE_FORMAT_IEEE_FLOAT) return 1;
    if (wf->wFormatTag == WAVE_FORMAT_EXTENSIBLE)
        /* the subtype GUID carries the format tag in Data1 (KSDATAFORMAT_SUBTYPE_IEEE_FLOAT = 3) */
        return ((const WAVEFORMATEXTENSIBLE *) wf)->SubFormat.Data1 == WAVE_FORMAT_IEEE_FLOAT;
    return 0;
}

/* Mixes one frame of any format down to a mono float. */
static float mono(const BYTE *p, const WAVEFORMATEX *wf, int fl) {
    int ch = wf->nChannels, bits = wf->wBitsPerSample;
    float sum = 0;
    for (int c = 0; c < ch; c++) {
        if (fl && bits == 32) sum += ((const float *) p)[c];
        else if (fl && bits == 64) sum += (float) ((const double *) p)[c];
        else if (bits == 16) sum += ((const int16_t *) p)[c] / 32768.0f;
        else if (bits == 24) {
            const BYTE *s = p + c * 3;
            int32_t v = (int32_t) ((uint32_t) s[0] << 8 | (uint32_t) s[1] << 16 | (uint32_t) s[2] << 24);
            sum += v / 2147483648.0f;
        } else if (bits == 32) sum += ((const int32_t *) p)[c] / 2147483648.0f;
        else if (bits == 8) sum += (p[c] - 128) / 128.0f;
    }
    return sum / ch;
}

static int sameDefault(IMMDeviceEnumerator *en, EDataFlow flow, const wchar_t *id) {
    IMMDevice *d = NULL;
    LPWSTR now = NULL;
    int same = 1;
    if (SUCCEEDED(IMMDeviceEnumerator_GetDefaultAudioEndpoint(en, flow, eConsole, &d))) {
        if (SUCCEEDED(IMMDevice_GetId(d, &now))) {
            same = wcscmp(now, id) == 0;
            CoTaskMemFree(now);
        }
        IMMDevice_Release(d);
    }
    return same;
}

/* One capture session on the current default device. Returns 0 to quit, 1 to restart. */
static int capture(IMMDeviceEnumerator *en, int mic) {
    EDataFlow flow = mic ? eCapture : eRender;
    IMMDevice *dev = NULL;
    IAudioClient *client = NULL;
    IAudioCaptureClient *cap = NULL;
    WAVEFORMATEX *wf = NULL;
    LPWSTR id = NULL;
    float *tmp = NULL;
    int keep = 1;
    HRESULT hr = IMMDeviceEnumerator_GetDefaultAudioEndpoint(en, flow, eConsole, &dev);
    if (FAILED(hr)) {
        status("error", mic ? L"no microphone" : L"no audio output");
        /* still feed silence so the lights stay in sync mode; try again in a moment */
        LARGE_INTEGER f, t0, t;
        QueryPerformanceFrequency(&f);
        QueryPerformanceCounter(&t0);
        long long start = emitted;
        for (int i = 0; i < 100; i++) {
            Sleep(20);
            QueryPerformanceCounter(&t);
            long long due = (t.QuadPart - t0.QuadPart) * OUT_RATE / f.QuadPart;
            while (emitted + outLen - start < due) if (!put(0)) return 0;
            if (!flushOut()) return 0;
        }
        return 1;
    }
    IMMDevice_GetId(dev, &id);
    IPropertyStore *props = NULL;
    if (SUCCEEDED(IMMDevice_OpenPropertyStore(dev, STGM_READ, &props))) {
        PROPVARIANT name;
        PropVariantInit(&name);
        if (SUCCEEDED(IPropertyStore_GetValue(props, &PKEY_Device_FriendlyName, &name)) && name.vt == VT_LPWSTR)
            status("device", name.pwszVal);
        PropVariantClear(&name);
        IPropertyStore_Release(props);
    }
    hr = IMMDevice_Activate(dev, &IID_IAudioClient, CLSCTX_ALL, NULL, (void **) &client);
    if (SUCCEEDED(hr)) hr = IAudioClient_GetMixFormat(client, &wf);
    if (SUCCEEDED(hr))
        hr = IAudioClient_Initialize(client, AUDCLNT_SHAREMODE_SHARED, mic ? 0 : AUDCLNT_STREAMFLAGS_LOOPBACK,
                                     2000000 /* 200 ms buffer */, 0, wf, NULL);
    if (SUCCEEDED(hr)) hr = IAudioClient_GetService(client, &IID_IAudioCaptureClient, (void **) &cap);
    if (SUCCEEDED(hr)) hr = IAudioClient_Start(client);
    if (FAILED(hr)) {
        wchar_t msg[64];
        swprintf(msg, 64, L"capture failed 0x%08lx", (unsigned long) hr);
        status("error", msg);
        Sleep(1000);
        goto done;
    }

    int fl = isFloat(wf), block = wf->nBlockAlign, rate = (int) wf->nSamplesPerSec;
    tmp = (float *) malloc(sizeof(float) * rate);   /* one second of mono samples: more than any packet */
    srcPos = 0;
    lastSample = 0;
    LARGE_INTEGER freq, t0, now, lastPacket, lastCheck;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&t0);
    lastPacket = lastCheck = t0;
    long long startEmitted = emitted;

    for (;;) {
        Sleep(5);
        UINT32 packet = 0;
        hr = IAudioCaptureClient_GetNextPacketSize(cap, &packet);
        if (FAILED(hr)) break;   /* device invalidated: restart on the new default */
        while (packet > 0) {
            BYTE *data;
            UINT32 frames;
            DWORD flags;
            hr = IAudioCaptureClient_GetBuffer(cap, &data, &frames, &flags, NULL, NULL);
            if (FAILED(hr)) goto done;
            int n = (int) (frames < (UINT32) rate ? frames : (UINT32) rate);
            for (int i = 0; i < n; i++)
                tmp[i] = (flags & AUDCLNT_BUFFERFLAGS_SILENT) ? 0 : mono(data + (size_t) i * block, wf, fl);
            IAudioCaptureClient_ReleaseBuffer(cap, frames);
            if (!resample(tmp, n, rate)) { keep = 0; goto done; }
            QueryPerformanceCounter(&lastPacket);
            hr = IAudioCaptureClient_GetNextPacketSize(cap, &packet);
            if (FAILED(hr)) goto done;
        }
        QueryPerformanceCounter(&now);
        /* nothing playing: Windows sends nothing, so make the silence ourselves at the real rate */
        if (!mic && (now.QuadPart - lastPacket.QuadPart) * 1000 / freq.QuadPart > 40) {
            long long due = (now.QuadPart - t0.QuadPart) * OUT_RATE / freq.QuadPart;
            while (emitted + outLen - startEmitted < due) if (!put(0)) { keep = 0; goto done; }
        }
        if (!flushOut()) { keep = 0; goto done; }
        /* every 2 s: has the user picked another default device? */
        if ((now.QuadPart - lastCheck.QuadPart) > 2 * freq.QuadPart) {
            lastCheck = now;
            if (id && !sameDefault(en, flow, id)) break;
        }
    }
done:
    if (client) IAudioClient_Stop(client);
    if (cap) IAudioCaptureClient_Release(cap);
    if (client) IAudioClient_Release(client);
    if (wf) CoTaskMemFree(wf);
    if (id) CoTaskMemFree(id);
    if (dev) IMMDevice_Release(dev);
    free(tmp);
    return keep;
}

int main(int argc, char **argv) {
    int mic = argc > 1 && strcmp(argv[1], "--mic") == 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    _setmode(_fileno(stdout), _O_BINARY);
    /* the analyser runs in real time: give the capture thread priority over ordinary work */
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
    timeBeginPeriod(1);
    CoInitializeEx(NULL, COINIT_MULTITHREADED);
    IMMDeviceEnumerator *en = NULL;
    HRESULT hr = CoCreateInstance(&CLSID_MMDeviceEnumerator, NULL, CLSCTX_ALL, &IID_IMMDeviceEnumerator, (void **) &en);
    if (FAILED(hr)) {
        status("error", L"audio system not available");
        return 1;
    }
    while (capture(en, mic)) { }
    IMMDeviceEnumerator_Release(en);
    CoUninitialize();
    return 0;
}
