// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import javax.swing.BorderFactory;
import javax.swing.Box;
import javax.swing.BoxLayout;
import javax.swing.JButton;
import javax.swing.JComponent;
import javax.swing.JLabel;
import javax.swing.JPanel;
import javax.swing.JSlider;
import javax.swing.SwingConstants;
import java.awt.BasicStroke;
import java.awt.BorderLayout;
import java.awt.Color;
import java.awt.Component;
import java.awt.Cursor;
import java.awt.Dimension;
import java.awt.Font;
import java.awt.GradientPaint;
import java.awt.Graphics;
import java.awt.Graphics2D;
import java.awt.LinearGradientPaint;
import java.awt.RenderingHints;
import java.awt.event.MouseAdapter;
import java.awt.event.MouseEvent;
import java.awt.geom.Path2D;
import java.awt.geom.RoundRectangle2D;
import java.util.function.Consumer;
import java.util.function.IntConsumer;
import java.util.function.IntFunction;

/** Palette and small custom widgets of the Windows window (same look as the phone app). */
final class Ui {
    private Ui() { }

    static final Color BG = new Color(0x0E1016);
    static final Color CARD = new Color(0x181B24);
    static final Color CARD_2 = new Color(0x222633);
    static final Color TEXT = new Color(0xEDEEF3);
    static final Color TEXT_2 = new Color(0x9AA0B4);
    static final Color ACCENT = new Color(0x8B5CF6);
    static final Color ACCENT_2 = new Color(0xEC4899);
    static final Color GREEN = new Color(0x34D399);

    static Graphics2D smooth(Graphics g) {
        Graphics2D g2 = (Graphics2D) g.create();
        g2.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
        g2.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
        return g2;
    }

    static JLabel label(String s, float size, Color c, boolean bold) {
        JLabel l = new JLabel(s);
        l.setForeground(c);
        l.setFont(l.getFont().deriveFont(bold ? Font.BOLD : Font.PLAIN, size));
        return l;
    }

    /** A label that wraps its text to the width it is given. */
    static JLabel wrapLabel(String s, float size, Color c) {
        JLabel l = label("<html>" + escape(s).replace("\n", "<br>") + "</html>", size, c, false);
        return l;
    }

    /** Centred text that wraps to the width it gets (the status line). */
    static final class CenteredText extends javax.swing.JTextPane {
        private final javax.swing.text.SimpleAttributeSet style = new javax.swing.text.SimpleAttributeSet();

        CenteredText(float size, Color c) {
            setEditable(false);
            setFocusable(false);
            setOpaque(false);
            setBorder(BorderFactory.createEmptyBorder());
            javax.swing.text.StyleConstants.setAlignment(style, javax.swing.text.StyleConstants.ALIGN_CENTER);
            javax.swing.text.StyleConstants.setFontFamily(style, getFont().getFamily());
            javax.swing.text.StyleConstants.setFontSize(style, Math.round(size));
            javax.swing.text.StyleConstants.setForeground(style, c);
        }

        void show(String text) {
            if (text.equals(getText())) return;
            setText(text);
            javax.swing.text.StyledDocument d = getStyledDocument();
            d.setParagraphAttributes(0, d.getLength(), style, true);
            d.setCharacterAttributes(0, d.getLength(), style, true);
            revalidate();
        }
    }

    static String escape(String s) {
        return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
    }

    /** A rounded card with a vertical stack of children. */
    static JPanel card() {
        JPanel p = new JPanel() {
            @Override protected void paintComponent(Graphics g) {
                Graphics2D g2 = smooth(g);
                g2.setColor(CARD);
                g2.fill(new RoundRectangle2D.Float(0, 0, getWidth(), getHeight(), 24, 24));
                g2.dispose();
            }
        };
        p.setOpaque(false);
        p.setLayout(new BoxLayout(p, BoxLayout.Y_AXIS));
        p.setBorder(BorderFactory.createEmptyBorder(16, 18, 18, 18));
        return p;
    }

    static JComponent left(JComponent c) {
        c.setAlignmentX(Component.LEFT_ALIGNMENT);
        return c;
    }

    static JLabel sectionTitle(String s) {
        JLabel l = label(s, 17f, TEXT, true);
        l.setBorder(BorderFactory.createEmptyBorder(0, 0, 8, 0));
        l.setAlignmentX(Component.LEFT_ALIGNMENT);
        return l;
    }

    static JLabel subTitle(String s) {
        JLabel l = label(s.toUpperCase(), 11.5f, ACCENT.brighter(), true);
        l.setBorder(BorderFactory.createEmptyBorder(14, 0, 4, 0));
        l.setAlignmentX(Component.LEFT_ALIGNMENT);
        return l;
    }

    static Component gap(int h) {
        Component c = Box.createVerticalStrut(h);
        ((JComponent) c).setAlignmentX(Component.LEFT_ALIGNMENT);
        return c;
    }

