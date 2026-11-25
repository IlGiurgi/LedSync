// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import org.json.JSONArray;
import org.json.JSONObject;

import javax.swing.BorderFactory;
import javax.swing.Box;
import javax.swing.BoxLayout;
import javax.swing.JCheckBoxMenuItem;
import javax.swing.JComboBox;
import javax.swing.JComponent;
import javax.swing.JFrame;
import javax.swing.JLabel;
import javax.swing.JMenu;
import javax.swing.JMenuItem;
import javax.swing.JOptionPane;
import javax.swing.JPanel;
import javax.swing.JPopupMenu;
import javax.swing.JScrollPane;
import javax.swing.JSlider;
import javax.swing.JTabbedPane;
import javax.swing.ScrollPaneConstants;
import javax.swing.SwingUtilities;
import javax.swing.Timer;
import java.awt.BorderLayout;
import java.awt.Color;
import java.awt.Component;
import java.awt.Cursor;
import java.awt.Dimension;
import java.awt.FlowLayout;
import java.awt.Font;
import java.awt.GradientPaint;
import java.awt.Graphics;
import java.awt.Graphics2D;
import java.awt.GridLayout;
import java.awt.Image;
import java.awt.event.MouseAdapter;
import java.awt.event.MouseEvent;
import java.awt.geom.RoundRectangle2D;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** The LedSync window on Windows: start/stop, devices, effects, colours and settings. */
final class MainWindow extends JFrame {
    private final Settings st;
    private final Prefs prefs;
    private final Ui.PowerButton power;
    private final Ui.CenteredText status = new Ui.CenteredText(13f, Ui.TEXT_2);
    private final JLabel source = Ui.label("", 12f, Ui.TEXT_2, false);
    private final Ui.Bars bars = new Ui.Bars();
    private final JPanel deviceList = new JPanel();
    private final JPanel favRow = new JPanel(new FlowLayout(FlowLayout.LEFT, 0, 0));
    private final List<EffectTile> tiles = new ArrayList<>();
    private final List<GradientChip> chips = new ArrayList<>();
    private JPanel hueRow;
    /** Lights found by "Search network" and not added yet: key -> name. */
    private final LinkedHashMap<String, String> discovered = new LinkedHashMap<>();
    private final Map<String, String> discoveredKind = new java.util.HashMap<>();
    /** Added devices that answered WLED's JSON API. */
    private final java.util.Set<String> wledOk = java.util.concurrent.ConcurrentHashMap.newKeySet();
    private boolean searching;
    private int shownEffect = -1;
    private boolean shownRunning;
    private final Timer ticker;

    MainWindow(Settings st, List<Image> icons) {
        super("LedSync");
        this.st = st;
        this.prefs = st.prefs;
        setIconImages(icons);
        setDefaultCloseOperation(JFrame.DO_NOTHING_ON_CLOSE);
        getContentPane().setBackground(Ui.BG);
        power = new Ui.PowerButton(this::toggle);

        JPanel root = new JPanel(new BorderLayout(16, 0));
        root.setBackground(Ui.BG);
        root.setBorder(BorderFactory.createEmptyBorder(16, 18, 16, 18));
        root.add(header(), BorderLayout.NORTH);

        JPanel leftCol = new JPanel();
        leftCol.setOpaque(false);
        leftCol.setLayout(new BoxLayout(leftCol, BoxLayout.Y_AXIS));
        leftCol.add(Ui.left(heroCard()));
        leftCol.add(Box.createVerticalStrut(14));
        leftCol.add(Ui.left(devicesCard()));
        JScrollPane leftScroll = scroll(leftCol);
        leftScroll.setPreferredSize(new Dimension(380, 600));
        root.add(leftScroll, BorderLayout.WEST);

        JTabbedPane tabs = new JTabbedPane();
        tabs.putClientProperty("JTabbedPane.tabHeight", 42);
        tabs.setFont(tabs.getFont().deriveFont(Font.BOLD, 14f));
        tabs.addTab(L.t("Effetti", "Effects"), scroll(effectsTab()));
        tabs.addTab(L.t("Colori", "Colours"), scroll(coloursTab()));
        tabs.addTab(L.t("Regolazioni", "Settings"), scroll(settingsTab()));
        JPanel right = new JPanel(new BorderLayout());
        right.setOpaque(false);
        right.setBorder(BorderFactory.createEmptyBorder(10, 0, 0, 0));
        right.add(tabs);
        root.add(right, BorderLayout.CENTER);
        setContentPane(root);

        renderDevices();
        renderFavourites();
        refreshDeviceInfo();
        updateSelection();

        setMinimumSize(new Dimension(980, 640));
        setSize(new Dimension(1180, 820));
        setLocationRelativeTo(null);

        // 50 times a second: the power button, status line, visualiser and effect previews
        ticker = new Timer(20, e -> refresh());
        ticker.start();
        Engine.onEffectChanged = () -> SwingUtilities.invokeLater(this::updateSelection);
    }

    @Override public void dispose() {
        ticker.stop();
        super.dispose();
    }

    private static JScrollPane scroll(JComponent c) {
        Ui.Track holder = new Ui.Track();
        holder.add(c, BorderLayout.NORTH);
        JScrollPane sp = new JScrollPane(holder, ScrollPaneConstants.VERTICAL_SCROLLBAR_AS_NEEDED,
                ScrollPaneConstants.HORIZONTAL_SCROLLBAR_NEVER);
        sp.setBorder(BorderFactory.createEmptyBorder());
        sp.getViewport().setOpaque(false);
        sp.setOpaque(false);
        sp.getVerticalScrollBar().setUnitIncrement(24);
        return sp;
    }

    // ================================================================ header

    private JComponent header() {
        JPanel h = new JPanel(new BorderLayout(12, 0));
        h.setOpaque(false);
        h.setBorder(BorderFactory.createEmptyBorder(0, 2, 14, 2));
        List<Image> icons = getIconImages();
        JLabel logo = new JLabel(new javax.swing.ImageIcon(icons.get(icons.size() - 1).getScaledInstance(44, 44, Image.SCALE_SMOOTH)));
        h.add(logo, BorderLayout.WEST);
        JPanel titles = new JPanel();
        titles.setOpaque(false);
        titles.setLayout(new BoxLayout(titles, BoxLayout.Y_AXIS));
        titles.add(Ui.label("LedSync", 26f, Ui.TEXT, true));
        titles.add(Ui.label(L.t("Le tue luci a tempo con la musica del PC", "Your lights in time with your PC's music"), 13.5f, Ui.TEXT_2, false));
        h.add(titles, BorderLayout.CENTER);
        JPanel buttons = new JPanel(new FlowLayout(FlowLayout.RIGHT, 8, 8));
        buttons.setOpaque(false);
        buttons.add(Ui.pill(L.IT ? "IT" : "EN", false, this::chooseLanguage));
        buttons.add(Ui.pill(L.t("Come funziona", "How it works"), false, this::showGuide));
        h.add(buttons, BorderLayout.EAST);
        return h;
    }

    // ================================================================ left column

