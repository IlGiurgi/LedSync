// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import com.formdev.flatlaf.FlatDarkLaf;

import javax.imageio.ImageIO;
import javax.swing.JFrame;
import javax.swing.SwingUtilities;
import javax.swing.UIManager;
import java.awt.AWTException;
import java.awt.Image;
import java.awt.MenuItem;
import java.awt.PopupMenu;
import java.awt.SystemTray;
import java.awt.TrayIcon;
import java.awt.event.WindowAdapter;
import java.awt.event.WindowEvent;
import java.io.File;
import java.io.FileOutputStream;
import java.io.PrintStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.util.ArrayList;
import java.util.List;

/**
 * Entry point of LedSync for Windows: one instance only, the window, and the icon next to the clock
 * (start/stop, next effect, open, exit). "--tray" (used when starting with Windows) opens just the icon.
 */
public final class DesktopMain {
    /** Local port used only to tell an already running LedSync to show its window. */
    private static final int INSTANCE_PORT = 47913;

    private static Prefs prefs;
    private static Settings settings;
    private static MainWindow window;
    private static List<Image> icons;
    private static TrayIcon tray;
    private static MenuItem trayToggle;

    private DesktopMain() { }

    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("--scan")) { Discovery.diagnose(); return; }
        boolean trayOnly = args.length > 0 && args[0].equals("--tray");
        if (!becomeTheOnlyInstance()) return;
        logToFile();
        prefs = new Prefs();
        L.init(prefs);              // before any effect name is built
        settings = new Settings(prefs);
        Engine.prefs = prefs;
        icons = new ArrayList<>();
        for (int s : new int[]{16, 24, 32, 48, 64, 128, 256}) {
            try { icons.add(ImageIO.read(DesktopMain.class.getResource("/icons/icon-" + s + ".png"))); } catch (Exception ignored) { }
        }
        SwingUtilities.invokeAndWait(() -> {
            UIManager.put("Component.arc", 14);
            UIManager.put("Button.arc", 999);
            UIManager.put("ScrollBar.width", 10);
            UIManager.put("ScrollBar.thumbArc", 999);
            UIManager.put("TabbedPane.selectedBackground", Ui.BG);
            UIManager.put("TabbedPane.background", Ui.BG);
            UIManager.put("TabbedPane.hoverColor", Ui.CARD);
            UIManager.put("TabbedPane.contentAreaColor", new java.awt.Color(0x262A36));
            UIManager.put("TabbedPane.underlineColor", Ui.ACCENT);
            UIManager.put("TabbedPane.inactiveUnderlineColor", Ui.ACCENT);
            UIManager.put("Slider.thumbColor", Ui.ACCENT_2);
            UIManager.put("Slider.trackValueColor", Ui.ACCENT);
            UIManager.put("Slider.focusedColor", new java.awt.Color(0x558B5CF6, true));
            UIManager.put("Panel.background", Ui.BG);
            UIManager.put("TitlePane.background", Ui.BG);
            UIManager.put("RootPane.background", Ui.BG);
            FlatDarkLaf.setup();
            buildWindow();
            setupTray();
            if (!trayOnly || tray == null) showWindow();
        });
        Engine.onStopped = () -> SwingUtilities.invokeLater(DesktopMain::updateTray);
        if (prefs.getBool("auto_start_sync", false) && !settings.devices.isEmpty()) {
            SwingUtilities.invokeLater(() -> { window.startSync(); updateTray(); });
        }
    }

    private static void buildWindow() {
        java.awt.Rectangle bounds = window != null ? window.getBounds() : null;
        boolean visible = window != null && window.isVisible();
        if (window != null) window.dispose();
        window = new MainWindow(settings, icons);
        if (bounds != null) window.setBounds(bounds);
        window.onRebuild = () -> SwingUtilities.invokeLater(() -> { buildWindow(); });
        window.addWindowListener(new WindowAdapter() {
            @Override public void windowClosing(WindowEvent e) {
                if (tray == null) { exit(); return; }
                window.setVisible(false);
                if (!prefs.getBool("tray_hint_seen", false)) {
                    prefs.put("tray_hint_seen", true);
                    tray.displayMessage("LedSync", L.t("LedSync resta acceso qui, vicino all'orologio. Clic destro sull'icona per fermarlo o uscire.",
                            "LedSync keeps running here, next to the clock. Right-click the icon to stop it or exit."), TrayIcon.MessageType.INFO);
                }
            }
        });
        if (visible) window.setVisible(true);
    }

    static void showWindow() {
        if (window.getExtendedState() == JFrame.ICONIFIED) window.setExtendedState(JFrame.NORMAL);
        window.setVisible(true);
        window.toFront();
        window.requestFocus();
    }

    private static void setupTray() {
        if (!SystemTray.isSupported()) return;
        PopupMenu menu = new PopupMenu();
        trayToggle = new MenuItem();
        trayToggle.addActionListener(e -> { window.toggle(); later(DesktopMain::updateTray); });
        MenuItem next = new MenuItem(L.t("Effetto successivo", "Next effect"));
        next.addActionListener(e -> Engine.nextEffect(prefs));
        MenuItem open = new MenuItem(L.t("Apri LedSync", "Open LedSync"));
        open.addActionListener(e -> showWindow());
        MenuItem quit = new MenuItem(L.t("Esci", "Exit"));
        quit.addActionListener(e -> exit());
        menu.add(trayToggle);
        menu.add(next);
        menu.addSeparator();
        menu.add(open);
        menu.add(quit);
        Image img = icons.isEmpty() ? new java.awt.image.BufferedImage(16, 16, java.awt.image.BufferedImage.TYPE_INT_ARGB) : icons.get(Math.min(2, icons.size() - 1));
        tray = new TrayIcon(img, "LedSync", menu);
        tray.setImageAutoSize(true);
        tray.addActionListener(e -> showWindow());   // double-click
        try {
            SystemTray.getSystemTray().add(tray);
        } catch (AWTException e) {
            tray = null;
            return;
        }
        updateTray();
        // keep the menu and tooltip in step with the window's button
        new javax.swing.Timer(500, e -> updateTray()).start();
    }

    private static boolean shownTrayRunning, trayInit;

    static void updateTray() {
        if (tray == null) return;
        boolean on = Engine.running;
        if (trayInit && on == shownTrayRunning) return;
        trayInit = true;
        shownTrayRunning = on;
        trayToggle.setLabel(on ? L.t("Ferma le luci", "Stop the lights") : L.t("Avvia le luci", "Start the lights"));
        tray.setToolTip(on ? L.t("LedSync: luci a tempo di musica", "LedSync: lights in time with the music") : L.t("LedSync: fermo", "LedSync: stopped"));
    }

    private static void later(Runnable r) {
        javax.swing.Timer t = new javax.swing.Timer(300, e -> r.run());
        t.setRepeats(false);
        t.start();
    }

    static void exit() {
        Engine.stop();
        if (tray != null) SystemTray.getSystemTray().remove(tray);
        System.exit(0);
    }

    /** True if this is the only LedSync; otherwise asks the running one to show itself and returns false. */
    private static boolean becomeTheOnlyInstance() {
        try {
            ServerSocket ss = new ServerSocket(INSTANCE_PORT, 4, InetAddress.getLoopbackAddress());
            Thread t = new Thread(() -> {
                while (true) {
                    try (Socket s = ss.accept()) {
                        if (s.getInputStream().read() == 'S') SwingUtilities.invokeLater(DesktopMain::showWindow);
                    } catch (Exception ignored) { }
                }
            }, "single-instance");
            t.setDaemon(true);
            t.start();
            return true;
        } catch (Exception e) {
            try (Socket s = new Socket(InetAddress.getLoopbackAddress(), INSTANCE_PORT)) {
                s.getOutputStream().write('S');
            } catch (Exception ignored) {
                return true;   // the port is taken by something else: just run
            }
            return false;
        }
    }

    /** Errors go to %APPDATA%\LedSync\log.txt (there is no console), kept small. */
    private static void logToFile() {
        if (System.getProperty("ledsync.home") == null) return;
        try {
            Prefs.DIR.mkdirs();
            File f = new File(Prefs.DIR, "log.txt");
            boolean append = f.length() < 512 * 1024;
            PrintStream ps = new PrintStream(new FileOutputStream(f, append), true, "UTF-8");
            ps.println("---- LedSync " + DesktopMain.class.getPackage().getImplementationVersion() + " " + new java.util.Date()
                    + " · Java " + System.getProperty("java.version") + " · " + System.getProperty("os.name"));
            System.setErr(ps);
            System.setOut(ps);
        } catch (Exception ignored) { }
    }
}
