package com.bishnoi.browser;

public final class NavigationTest {
    private static void equal(Object actual, Object expected) {
        if (!java.util.Objects.equals(actual, expected)) throw new AssertionError(actual + " != " + expected);
    }
    public static void main(String[] args) {
        equal(Navigation.resolve("  café & C++  ", "google"), "https://www.google.com/search?q=caf%C3%A9+%26+C%2B%2B");
        equal(Navigation.resolve("example.com/path", "bing"), "https://example.com/path");
        equal(Navigation.resolve("hello world", "duckduckgo"), "https://duckduckgo.com/?q=hello+world");
        equal(Navigation.resolve("file:///secret", "google"), null);
        equal(Navigation.resolve("javascript://example.com", "google"), null);
        equal(Navigation.resolve(" ", "google"), null);
        equal(Navigation.isWeb("https://example.com"), true);
        equal(Navigation.isWeb("https://"), false);
        System.out.println("Navigation tests passed");
    }
}