    private JComponent heroCard() {
        JPanel c = Ui.card();
        power.setAlignmentX(Component.CENTER_ALIGNMENT);
        c.add(power);
        c.add(Box.createVerticalStrut(10));
        status.setAlignmentX(Component.CENTER_ALIGNMENT);
        c.add(status);
        source.setAlignmentX(Component.CENTER_ALIGNMENT);
        c.add(source);
        c.add(Box.createVerticalStrut(12));
        bars.setAlignmentX(Component.CENTER_ALIGNMENT);
        bars.setMaximumSize(new Dimension(Integer.MAX_VALUE, 80));
        c.add(bars);
        return c;
    }

    private JComponent devicesCard() {
        JPanel c = Ui.card();
        c.add(Ui.sectionTitle(L.t("Dispositivi", "Devices")));
        c.add(Ui.left(Ui.label(L.t("Clicca un dispositivo per le sue opzioni.", "Click a device for its options."), 12f, Ui.TEXT_2, false)));
        c.add(Ui.gap(10));
        deviceList.setOpaque(false);
        deviceList.setLayout(new BoxLayout(deviceList, BoxLayout.Y_AXIS));
        deviceList.setAlignmentX(Component.LEFT_ALIGNMENT);
        c.add(deviceList);
        JPanel b = new JPanel(new GridLayout(1, 2, 8, 0));
        b.setOpaque(false);
        b.add(Ui.pill(L.t("Cerca in rete", "Search network"), false, this::discover));
        b.add(Ui.pill(L.t("Aggiungi IP", "Add IP"), false, this::askIp));
        b.setAlignmentX(Component.LEFT_ALIGNMENT);
        b.setMaximumSize(new Dimension(Integer.MAX_VALUE, 40));
        c.add(Ui.gap(6));
        c.add(b);
        return c;
    }

    private void renderDevices() {
        deviceList.removeAll();
        if (st.devices.isEmpty() && discovered.isEmpty()) {
            deviceList.add(Ui.left(Ui.wrapLabel(searching ? L.t("Cerco le luci in rete…", "Searching for lights…")
                    : L.t("Nessun dispositivo. Premi \"Cerca in rete\".", "No devices. Click \"Search network\"."), 13f, Ui.TEXT_2)));
            deviceList.add(Ui.gap(8));
        }
        for (String key : st.devices.keySet()) {
            String name = st.displayName(key);
            StringBuilder sub = new StringBuilder(st.kind(key)).append(" · ").append(ColorLight.hostOf(key));
            Integer fx = Tuning.deviceEffect.get(key);
            if (fx != null) sub.append(" · ").append(DirectEffects.NAMES[fx]);
            if (Tuning.flipped.contains(key)) sub.append(L.t(" · invertito", " · reversed"));
            Integer bri = Tuning.deviceBrightness.get(key);
            if (bri != null) sub.append(" · ").append(bri).append('%');
            DeviceRow r = new DeviceRow(true, name, sub.toString(), !Tuning.disabled.contains(key));
            r.click = () -> deviceMenu(key, name, r);
            r.toggle = on -> setDeviceOn(key, on);
            deviceList.add(r);
            deviceList.add(Ui.gap(8));
        }
        for (Map.Entry<String, String> e : discovered.entrySet()) {
            String key = e.getKey();
            if (st.devices.containsKey(key)) continue;
            String kind = discoveredKind.getOrDefault(key, "wled");
            String sub = key.startsWith("y:") ? L.t("Yeelight trovata · clicca per aggiungere", "Yeelight found · click to add")
                    : key.startsWith("g:") ? L.t("Govee trovata · clicca per aggiungere", "Govee found · click to add")
                    : key.startsWith("hb:") ? L.t("Bridge Philips Hue · clicca per associare", "Philips Hue bridge · click to pair")
                    : kind.equals("esphome") ? L.t("ESPHome trovato · clicca per aggiungere", "ESPHome found · click to add")
                    : kind.equals("esp") ? L.t("Dispositivo ESP trovato · clicca per aggiungere", "ESP device found · click to add")
                    : L.t("WLED trovato · clicca per aggiungere", "WLED found · click to add");
            DeviceRow r = new DeviceRow(false, e.getValue(), sub + " · " + ColorLight.hostOf(key.startsWith("hb:") ? key.substring(3) : key), false);
            r.click = () -> {
                if (key.startsWith("hb:")) pairHue(key.substring(3));
                else {
                    addDevice(key, e.getValue());
                    // not a WLED: its LED count cannot be read, so ask for it right away
                    if (kind.equals("esphome") || kind.equals("esp")) askLedCount(key, e.getValue(), kind.equals("esphome")
                            ? L.t("Ricorda: in ESPHome la luce deve essere accesa con l'effetto \"wled\".\n\n", "Remember: in ESPHome the light must be on with the \"wled\" effect.\n\n") : "");
                }
            };
            deviceList.add(r);
            deviceList.add(Ui.gap(8));
        }
        deviceList.revalidate();
        deviceList.repaint();
    }

    /** One device in the list: a dot, name and details, and an on/off switch for added ones. */
    private static final class DeviceRow extends JPanel {
        Runnable click;
        java.util.function.Consumer<Boolean> toggle;
        private final boolean added;

        DeviceRow(boolean added, String title, String subtitle, boolean on) {
            super(new BorderLayout(12, 0));
            this.added = added;
            setOpaque(false);
            setBorder(BorderFactory.createEmptyBorder(10, 12, 10, 12));
            JLabel dot = Ui.label(added ? (on ? "●" : "○") : "+", 16f, added ? Ui.GREEN : Ui.ACCENT, true);
            add(dot, BorderLayout.WEST);
            JPanel col = new JPanel();
            col.setOpaque(false);
            col.setLayout(new BoxLayout(col, BoxLayout.Y_AXIS));
            col.add(Ui.label(title, 14f, Ui.TEXT, true));
            col.add(Ui.label(subtitle, 12f, Ui.TEXT_2, false));
            add(col, BorderLayout.CENTER);
            if (added) add(new Ui.Switch(on, v -> { if (toggle != null) toggle.accept(v); }), BorderLayout.EAST);
            setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
            addMouseListener(new MouseAdapter() {
                @Override public void mouseClicked(MouseEvent e) { if (click != null) click.run(); }
            });
            setAlignmentX(Component.LEFT_ALIGNMENT);
            setMaximumSize(new Dimension(Integer.MAX_VALUE, getPreferredSize().height));
        }

        @Override protected void paintComponent(Graphics g) {
            Graphics2D g2 = Ui.smooth(g);
            RoundRectangle2D r = new RoundRectangle2D.Float(0.5f, 0.5f, getWidth() - 1, getHeight() - 1, 20, 20);
            if (added) {
                g2.setColor(Ui.CARD_2);
                g2.fill(r);
            } else {
                g2.setColor(new Color(255, 255, 255, 68));
                g2.setStroke(new java.awt.BasicStroke(1, java.awt.BasicStroke.CAP_BUTT, java.awt.BasicStroke.JOIN_ROUND, 1, new float[]{6, 4}, 0));
                g2.draw(r);
            }
            g2.dispose();
        }
    }

