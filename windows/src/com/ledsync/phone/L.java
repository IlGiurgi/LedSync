// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

/** Interface language (Windows version): chosen in the app ("lang" = it / en), otherwise the system language. */
final class L {
    private L() { }

    static boolean IT = "it".equals(java.util.Locale.getDefault().getLanguage());

    /** Called before any text is built (the effect names are built when their class loads). */
    static void init(Prefs p) {
        String lang = p.getString("lang", "");
        if ("it".equals(lang)) IT = true;
        else if ("en".equals(lang)) IT = false;
    }

    static String t(String it, String en) {
        return IT ? it : en;
    }
}