    /** A rounded button; primary = gradient background. */
    static JButton pill(String text, boolean primary, Runnable click) {
        JButton b = new JButton(text) {
            @Override protected void paintComponent(Graphics g) {
                Graphics2D g2 = smooth(g);
                RoundRectangle2D r = new RoundRectangle2D.Float(0.5f, 0.5f, getWidth() - 1, getHeight() - 1, getHeight(), getHeight());
                if (primary) {
                    g2.setPaint(new GradientPaint(0, 0, ACCENT, getWidth(), getHeight(), ACCENT_2));
                    g2.fill(r);
                } else {
                    g2.setColor(getModel().isRollover() ? new Color(0x2C3142) : CARD_2);
                    g2.fill(r);
                    g2.setColor(new Color(255, 255, 255, 30));
                    g2.draw(r);
                }
                g2.setColor(TEXT);
                g2.setFont(getFont());
                java.awt.FontMetrics fm = g2.getFontMetrics();
                String t = getText();
                g2.drawString(t, (getWidth() - fm.stringWidth(t)) / 2, (getHeight() - fm.getHeight()) / 2 + fm.getAscent());
                g2.dispose();
            }
        };
        b.setFont(b.getFont().deriveFont(Font.BOLD, 13f));
        b.setContentAreaFilled(false);
        b.setBorderPainted(false);
        b.setFocusPainted(false);
        b.setRolloverEnabled(true);
        b.setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
        java.awt.FontMetrics fm = b.getFontMetrics(b.getFont());
        b.setPreferredSize(new Dimension(fm.stringWidth(text) + 36, 36));
        if (click != null) b.addActionListener(e -> click.run());
        return b;
    }

    /** An on/off switch. */
    static final class Switch extends JComponent {
        private boolean on;
        private final Consumer<Boolean> changed;

        Switch(boolean on, Consumer<Boolean> changed) {
            this.on = on;
            this.changed = changed;
            setPreferredSize(new Dimension(44, 24));
            setMaximumSize(new Dimension(44, 24));
            setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
            addMouseListener(new MouseAdapter() {
                @Override public void mouseClicked(MouseEvent e) {
                    setOn(!Switch.this.on);
                    if (Switch.this.changed != null) Switch.this.changed.accept(Switch.this.on);
                }
            });
        }

        boolean isOn() { return on; }

        void setOn(boolean on) {
            this.on = on;
            repaint();
        }

        @Override protected void paintComponent(Graphics g) {
            Graphics2D g2 = smooth(g);
            int w = 40, h = 22, y = (getHeight() - h) / 2;
            g2.setColor(on ? ACCENT : new Color(255, 255, 255, 70));
            g2.fillRoundRect(0, y, w, h, h, h);
            g2.setColor(Color.WHITE);
            g2.fillOval(on ? w - h + 3 : 3, y + 3, h - 6, h - 6);
            g2.dispose();
        }
    }

    /** A row "text ............ [switch]". */
    static JPanel toggleRow(String text, boolean value, Consumer<Boolean> changed) {
        JPanel r = new JPanel(new BorderLayout(12, 0));
        r.setOpaque(false);
        r.setBorder(BorderFactory.createEmptyBorder(6, 0, 6, 0));
        r.add(wrapLabel(text, 13.5f, TEXT), BorderLayout.CENTER);
        r.add(new Switch(value, changed), BorderLayout.EAST);
        r.setAlignmentX(Component.LEFT_ALIGNMENT);
        r.setMaximumSize(new Dimension(Integer.MAX_VALUE, r.getPreferredSize().height + 4));
        return r;
    }

    /** "Name ........ value" over a slider. */
    static JPanel slider(String name, int min, int max, int value, IntFunction<String> fmt, IntConsumer changed) {
        JPanel p = new JPanel(new BorderLayout());
        p.setOpaque(false);
        p.setBorder(BorderFactory.createEmptyBorder(6, 0, 2, 0));
        JLabel n = label(name, 13.5f, TEXT, false);
        JLabel v = label(fmt.apply(value), 13.5f, TEXT_2, false);
        v.setHorizontalAlignment(SwingConstants.RIGHT);
        JPanel top = new JPanel(new BorderLayout());
        top.setOpaque(false);
        top.add(n, BorderLayout.WEST);
        top.add(v, BorderLayout.EAST);
        JSlider s = new JSlider(min, max, Math.max(min, Math.min(max, value)));
        s.setOpaque(false);
        s.addChangeListener(e -> {
            v.setText(fmt.apply(s.getValue()));
            changed.accept(s.getValue());
        });
        p.add(top, BorderLayout.NORTH);
        p.add(s, BorderLayout.CENTER);
        p.setAlignmentX(Component.LEFT_ALIGNMENT);
        p.setMaximumSize(new Dimension(Integer.MAX_VALUE, p.getPreferredSize().height));
        return p;
    }

