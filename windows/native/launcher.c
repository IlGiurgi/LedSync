// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//
// LedSync.exe: starts the bundled Java runtime inside this process (so Windows shows "LedSync" in the
// taskbar, in Task Manager and in the firewall prompt, not "Java") and runs com.ledsync.phone.DesktopMain.
// Layout next to the exe:  runtime\  (Java runtime)   app\*.jar  (LedSync and its libraries)
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <stdio.h>
#include <jni.h>

typedef jint (JNICALL *CreateJvm)(JavaVM **, void **, void *);

static void fail(const wchar_t *msg) {
    MessageBoxW(NULL, msg, L"LedSync", MB_ICONERROR | MB_OK);
}

static char *utf8(const wchar_t *w) {
    int n = WideCharToMultiByte(CP_UTF8, 0, w, -1, NULL, 0, NULL, NULL);
    char *s = (char *) malloc(n);
    WideCharToMultiByte(CP_UTF8, 0, w, -1, s, n, NULL, NULL);
    return s;
}

static DWORD WINAPI run(LPVOID unused) {
    wchar_t exe[MAX_PATH], dir[MAX_PATH], path[MAX_PATH * 2];
    GetModuleFileNameW(NULL, exe, MAX_PATH);
    wcscpy(dir, exe);
    wchar_t *slash = wcsrchr(dir, L'\\');
    if (slash) *slash = 0;

    swprintf(path, MAX_PATH * 2, L"%ls\\runtime\\bin", dir);
    SetDllDirectoryW(path);
    swprintf(path, MAX_PATH * 2, L"%ls\\runtime\\bin\\server\\jvm.dll", dir);
    HMODULE jvmDll = LoadLibraryW(path);
    if (!jvmDll) {
        fail(L"The Java runtime in the \"runtime\" folder is missing. Please reinstall LedSync.\n\n"
             L"Manca il runtime Java nella cartella \"runtime\". Reinstalla LedSync.");
        return 1;
    }
    CreateJvm create = (CreateJvm) GetProcAddress(jvmDll, "JNI_CreateJavaVM");
    if (!create) { fail(L"jvm.dll is not valid."); return 1; }

    char *d = utf8(dir), *e = utf8(exe);
    char cp[MAX_PATH * 6], home[MAX_PATH * 3], exeOpt[MAX_PATH * 3];
    snprintf(cp, sizeof cp, "-Djava.class.path=%s\\app\\LedSync.jar;%s\\app\\flatlaf.jar;%s\\app\\json.jar", d, d, d);
    snprintf(home, sizeof home, "-Dledsync.home=%s", d);
    snprintf(exeOpt, sizeof exeOpt, "-Dledsync.exe=%s", e);
    JavaVMOption opts[] = {
            {cp, NULL}, {home, NULL}, {exeOpt, NULL},
            {"-Xmx256m", NULL}, {"-XX:+UseSerialGC", NULL}, {"-Dsun.java2d.uiScale.enabled=true", NULL},
            {"-Dfile.encoding=UTF-8", NULL}, {"-Dstdout.encoding=UTF-8", NULL},
    };
    JavaVMInitArgs args;
    args.version = JNI_VERSION_10;
    args.nOptions = sizeof opts / sizeof opts[0];
    args.options = opts;
    args.ignoreUnrecognized = JNI_TRUE;
    JavaVM *vm;
    JNIEnv *env;
    if (create(&vm, (void **) &env, &args) != JNI_OK) { fail(L"Java could not start."); return 1; }

    jclass main = (*env)->FindClass(env, "com/ledsync/phone/DesktopMain");
    jmethodID mid = main ? (*env)->GetStaticMethodID(env, main, "main", "([Ljava/lang/String;)V") : NULL;
    if (!mid) {
        (*env)->ExceptionClear(env);
        fail(L"LedSync.jar is missing or damaged. Please reinstall LedSync.");
        return 1;
    }
    int argc = 0;
    wchar_t **argv = CommandLineToArgvW(GetCommandLineW(), &argc);
    jobjectArray jargs = (*env)->NewObjectArray(env, argc > 1 ? argc - 1 : 0,
                                                (*env)->FindClass(env, "java/lang/String"), NULL);
    for (int i = 1; i < argc; i++) {
        char *a = utf8(argv[i]);
        (*env)->SetObjectArrayElement(env, jargs, i - 1, (*env)->NewStringUTF(env, a));
        free(a);
    }
    (*env)->CallStaticVoidMethod(env, main, mid, jargs);
    int code = 0;
    if ((*env)->ExceptionCheck(env)) {
        (*env)->ExceptionDescribe(env);
        fail(L"LedSync stopped because of an error.");
        code = 1;
    }
    /* waits for the window and the sync threads to finish (DesktopMain calls System.exit on Exit) */
    (*vm)->DestroyJavaVM(vm);
    return code;
}

/* Java runs on its own thread with a roomy stack, like java.exe does, not on the process's first thread. */
int WINAPI wWinMain(HINSTANCE inst, HINSTANCE prev, PWSTR cmd, int show) {
    HANDLE t = CreateThread(NULL, 8 * 1024 * 1024, run, NULL, STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
    if (!t) return run(NULL);
    WaitForSingleObject(t, INFINITE);
    DWORD code = 0;
    GetExitCodeThread(t, &code);
    return (int) code;
}