    private void deviceMenu(String key, String name, Component at) {
        JPopupMenu m = new JPopupMenu();
        m.add(item(L.t("Rinomina", "Rename"), () -> {
            String n = ask(L.t("Nuovo nome", "New name"), name);
            if (n == null) return;
            if (n.trim().isEmpty()) st.customNames.remove(key); else st.customNames.put(key, n.trim());
            st.saveDeviceSettings();
            renderDevices();
        }));
        Integer own = Tuning.deviceBrightness.get(key);
        m.add(item(L.t("Luminosità: ", "Brightness: ") + (own == null ? 100 : own) + "%", () -> askDeviceBrightness(key, name)));
        JMenu fx = new JMenu(L.t("Effetto: ", "Effect: ") + (Tuning.deviceEffect.containsKey(key)
                ? DirectEffects.NAMES[Tuning.deviceEffect.get(key)] : L.t("come gli altri", "same as the others")));
        fx.add(item(L.t("Come gli altri", "Same as the others"), () -> { Tuning.deviceEffect.remove(key); st.saveDeviceSettings(); renderDevices(); }));
        fx.addSeparator();
        for (int i = 0; i < DirectEffects.NAMES.length; i++) {
            int e = i;
            fx.add(item(DirectEffects.NAMES[i], () -> { Tuning.deviceEffect.put(key, e); st.saveDeviceSettings(); renderDevices(); }));
        }
        m.add(fx);
        if (!ColorLight.isColorKey(key)) {
            JCheckBoxMenuItem flip = new JCheckBoxMenuItem(L.t("Direzione invertita", "Reversed direction"), Tuning.flipped.contains(key));
            flip.addActionListener(e -> {
                if (!Tuning.flipped.remove(key)) Tuning.flipped.add(key);
                st.saveDeviceSettings();
                renderDevices();
            });
            m.add(flip);
            m.add(item(L.t("Numero di LED: ", "Number of LEDs: ") + (Tuning.ledCount.containsKey(key) ? Tuning.ledCount.get(key)
                    : L.t("automatico", "automatic")), () -> askLedCount(key, name)));
            m.add(item(L.t("Forma: ", "Shape: ") + (Tuning.matrixWidth.containsKey(key) ? L.t("griglia da ", "grid of ")
                    + Tuning.matrixWidth.get(key) + L.t(" colonne", " columns") : L.t("striscia", "strip")), () -> askMatrix(key, name)));
            m.add(item(L.t("Apri la pagina di WLED", "Open the WLED page"), () -> openUrl("http://" + key)));
        }
        if (key.startsWith("y:")) m.add(item(L.t("Prova luce (controlla il collegamento)", "Test light (check the connection)"),
                () -> testYeelight(key.substring(2), name)));
        m.addSeparator();
        m.add(item(L.t("Togli dispositivo", "Remove device"), () -> confirmRemove(key, name)));
        m.show(at, 40, at.getHeight() - 4);
    }

    private static JMenuItem item(String text, Runnable r) {
        JMenuItem i = new JMenuItem(text);
        i.addActionListener(e -> r.run());
        return i;
    }

    private String ask(String title, String initial) {
        Object v = JOptionPane.showInputDialog(this, title, "LedSync", JOptionPane.PLAIN_MESSAGE, null, null, initial);
        return v == null ? null : v.toString();
    }

    private void info(String msg) {
        JOptionPane.showMessageDialog(this, msg, "LedSync", JOptionPane.INFORMATION_MESSAGE);
    }

    private static void openUrl(String url) {
        try { java.awt.Desktop.getDesktop().browse(java.net.URI.create(url)); } catch (Exception ignored) { }
    }

    private void askIp() {
        String[] types = {L.t("WLED (o ESPHome, orologio…)", "WLED (or ESPHome, clock…)"), "Yeelight", "Govee", "Philips Hue (bridge)"};
        Object t = JOptionPane.showInputDialog(this, L.t("Che dispositivo è?", "What kind of device?"), "LedSync",
                JOptionPane.PLAIN_MESSAGE, null, types, types[0]);
        if (t == null) return;
        int type = java.util.Arrays.asList(types).indexOf(t);
        String[] hints = {"", L.t("\nServe \"Controllo LAN\" attivo nell'app Yeelight.", "\nNeeds \"LAN Control\" switched on in the Yeelight app."),
                L.t("\nServe \"LAN Control\" attivo per la luce nell'app Govee Home.", "\nNeeds \"LAN Control\" switched on for the light in the Govee Home app."),
                L.t("\nIndirizzo del bridge Hue: poi ti chiederò di premere il suo pulsante.", "\nAddress of the Hue bridge: you will then be asked to press its button.")};
        String ip = ask(L.t("Indirizzo IP (es. 192.168.1.50)", "IP address (e.g. 192.168.1.50)") + hints[type], "");
        if (ip == null || ip.trim().isEmpty()) return;
        ip = ip.trim();
        if (type == 0) addDevice(ip, null);
        else if (type == 1) addDevice("y:" + ip, null);
        else if (type == 2) addDevice("g:" + ip, null);
        else pairHue(ip);
    }

    private void addDevice(String key, String name) {
        st.devices.put(key, (name != null ? name : key) + "|");
        st.saveDevices();
        renderDevices();
        refreshDeviceInfo();
        restartIfRunning();
    }

    /** Device list changed while syncing: start again so the new list is used (takes a moment). */
    private void restartIfRunning() {
        if (!Engine.running) return;
        new Thread(() -> {
            Engine.stop();
            SwingUtilities.invokeLater(this::startSync);
        }).start();
    }

    private void pairHue(String bridge) {
        int ok = JOptionPane.showConfirmDialog(this,
                L.t("Premi il pulsante rotondo sul bridge Philips Hue, poi clicca OK entro 30 secondi.",
                        "Press the round button on the Philips Hue bridge, then click OK within 30 seconds."),
                L.t("Associa il bridge Hue", "Pair the Hue bridge"), JOptionPane.OK_CANCEL_OPTION, JOptionPane.INFORMATION_MESSAGE);
        if (ok != JOptionPane.OK_OPTION) return;
        new Thread(() -> {
            try {
                String user = HueLink.users.containsKey(bridge) ? HueLink.users.get(bridge) : HueLink.pair(bridge);
                Map<String, String> lights = HueLink.lights(bridge, user);
                SwingUtilities.invokeLater(() -> {
                    HueLink.users.put(bridge, user);
                    st.saveHueUsers();
                    discovered.remove("hb:" + bridge);
                    for (Map.Entry<String, String> l : lights.entrySet()) {
                        String key = "h:" + bridge + "#" + l.getKey();
                        if (!st.devices.containsKey(key)) st.devices.put(key, l.getValue() + "|");
                    }
                    st.saveDevices();
                    renderDevices();
                    restartIfRunning();
                    info(lights.isEmpty() ? L.t("Nessuna luce colorata sul bridge", "No colour lights on the bridge")
                            : lights.size() + L.t(" luci Hue aggiunte (spegni quelle che non vuoi)", " Hue lights added (switch off the ones you don't want)"));
                });
            } catch (Exception e) {
                SwingUtilities.invokeLater(() -> info("Hue: " + e.getMessage()));
            }
        }, "hue-pair").start();
    }

