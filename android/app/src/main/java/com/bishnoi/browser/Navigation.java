package com.bishnoi.browser;

import java.net.URI;
import java.net.URLEncoder;
import java.io.UnsupportedEncodingException;
import java.util.Locale;

final class Navigation {
    private Navigation() {}

    static boolean isWeb(String input) {
        try {
            URI uri = new URI(input);
            return uri.getHost() != null && ("http".equalsIgnoreCase(uri.getScheme()) || "https".equalsIgnoreCase(uri.getScheme()));
        } catch (Exception ignored) { return false; }
    }

    static String resolve(String input, String engine) {
        String value = input.trim();
        if (value.isEmpty()) return null;
        if (value.contains("://")) return isWeb(value) ? value : null;
        if (!value.matches(".*\\s.*")) {
            String host = value.split("[/?#]", 2)[0].toLowerCase(Locale.ROOT);
            if ((host.contains(".") || host.equals("localhost") || host.startsWith("localhost:") || host.startsWith("[")) && isWeb("https://" + value)) return "https://" + value;
        }
        String base = "bing".equals(engine) ? "https://www.bing.com/search?q=" : "duckduckgo".equals(engine) ? "https://duckduckgo.com/?q=" : "https://www.google.com/search?q=";
        try { return base + URLEncoder.encode(value, "UTF-8"); }
        catch (UnsupportedEncodingException impossible) { throw new AssertionError(impossible); }
    }
}