    /** The round Start / Stop button. */
    static final class PowerButton extends JComponent {
        boolean on;

        PowerButton(Runnable click) {
            setPreferredSize(new Dimension(136, 136));
            setMaximumSize(new Dimension(136, 136));
            setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
            setToolTipText(L.t("Avvia / ferma", "Start / stop"));
            addMouseListener(new MouseAdapter() {
                @Override public void mouseClicked(MouseEvent e) { click.run(); }
            });
        }

        @Override protected void paintComponent(Graphics g) {
            Graphics2D g2 = smooth(g);
            int d = Math.min(getWidth(), getHeight()) - 4, x = (getWidth() - d) / 2, y = (getHeight() - d) / 2;
            if (on) {
                g2.setPaint(new GradientPaint(x, y, ACCENT, x + d, y + d, ACCENT_2));
                g2.fillOval(x, y, d, d);
            } else {
                g2.setColor(CARD_2);
                g2.fillOval(x, y, d, d);
                g2.setStroke(new BasicStroke(2.5f));
                g2.setColor(ACCENT);
                g2.drawOval(x + 1, y + 1, d - 2, d - 2);
            }
            int cx = getWidth() / 2, cy = getHeight() / 2 - 12;
            g2.setColor(Color.WHITE);
            if (on) g2.fillRoundRect(cx - 11, cy - 11, 22, 22, 5, 5);
            else {
                Path2D p = new Path2D.Float();
                p.moveTo(cx - 9, cy - 13);
                p.lineTo(cx + 14, cy);
                p.lineTo(cx - 9, cy + 13);
                p.closePath();
                g2.fill(p);
            }
            g2.setFont(getFont().deriveFont(Font.BOLD, 16f));
            String t = on ? L.t("Ferma", "Stop") : L.t("Avvia", "Start");
            java.awt.FontMetrics fm = g2.getFontMetrics();
            g2.drawString(t, cx - fm.stringWidth(t) / 2, cy + 22 + fm.getAscent() / 2);
            g2.dispose();
        }
    }

    /** 16-band visualiser of what the app hears, in the colours of the effect. */
    static final class Bars extends JComponent {
        private final int[] values = new int[16];

        Bars() {
            setPreferredSize(new Dimension(300, 80));
        }

        void update(AudioAnalyzer a) {
            if (a == null) java.util.Arrays.fill(values, 0);
            else System.arraycopy(a.lastBands, 0, values, 0, 16);
            repaint();
        }

        @Override protected void paintComponent(Graphics g) {
            Graphics2D g2 = smooth(g);
            float w = getWidth(), h = getHeight();
            float gap = w * 0.012f;
            float bw = (w - gap * 15) / 16f;
            for (int i = 0; i < 16; i++) {
                float x = i * (bw + gap);
                g2.setColor(new Color(255, 255, 255, 26));
                g2.fill(new RoundRectangle2D.Float(x, 0, bw, h, bw, bw));
                float bh = Math.max(bw, h * values[i] / 255f);
                int col = DirectEffects.previewColor(Tuning.directEffect, i / 15.0);
                g2.setColor(values[i] == 0 ? new Color(col & 0xFFFFFF | 0x33000000, true) : new Color(col));
                g2.fill(new RoundRectangle2D.Float(x, h - bh, bw, bh, bw, bw));
            }
            g2.dispose();
        }
    }

    /** A panel that always takes the width of the scroll pane around it (so cards and texts wrap instead of overflowing). */
    static final class Track extends JPanel implements javax.swing.Scrollable {
        Track() {
            super(new BorderLayout());
            setOpaque(false);
        }
        @Override public Dimension getPreferredScrollableViewportSize() { return getPreferredSize(); }
        @Override public int getScrollableUnitIncrement(java.awt.Rectangle r, int o, int d) { return 24; }
        @Override public int getScrollableBlockIncrement(java.awt.Rectangle r, int o, int d) { return r.height - 40; }
        @Override public boolean getScrollableTracksViewportWidth() { return true; }
        @Override public boolean getScrollableTracksViewportHeight() { return false; }
    }

    /** A swatch of a colour gradient. */
    static void paintGradient(Graphics2D g2, int[] stops, float x, float y, float w, float h, float arc) {
        float[] f = new float[stops.length];
        Color[] c = new Color[stops.length];
        for (int i = 0; i < stops.length; i++) {
            f[i] = stops.length == 1 ? 0 : i / (float) (stops.length - 1);
            c[i] = new Color(stops[i]);
        }
        g2.setPaint(new LinearGradientPaint(x, y, x + w, y, f, c));
        g2.fill(new RoundRectangle2D.Float(x, y, w, h, arc, arc));
    }
}