    private void setDeviceOn(String key, boolean on) {
        if (on) Tuning.disabled.remove(key);
        else Tuning.disabled.add(key);
        st.saveDeviceSettings();
        boolean running = Engine.running;
        new Thread(() -> {
            if (key.startsWith("y:")) { if (!running) YeelightLink.power(key.substring(2), on); }
            else if (key.startsWith("g:")) { if (!running) GoveeLink.power(key.substring(2), on); }
            else if (key.startsWith("h:")) {
                String[] p = key.substring(2).split("#", 2);
                if (!running && p.length == 2) HueLink.power(p[0], p[1], on);
            } else {
                try { Wled.post("http://" + key + "/json/state", "{\"on\":" + on + "}"); } catch (Exception ignored) { }
            }
        }, "power").start();
        renderDevices();
    }

    private void askDeviceBrightness(String key, String name) {
        Integer cur = Tuning.deviceBrightness.get(key);
        JSlider s = new JSlider(5, 100, cur == null ? 100 : cur);
        JLabel v = Ui.label(s.getValue() + "%", 20f, Ui.TEXT, true);
        s.addChangeListener(e -> {
            v.setText(s.getValue() + "%");
            if (s.getValue() >= 100) Tuning.deviceBrightness.remove(key); else Tuning.deviceBrightness.put(key, s.getValue());
        });
        JPanel p = new JPanel(new BorderLayout(0, 8));
        p.add(Ui.wrapLabel(L.t("In proporzione alla luminosità generale (100% = uguale alle altre).",
                "Relative to the overall brightness (100% = same as the others)."), 12.5f, Ui.TEXT_2), BorderLayout.NORTH);
        p.add(v, BorderLayout.CENTER);
        p.add(s, BorderLayout.SOUTH);
        JOptionPane.showMessageDialog(this, p, L.t("Luminosità di ", "Brightness of ") + name, JOptionPane.PLAIN_MESSAGE);
        st.saveDeviceSettings();
        renderDevices();
    }

    private void askLedCount(String key, String name) {
        askLedCount(key, name, "");
    }

    private void askLedCount(String key, String name, String note) {
        String v = ask(note + L.t("Quanti LED ha ", "How many LEDs does ") + name + L.t("? (vuoto = leggilo dal WLED)", " have? (empty = read it from WLED)"),
                Tuning.ledCount.containsKey(key) ? String.valueOf(Tuning.ledCount.get(key)) : "");
        if (v == null) return;
        int n = 0;
        try { n = Integer.parseInt(v.trim()); } catch (Exception ignored) { }
        if (n > 0 && n <= 2000) Tuning.ledCount.put(key, n); else Tuning.ledCount.remove(key);
        st.saveDeviceSettings();
        renderDevices();
        restartIfRunning();
    }

    private void askMatrix(String key, String name) {
        String v = ask(L.t("Se ", "If ") + name + L.t(" è una griglia (LED riga per riga dall'alto a sinistra), scrivi quante colonne ha.\nVuoto = striscia.",
                        " is a grid (LEDs row by row from the top left), enter how many columns it has.\nEmpty = strip."),
                Tuning.matrixWidth.containsKey(key) ? String.valueOf(Tuning.matrixWidth.get(key)) : "");
        if (v == null) return;
        int n = 0;
        try { n = Integer.parseInt(v.trim()); } catch (Exception ignored) { }
        if (n > 1 && n <= 200) Tuning.matrixWidth.put(key, n); else Tuning.matrixWidth.remove(key);
        st.saveDeviceSettings();
        renderDevices();
    }

    private void testYeelight(String ip, String name) {
        if (Engine.running) { info(L.t("Premi Ferma prima della prova", "Click Stop before the test")); return; }
        new Thread(() -> {
            String rep = YeelightLink.test(ip);
            SwingUtilities.invokeLater(() -> info(L.t("Prova ", "Test ") + name + "\n\n" + rep));
        }, "yeelight-test").start();
        info(L.t("Controllo in corso… la luce dovrebbe diventare rossa, poi verde, poi lampeggiare blu/rossa.",
                "Checking… the light should turn red, then green, then flash blue/red."));
    }

    private void confirmRemove(String key, String name) {
        int ok = JOptionPane.showConfirmDialog(this, L.t("Togliere ", "Remove ") + name + "?", "LedSync", JOptionPane.OK_CANCEL_OPTION);
        if (ok != JOptionPane.OK_OPTION) return;
        st.devices.remove(key);
        Tuning.disabled.remove(key);
        Tuning.flipped.remove(key);
        Tuning.ledCount.remove(key);
        Tuning.matrixWidth.remove(key);
        Tuning.deviceEffect.remove(key);
        Tuning.deviceBrightness.remove(key);
        st.customNames.remove(key);
        st.saveDeviceSettings();
        st.saveDevices();
        renderDevices();
        restartIfRunning();
    }

    /** Reads name and LED count of every added WLED, one thread each so a light that is off holds up nothing. */
    private void refreshDeviceInfo() {
        for (String ip : new ArrayList<>(st.devices.keySet())) {
            if (ColorLight.isColorKey(ip)) continue;
            new Thread(() -> {
                JSONObject info = Wled.info(ip, 3000);
                if (info == null) return;
                wledOk.add(ip);
                String name = info.optString("name", ip);
                int leds = info.getJSONObject("leds").optInt("count", 0);
                SwingUtilities.invokeLater(() -> {
                    if (st.devices.containsKey(ip)) {
                        st.devices.put(ip, name + "|" + leds);
                        st.saveDevices();
                        renderDevices();
                    }
                });
            }, "info-" + ip).start();
        }
    }

    private void discover() {
        if (searching) return;
        searching = true;
        discovered.clear();
        renderDevices();
        Discovery.run((key, name, kind) -> SwingUtilities.invokeLater(() -> {
            if (key.startsWith("hb:") && HueLink.users.containsKey(key.substring(3))) return;
            discovered.put(key, name);
            discoveredKind.put(key, kind);
            renderDevices();
        }), () -> SwingUtilities.invokeLater(() -> {
            searching = false;
            boolean any = false;
            for (String k : discovered.keySet()) if (!st.devices.containsKey(k)) any = true;
            renderDevices();
            if (!any) info(L.t("Nessuna nuova luce trovata. Puoi aggiungerla con \"Aggiungi IP\".\n\nSe Windows ha chiesto il permesso del firewall, consenti l'accesso alle reti private e riprova.",
                    "No new lights found. You can add one with \"Add IP\".\n\nIf Windows asked for firewall permission, allow private networks and try again."));
        }));
    }

    // ================================================================ start / stop

    void toggle() {
        if (Engine.running) {
            new Thread(Engine::stop, "stop").start();
            return;
        }
        if (st.devices.isEmpty() && Tuning.directMode) {
            info(L.t("Aggiungi prima un dispositivo: premi \"Cerca in rete\".", "Add a device first: click \"Search network\"."));
            return;
        }
        startSync();
    }

    void startSync() {
        if (Engine.running) return;
        Engine.status = "";
        Engine.start(new ArrayList<>(st.devices.keySet()), st.devices.isEmpty());
    }

    private void refresh() {
        boolean on = Engine.running;
        if (on != shownRunning) {
            shownRunning = on;
            power.on = on;
            power.repaint();
        }
        if (Tuning.directEffect != shownEffect) updateSelection();
        String s = Engine.status;
        String text = on || s.startsWith(L.t("Errore", "Error")) || s.startsWith(L.t("Fermato dopo", "Stopped after"))
                ? s : L.t("Pronto. Fai partire la musica e premi Avvia.", "Ready. Play some music and click Start.");
        status.show(text);
        String dev = Engine.audioDevice;
        String src = on && dev != null ? (Tuning.micMode ? L.t("Microfono: ", "Microphone: ") : L.t("Ascolto: ", "Listening to: ")) + dev : " ";
        if (!src.equals(source.getText())) source.setText(src);
        AudioAnalyzer a = on ? Engine.analyzer : null;
        bars.update(a);
        if (isShowing()) for (EffectTile t : tiles) t.step(a);
    }

    // ================================================================ effects tab

    private JComponent effectsTab() {
        JPanel p = new JPanel();
        p.setOpaque(false);
        p.setLayout(new BoxLayout(p, BoxLayout.Y_AXIS));
        p.setBorder(BorderFactory.createEmptyBorder(14, 4, 14, 8));

        JPanel fav = Ui.card();
        fav.add(Ui.sectionTitle(L.t("Preferiti", "Favourites")));
        fav.add(Ui.left(Ui.label(L.t("Salva l'effetto e i colori che ti piacciono. Clic destro per cancellare.",
                "Save the effect and colours you like. Right-click to delete."), 12f, Ui.TEXT_2, false)));
        fav.add(Ui.gap(10));
        favRow.setOpaque(false);
        favRow.setAlignmentX(Component.LEFT_ALIGNMENT);
        fav.add(favRow);
        p.add(fav);
        p.add(Box.createVerticalStrut(14));

        JPanel fx = Ui.card();
        fx.add(Ui.sectionTitle(L.t("Effetto", "Effect")));
        for (int c = 0; c < DirectEffects.CATEGORIES.length; c++) {
            fx.add(Ui.subTitle(DirectEffects.CATEGORY_NAMES[c]));
            JPanel grid = new JPanel(new GridLayout(0, 3, 10, 10));
            grid.setOpaque(false);
            grid.setAlignmentX(Component.LEFT_ALIGNMENT);
            for (int e : DirectEffects.CATEGORIES[c]) {
                EffectTile t = new EffectTile(e);
                tiles.add(t);
                grid.add(t);
            }
            fx.add(grid);
        }
        fx.add(Ui.subTitle(L.t("Automatico", "Automatic")));
        String[] cycle = {L.t("Cambio automatico effetto: spento", "Automatic effect change: off"),
                L.t("Cambia effetto ogni 15 s", "Change effect every 15 s"), L.t("Cambia effetto ogni 30 s", "Change effect every 30 s"),
                L.t("Cambia effetto ogni minuto", "Change effect every minute")};
        fx.add(combo(cycle, new int[]{0, 15, 30, 60}, Tuning.autoCycleSec, v -> { Tuning.autoCycleSec = v; prefs.put("auto_cycle", v); }));
        fx.add(Ui.gap(8));
        String[] off = {L.t("Spegni col silenzio: mai", "Stop on silence: never"), L.t("Ferma dopo 5 min di silenzio", "Stop after 5 min of silence"),
                L.t("Ferma dopo 15 min di silenzio", "Stop after 15 min of silence"), L.t("Ferma dopo 30 min di silenzio", "Stop after 30 min of silence")};
        fx.add(combo(off, new int[]{0, 5, 15, 30}, Tuning.autoOffMin, v -> { Tuning.autoOffMin = v; prefs.put("auto_off", v); }));
        p.add(fx);
        return p;
    }

    private static JComponent combo(String[] labels, int[] values, int current, java.util.function.IntConsumer changed) {
        JComboBox<String> c = new JComboBox<>(labels);
        for (int i = 0; i < values.length; i++) if (values[i] == current) c.setSelectedIndex(i);
        c.addActionListener(e -> changed.accept(values[Math.max(0, c.getSelectedIndex())]));
        c.setAlignmentX(Component.LEFT_ALIGNMENT);
        c.setMaximumSize(new Dimension(420, 34));
        return c;
    }

    private void selectEffect(int index) {
        Tuning.directEffect = index;
        prefs.put("d_effect", index);
        if (!Tuning.directMode) {
            Tuning.directMode = true;
            prefs.put("mode_direct", true);
            if (wledSwitch != null) wledSwitch.setOn(false);
            if (wledBox != null) wledBox.setVisible(false);
        }
        updateSelection();
    }

    private void updateSelection() {
        shownEffect = Tuning.directEffect;
        for (EffectTile t : tiles) t.repaint();
        for (GradientChip c : chips) c.repaint();
        if (hueRow != null) hueRow.setVisible(Tuning.directEffect == DirectEffects.PULSE);
    }

    /** An effect: name, description and a small live preview strip. */
    private final class EffectTile extends JComponent {
        private static final int LEDS = 30;
        private final int effect;
        private final DirectEffects fx = new DirectEffects();
        private final byte[] px = new byte[LEDS * 3];
        private boolean lit;

        EffectTile(int effect) {
            this.effect = effect;
            setPreferredSize(new Dimension(190, 84));
            setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
            setToolTipText(DirectEffects.DESCRIPTIONS[effect]);
            addMouseListener(new MouseAdapter() {
                @Override public void mouseClicked(MouseEvent e) { selectEffect(EffectTile.this.effect); }
            });
        }

        void step(AudioAnalyzer a) {
            if (a != null) {
                fx.update(a);
                fx.render(effect, LEDS, Tuning.hue, px);
                lit = true;
                repaint();
            } else if (lit) {
                lit = false;
                repaint();
            }
        }

        @Override protected void paintComponent(Graphics g) {
            Graphics2D g2 = Ui.smooth(g);
            int w = getWidth(), h = getHeight();
            boolean sel = Tuning.directEffect == effect;
            RoundRectangle2D r = new RoundRectangle2D.Float(1, 1, w - 2, h - 2, 22, 22);
            if (sel) {
                g2.setPaint(new GradientPaint(0, 0, new Color(0x8B5CF6 | 0x55000000, true), w, h, new Color(0xEC4899 | 0x55000000, true)));
                g2.fill(r);
                g2.setColor(Ui.ACCENT);
                g2.setStroke(new java.awt.BasicStroke(2));
                g2.draw(r);
            } else {
                g2.setColor(Ui.CARD_2);
                g2.fill(r);
                g2.setColor(new Color(255, 255, 255, 34));
                g2.draw(r);
            }
            g2.setColor(Ui.TEXT);
            g2.setFont(getFont().deriveFont(Font.BOLD, 14f));
            g2.drawString(fit(g2, DirectEffects.NAMES[effect], w - 26), 13, 25);
            g2.setColor(Ui.TEXT_2);
            g2.setFont(getFont().deriveFont(Font.PLAIN, 12f));
            g2.drawString(fit(g2, DirectEffects.DESCRIPTIONS[effect], w - 26), 13, 44);
            // the strip: live with the music, otherwise the colours of the effect, dimmed
            float sx = 13, sw = w - 26, sy = h - 22, sh = 8;
            float lw = sw / LEDS;
            for (int i = 0; i < LEDS; i++) {
                Color c;
                if (lit) c = new Color(gamma(px[i * 3]), gamma(px[i * 3 + 1]), gamma(px[i * 3 + 2]));
                else {
                    int col = DirectEffects.previewColor(effect, i / (LEDS - 1.0));
                    c = new Color((col >> 16 & 255) / 3, (col >> 8 & 255) / 3, (col & 255) / 3);
                }
                g2.setColor(c);
                g2.fill(new RoundRectangle2D.Float(sx + i * lw, sy, Math.max(1, lw - 1.5f), sh, 3, 3));
            }
            g2.dispose();
        }
    }

    private static final int[] GAMMA = new int[256];
    static {
        for (int i = 0; i < 256; i++) GAMMA[i] = (int) Math.round(255 * Math.pow(i / 255.0, 0.55));
    }

    private static int gamma(byte b) {
        return GAMMA[b & 255];
    }

    private static String fit(Graphics2D g2, String s, int width) {
        java.awt.FontMetrics fm = g2.getFontMetrics();
        if (fm.stringWidth(s) <= width) return s;
        while (s.length() > 1 && fm.stringWidth(s + "…") > width) s = s.substring(0, s.length() - 1);
        return s + "…";
    }

    private void renderFavourites() {
        favRow.removeAll();
        {
            JSONArray favs = st.favourites();
            for (int i = 0; i < favs.length(); i++) {
                JSONObject f = favs.optJSONObject(i);
                if (f == null) continue;
                int index = i;
                javax.swing.JButton chip = Ui.pill(f.optString("name", L.t("Preferito", "Favourite")), false, () -> {
                    st.applyFavourite(f);
                    rebuild();
                });
                chip.addMouseListener(new MouseAdapter() {
                    @Override public void mouseReleased(MouseEvent e) {
                        if (!e.isPopupTrigger() && !SwingUtilities.isRightMouseButton(e)) return;
                        int ok = JOptionPane.showConfirmDialog(MainWindow.this, L.t("Cancellare \"", "Delete \"") + f.optString("name") + "\"?",
                                "LedSync", JOptionPane.OK_CANCEL_OPTION);
                        if (ok == JOptionPane.OK_OPTION) {
                            st.deleteFavourite(index);
                            renderFavourites();
                        }
                    }
                });
                favRow.add(chip);
                favRow.add(Box.createHorizontalStrut(8));
            }
        }
        favRow.add(Ui.pill(L.t("+ Salva attuale", "+ Save current"), true, () -> {
            String n = ask(L.t("Nome del preferito (es. Festa, Relax, Film)", "Favourite name (e.g. Party, Relax, Movie)"), DirectEffects.NAMES[Tuning.directEffect]);
            if (n == null) return;
            st.saveFavourite(n.trim().isEmpty() ? L.t("Preferito", "Favourite") : n.trim());
            renderFavourites();
        }));
        favRow.revalidate();
        favRow.repaint();
    }

    /** After loading a favourite every control must show the new values: build the window again. */
    private void rebuild() {
        Runnable r = onRebuild;
        if (r != null) r.run();
    }

    Runnable onRebuild;

    // ================================================================ colours tab

    private JComponent coloursTab() {
        JPanel p = new JPanel();
        p.setOpaque(false);
        p.setLayout(new BoxLayout(p, BoxLayout.Y_AXIS));
        p.setBorder(BorderFactory.createEmptyBorder(14, 4, 14, 8));
        JPanel c = Ui.card();
        c.add(Ui.sectionTitle(L.t("Colori", "Colours")));
        JPanel grid = new JPanel(new GridLayout(0, 5, 10, 10));
        grid.setOpaque(false);
        grid.setAlignmentX(Component.LEFT_ALIGNMENT);
        for (int g = 0; g < DirectEffects.GRADIENT_NAMES.length; g++) {
            GradientChip chip = new GradientChip(g);
            chips.add(chip);
            grid.add(chip);
        }
        c.add(grid);
        c.add(Ui.gap(10));
        hueRow = Ui.slider(L.t("Colore della pulsazione", "Pulse colour"), 0, 359, Tuning.hue, v -> v + "°",
                v -> { Tuning.hue = v; prefs.put("d_hue", v); });
        c.add(hueRow);
        c.add(Ui.slider(L.t("Luminosità", "Brightness"), 1, 100, (int) Math.round(Tuning.brightness * 100), v -> v + "%", v -> {
            Tuning.brightness = v / 100.0;
            prefs.put("app_bri", v);
            if (!Tuning.directMode) sendWledDebounced("{\"on\":true,\"bri\":" + Math.round(v * 2.55) + "}");
        }));
        c.add(Ui.toggleRow(L.t("Colori a tempo (cambiano a ogni battito)", "Colours on the beat (change every beat)"), Tuning.beatColors,
                on -> { Tuning.beatColors = on; prefs.put("beat_colors", on); }));
        p.add(c);
        return p;
    }

    private final class GradientChip extends JComponent {
        private final int index;

        GradientChip(int index) {
            this.index = index;
            setPreferredSize(new Dimension(110, 74));
            setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
            addMouseListener(new MouseAdapter() {
                @Override public void mouseClicked(MouseEvent e) {
                    Tuning.gradient = GradientChip.this.index;
                    prefs.put("d_gradient", GradientChip.this.index);
                    updateSelection();
                }
            });
        }

        @Override protected void paintComponent(Graphics g) {
            Graphics2D g2 = Ui.smooth(g);
            boolean sel = Tuning.gradient == index;
            int w = getWidth();
            if (sel) {
                g2.setColor(Color.WHITE);
                g2.setStroke(new java.awt.BasicStroke(2));
                g2.draw(new RoundRectangle2D.Float(1, 1, w - 2, getHeight() - 2, 20, 20));
            }
            Ui.paintGradient(g2, DirectEffects.GRADIENTS[index], 6, 6, w - 12, 38, 14);
            g2.setColor(sel ? Ui.TEXT : Ui.TEXT_2);
            g2.setFont(getFont().deriveFont(sel ? Font.BOLD : Font.PLAIN, 12.5f));
            String t = fit(g2, DirectEffects.GRADIENT_NAMES[index], w - 10);
            g2.drawString(t, (w - g2.getFontMetrics().stringWidth(t)) / 2, 62);
            g2.dispose();
        }
    }

    // ================================================================ settings tab

    private Ui.Switch wledSwitch;
    private JPanel wledBox;
    private final List<Integer> wledFxIds = new ArrayList<>();
    private JComboBox<String> wledFx;

    private JComponent settingsTab() {
        JPanel p = new JPanel();
        p.setOpaque(false);
        p.setLayout(new BoxLayout(p, BoxLayout.Y_AXIS));
        p.setBorder(BorderFactory.createEmptyBorder(14, 4, 14, 8));

        JPanel win = Ui.card();
        win.add(Ui.sectionTitle("Windows"));
        win.add(Ui.toggleRow(L.t("Avvia LedSync insieme a Windows (vicino all'orologio)", "Start LedSync with Windows (next to the clock)"),
                Autostart.isOn(), on -> {
                    if (!Autostart.set(on)) info(L.t("Non sono riuscito a cambiare l'avvio automatico.", "Could not change the automatic start."));
                }));
        win.add(Ui.toggleRow(L.t("Fai partire le luci appena LedSync si apre", "Start the lights as soon as LedSync opens"),
                prefs.getBool("auto_start_sync", false), on -> prefs.put("auto_start_sync", on)));
        win.add(Ui.toggleRow(L.t("Ascolta col microfono invece dell'audio del PC", "Listen with the microphone instead of the PC's audio"),
                Tuning.micMode, on -> {
                    Tuning.micMode = on;
                    prefs.put("mic_mode", on);
                    restartIfRunning();
                }));
        p.add(win);
        p.add(Box.createVerticalStrut(14));

        JPanel shape = Ui.card();
        shape.add(Ui.sectionTitle(L.t("Forma dell'effetto", "Effect shape")));
        shape.add(Ui.toggleRow(L.t("Specchia dal centro", "Mirror from the centre"), Tuning.mirror, on -> { Tuning.mirror = on; prefs.put("d_mirror", on); }));
        shape.add(Ui.toggleRow(L.t("Energy: mescola i colori", "Energy: blend colours"), Tuning.additive, on -> { Tuning.additive = on; prefs.put("d_additive", on); }));
        shape.add(Ui.slider(L.t("Sfocatura", "Blur"), 0, 10, Tuning.blur, String::valueOf, v -> { Tuning.blur = v; prefs.put("d_blur", v); }));
        shape.add(Ui.slider(L.t("Rotazione colori", "Colour roll"), 0, 10, Tuning.roll, v -> v == 0 ? L.t("ferma", "off") : String.valueOf(v),
                v -> { Tuning.roll = v; prefs.put("d_roll", v); }));
        shape.add(Ui.slider(L.t("Velocità di scorrimento", "Scroll speed"), 1, 10, Tuning.scrollSpeed, String::valueOf,
                v -> { Tuning.scrollSpeed = v; prefs.put("d_speed", v); }));
        p.add(shape);
        p.add(Box.createVerticalStrut(14));

        JPanel audio = Ui.card();
        audio.add(Ui.sectionTitle("Audio"));
        JPanel tuning = new JPanel();
        tuning.setOpaque(false);
        tuning.setLayout(new BoxLayout(tuning, BoxLayout.Y_AXIS));
        tuning.setAlignmentX(Component.LEFT_ALIGNMENT);
        buildTuningSliders(tuning);
        audio.add(tuning);
        audio.add(Ui.gap(8));
        javax.swing.JButton reset = Ui.pill(L.t("Ripristina valori audio", "Reset audio settings"), false, () -> {
            st.resetAudioTuning();
            tuning.removeAll();
            buildTuningSliders(tuning);
            tuning.revalidate();
        });
        reset.setAlignmentX(Component.LEFT_ALIGNMENT);
        audio.add(reset);
        p.add(audio);
        p.add(Box.createVerticalStrut(14));

        JPanel wled = Ui.card();
        wled.add(Ui.sectionTitle(L.t("Effetti di WLED", "WLED effects")));
        wled.add(Ui.left(Ui.wrapLabel(L.t("In alternativa agli effetti dell'app, il PC può mandare solo l'audio e lasciare l'effetto a WLED (Sound Reactive, Sync \"Receive\" porta 11988).",
                "Instead of the app's effects, the PC can send just the audio and let WLED run the effect (Sound Reactive, Sync \"Receive\" port 11988)."), 12.5f, Ui.TEXT_2)));
        wledBox = new JPanel();
        wledBox.setOpaque(false);
        wledBox.setLayout(new BoxLayout(wledBox, BoxLayout.Y_AXIS));
        wledBox.setAlignmentX(Component.LEFT_ALIGNMENT);
        wledBox.setVisible(!Tuning.directMode);
        JPanel sw = Ui.toggleRow(L.t("Usa gli effetti di WLED", "Use WLED's effects"), !Tuning.directMode, on -> {
            Tuning.directMode = !on;
            prefs.put("mode_direct", !on);
            wledBox.setVisible(on);
        });
        wledSwitch = (Ui.Switch) ((BorderLayout) sw.getLayout()).getLayoutComponent(BorderLayout.EAST);
        wled.add(sw);
        javax.swing.JButton load = Ui.pill(L.t("Carica effetti audio di WLED", "Load WLED audio effects"), false, this::loadWledEffects);
        load.setAlignmentX(Component.LEFT_ALIGNMENT);
        wledBox.add(load);
        wledBox.add(Ui.gap(8));
        wledFx = new JComboBox<>();
        wledFx.setAlignmentX(Component.LEFT_ALIGNMENT);
        wledFx.setMaximumSize(new Dimension(420, 34));
        wledFx.addActionListener(e -> {
            int i = wledFx.getSelectedIndex();
            if (i >= 0 && i < wledFxIds.size() && !fillingFx) sendWled("{\"seg\":{\"fx\":" + wledFxIds.get(i) + "}}");
        });
        wledBox.add(wledFx);
        wledBox.add(Ui.slider(L.t("Velocità effetto", "Effect speed"), 0, 255, prefs.getInt("wled_sx", 128), String::valueOf, v -> {
            prefs.put("wled_sx", v);
            sendWledDebounced("{\"seg\":{\"sx\":" + v + "}}");
        }));
        wledBox.add(Ui.slider(L.t("Intensità effetto", "Effect intensity"), 0, 255, prefs.getInt("wled_ix", 180), String::valueOf, v -> {
            prefs.put("wled_ix", v);
            sendWledDebounced("{\"seg\":{\"ix\":" + v + "}}");
        }));
        wled.add(wledBox);
        p.add(wled);
        return p;
    }

    private void buildTuningSliders(JPanel box) {
        box.add(Ui.slider(L.t("Reattività", "Responsiveness"), 0, 40, 50 - (int) Tuning.rangeDb, v -> Math.round(v * 2.5) + "%",
                v -> { Tuning.rangeDb = 50 - v; prefs.put("t_range", 50 - v); }));
        box.add(Ui.slider(L.t("Bassi", "Bass"), 0, 24, (int) Tuning.bassDb + 12, v -> signedDb(v - 12),
                v -> { Tuning.bassDb = v - 12; prefs.put("t_bass", v - 12); }));
        box.add(Ui.slider(L.t("Medi", "Mids"), 0, 24, (int) Tuning.midDb + 12, v -> signedDb(v - 12),
                v -> { Tuning.midDb = v - 12; prefs.put("t_mid", v - 12); }));
        box.add(Ui.slider(L.t("Alti", "Highs"), 0, 24, (int) Tuning.trebleDb + 12, v -> signedDb(v - 12),
                v -> { Tuning.trebleDb = v - 12; prefs.put("t_treble", v - 12); }));
        box.add(Ui.slider(L.t("Soglia rumore", "Noise gate"), 0, 150, (int) Tuning.gate, v -> Math.round(v / 2.55) + "%",
                v -> { Tuning.gate = v; prefs.put("t_gate", v); }));
        box.add(Ui.slider(L.t("Scia", "Trail"), 50, 95, (int) Math.round(Tuning.decay * 100),
                v -> v <= 60 ? L.t("corta", "short") : (v >= 88 ? L.t("lunga", "long") : L.t("media", "medium")),
                v -> { Tuning.decay = v / 100.0; prefs.put("t_decay", v); }));
        box.add(Ui.slider(L.t("Sensibilità battito", "Beat sensitivity"), 0, 90, 200 - (int) Math.round(Tuning.beatRatio * 100),
                v -> Math.round(v / 0.9) + "%", v -> { Tuning.beatRatio = (200 - v) / 100.0; prefs.put("t_beat", 200 - v); }));
        box.add(Ui.slider(L.t("Ritardo luci (casse Bluetooth)", "Light delay (Bluetooth speakers)"), 0, 50, Tuning.delayMs / 10, v -> (v * 10) + " ms",
                v -> { Tuning.delayMs = v * 10; prefs.put("t_delay", v * 10); }));
    }

    private static String signedDb(int db) {
        return (db > 0 ? "+" : "") + db + " dB";
    }

    private boolean fillingFx;

    private void loadWledEffects() {
        List<String> hosts = wledHosts();
        if (hosts.isEmpty()) { info(L.t("Nessun WLED raggiungibile", "No WLED reachable")); return; }
        new Thread(() -> {
            try {
                Object[] r = Wled.audioEffects(hosts.get(0));
                @SuppressWarnings("unchecked") List<Integer> ids = (List<Integer>) r[0];
                @SuppressWarnings("unchecked") List<String> labels = (List<String>) r[1];
                int cur = (int) r[2];
                SwingUtilities.invokeLater(() -> {
                    fillingFx = true;
                    wledFxIds.clear();
                    wledFxIds.addAll(ids);
                    wledFx.removeAllItems();
                    for (String l : labels) wledFx.addItem(l);
                    int idx = ids.indexOf(cur);
                    if (idx >= 0) wledFx.setSelectedIndex(idx);
                    fillingFx = false;
                    info(ids.size() + L.t(" effetti audio trovati", " audio effects found"));
                });
            } catch (Exception e) {
                SwingUtilities.invokeLater(() -> info(L.t("WLED non raggiungibile: ", "WLED not reachable: ") + e.getMessage()));
            }
        }, "wled-effects").start();
    }

    private List<String> wledHosts() {
        List<String> out = new ArrayList<>();
        for (String k : st.devices.keySet()) if (wledOk.contains(k)) out.add(k);
        return out;
    }

    private void sendWled(String json) {
        List<String> hosts = wledHosts();
        new Thread(() -> {
            for (String h : hosts) {
                try { Wled.post("http://" + h + "/json/state", json); } catch (Exception ignored) { }
            }
        }, "wled-send").start();
    }

    private final Map<String, Timer> pendingSends = new java.util.HashMap<>();

    /** Slider moves fire many events: only send the last value after 150 ms of quiet. */
    private void sendWledDebounced(String json) {
        String key = json.substring(0, Math.min(json.length(), 12));
        Timer old = pendingSends.remove(key);
        if (old != null) old.stop();
        Timer t = new Timer(150, e -> { pendingSends.remove(key); sendWled(json); });
        t.setRepeats(false);
        pendingSends.put(key, t);
        t.start();
    }

    // ================================================================ language & guide

    private void chooseLanguage() {
        String cur = prefs.getString("lang", "");
        String[] codes = {"", "it", "en"};
        String[] labels = {L.t("Automatica (lingua di Windows)", "Automatic (Windows language)"), "Italiano", "English"};
        int at = java.util.Arrays.asList(codes).indexOf(cur);
        Object v = JOptionPane.showInputDialog(this, L.t("Lingua", "Language"), "LedSync", JOptionPane.PLAIN_MESSAGE, null, labels, labels[Math.max(0, at)]);
        if (v == null) return;
        String code = codes[java.util.Arrays.asList(labels).indexOf(v)];
        if (code.equals(cur)) return;
        prefs.put("lang", code);
        info(L.t("La nuova lingua si vede al prossimo avvio di LedSync.", "The new language shows the next time LedSync starts."));
    }

    void showGuide() {
        info(L.t("Come funziona\n\n"
                        + "1. Premi \"Cerca in rete\": LedSync trova da solo WLED, Yeelight, Govee e il bridge Philips Hue. Se una luce non compare, usa \"Aggiungi IP\".\n"
                        + "    PC e luci devono essere sulla stessa rete di casa. Se Windows chiede il permesso del firewall, consenti le reti private.\n\n"
                        + "2. Prepara le luci (una volta sola):\n"
                        + "    • WLED: niente da fare.\n"
                        + "    • Yeelight: nell'app Yeelight attiva \"Controllo LAN\".\n"
                        + "    • Govee: nell'app Govee Home attiva \"LAN Control\".\n"
                        + "    • Philips Hue: aggiungi il bridge e premi il suo pulsante quando te lo chiedo.\n\n"
                        + "3. Fai partire la musica (Spotify, YouTube, giochi, film: qualsiasi cosa suoni sul PC) e premi Avvia.\n\n"
                        + "Chiudendo la finestra LedSync resta acceso vicino all'orologio: clic destro sull'icona per fermarlo o uscire.",
                "How it works\n\n"
                        + "1. Click \"Search network\": LedSync finds WLED, Yeelight, Govee and the Philips Hue bridge by itself. If a light is missing, use \"Add IP\".\n"
                        + "    PC and lights must be on the same home network. If Windows asks for firewall permission, allow private networks.\n\n"
                        + "2. Prepare your lights (only once):\n"
                        + "    • WLED: nothing to do.\n"
                        + "    • Yeelight: enable \"LAN Control\" in the Yeelight app.\n"
                        + "    • Govee: enable \"LAN Control\" in the Govee Home app.\n"
                        + "    • Philips Hue: add the bridge and press its button when asked.\n\n"
                        + "3. Play some music (Spotify, YouTube, games, films: anything playing on the PC) and click Start.\n\n"
                        + "Closing the window keeps LedSync running next to the clock: right-click its icon to stop it or exit."));
    }
}
