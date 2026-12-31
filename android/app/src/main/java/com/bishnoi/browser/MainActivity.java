package com.bishnoi.browser;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.Bitmap;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.os.Environment;
import android.os.Message;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.webkit.CookieManager;
import android.webkit.URLUtil;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebStorage;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.Toast;
import java.util.ArrayList;

public class MainActivity extends Activity {
    private final ArrayList<WebView> tabs = new ArrayList<>();
    private final ArrayList<String> closed = new ArrayList<>();
    private final ArrayList<String> history = new ArrayList<>();
    private final ArrayList<String> bookmarks = new ArrayList<>();
    private int active = -1;
    private FrameLayout content;
    private EditText address;
    private Button tabsButton;
    private ValueCallback<Uri[]> fileCallback;
    private static final int FILE_REQUEST = 10;
    private static final String HOME = "about:blank";
    private static final String HOME_HTML = "<!doctype html><meta name='viewport' content='width=device-width,initial-scale=1'>"
            + "<style>body{min-height:100vh;box-sizing:border-box;margin:0;background:radial-gradient(ellipse at 50% 5%,#303030,#090909 70%);color:#f5f5f5;font:16px sans-serif;text-align:center;padding:25vh 20px}"
            + "h1{font-size:38px;margin:0}p{display:inline-block;color:#ccc;background:rgba(35,35,35,.75);border:1px solid #555;border-radius:16px;padding:18px;box-shadow:0 12px 30px #000}</style><h1>Bishnoi</h1><p>Search or enter an address above.</p>";

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setStatusBarColor(Color.rgb(12,12,12));
        getWindow().setNavigationBarColor(Color.rgb(12,12,12));
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.rgb(12,12,12));
        LinearLayout bar = new LinearLayout(this);
        bar.setGravity(Gravity.CENTER_VERTICAL);
        bar.setPadding(dp(6), dp(4), dp(6), dp(4));
        bar.setBackground(glassBackground());
        address = new EditText(this);
        address.setSingleLine(true);
        address.setBackground(glassBackground());
        address.setPadding(dp(12), 0, dp(12), 0);
        address.setTextColor(Color.WHITE);
        address.setHintTextColor(Color.LTGRAY);
        address.setHint("Search or enter address");
        address.setTextSize(15);
        address.setSelectAllOnFocus(true);
        address.setImeOptions(EditorInfo.IME_ACTION_GO);
        address.setOnEditorActionListener((v, action, event) -> {
            if (action == EditorInfo.IME_ACTION_GO || (event != null && event.getKeyCode() == KeyEvent.KEYCODE_ENTER && event.getAction() == KeyEvent.ACTION_UP)) {
                navigate(address.getText().toString()); return true;
            }
            return false;
        });
        bar.addView(address, new LinearLayout.LayoutParams(0, dp(50), 1));
        tabsButton = button("1", "Tabs", this::showTabs);
        bar.addView(tabsButton);
        bar.addView(button("⋮", "Menu", this::showMenu));
        root.addView(bar);
        content = new FrameLayout(this);
        root.addView(content, new LinearLayout.LayoutParams(-1, 0, 1));
        LinearLayout controls = new LinearLayout(this);
        controls.setBackground(glassBackground());
        controls.addView(button("‹", "Back", () -> { if (current().canGoBack()) current().goBack(); }), new LinearLayout.LayoutParams(0, dp(48), 1));
        controls.addView(button("›", "Forward", () -> { if (current().canGoForward()) current().goForward(); }), new LinearLayout.LayoutParams(0, dp(48), 1));
        controls.addView(button("⟳", "Reload", () -> current().reload()), new LinearLayout.LayoutParams(0, dp(48), 1));
        controls.addView(button("+", "New tab", () -> newTab(HOME)), new LinearLayout.LayoutParams(0, dp(48), 1));
        root.addView(controls);
        root.setOnApplyWindowInsetsListener((v, insets) -> {
            v.setPadding(insets.getSystemWindowInsetLeft(), insets.getSystemWindowInsetTop(),
                    insets.getSystemWindowInsetRight(), insets.getSystemWindowInsetBottom());
            return insets;
        });
        setContentView(root);
        String initial = getIntent().getDataString();
        newTab(initial != null && Navigation.isWeb(initial) ? initial : HOME);
    }

    private int dp(int value) { return Math.round(value * getResources().getDisplayMetrics().density); }
    private GradientDrawable glassBackground() {
        GradientDrawable background = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,
                new int[]{Color.rgb(43,43,43), Color.rgb(18,18,18)});
        background.setCornerRadius(dp(12));
        background.setStroke(dp(1), Color.rgb(70,70,70));
        return background;
    }
    private Button button(String text, String label, Runnable action) {
        Button b = new Button(this);
        b.setText(text); b.setTextColor(Color.WHITE); b.setTextSize(18); b.setAllCaps(false);
        b.setBackgroundColor(Color.TRANSPARENT); b.setMinWidth(dp(48)); b.setContentDescription(label);
        b.setOnClickListener(v -> action.run()); return b;
    }
    private WebView current() { return tabs.get(active); }
    private void refreshBar() {
        WebView view = current();
        String url = view.getUrl();
        if (!address.hasFocus()) address.setText(url != null && Navigation.isWeb(url) ? url : "");
        tabsButton.setText(String.valueOf(tabs.size()));
    }
    private void select(int index) {
        active = index;
        for (int i = 0; i < tabs.size(); i++) tabs.get(i).setVisibility(i == index ? View.VISIBLE : View.GONE);
        address.clearFocus(); refreshBar();
    }
    private WebView createTab() {
        WebView view = new WebView(this);
        WebSettings settings = view.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setSupportMultipleWindows(true);
        settings.setJavaScriptCanOpenWindowsAutomatically(false);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setBuiltInZoomControls(true);
        settings.setDisplayZoomControls(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        view.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest request) {
                Uri uri = request.getUrl();
                if (Navigation.isWeb(uri.toString())) return false;
                // Only user-initiated external links may open another app.
                if (request.isForMainFrame() && request.hasGesture()) {
                    try { startActivity(new Intent(Intent.ACTION_VIEW, uri).addCategory(Intent.CATEGORY_BROWSABLE)); }
                    catch (ActivityNotFoundException ignored) { Toast.makeText(MainActivity.this, "No app can open this link", Toast.LENGTH_SHORT).show(); }
                }
                return true;
            }
            @Override public void onPageStarted(WebView v, String url, Bitmap icon) { if (v == current()) refreshBar(); }
            @Override public void onPageFinished(WebView v, String url) {
                if (Navigation.isWeb(url) && (history.isEmpty() || !history.get(history.size()-1).equals(url))) history.add(url);
                if (v == current()) refreshBar();
            }
        });
        view.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onCreateWindow(WebView v, boolean dialog, boolean userGesture, Message result) {
                if (!userGesture) return false;
                WebView child = createTab();
                ((WebView.WebViewTransport) result.obj).setWebView(child);
                result.sendToTarget();
                return true;
            }
            @Override public boolean onShowFileChooser(WebView v, ValueCallback<Uri[]> callback, FileChooserParams params) {
                if (fileCallback != null) fileCallback.onReceiveValue(null);
                fileCallback = callback;
                try { startActivityForResult(params.createIntent(), FILE_REQUEST); return true; }
                catch (ActivityNotFoundException ex) { fileCallback = null; return false; }
            }
        });
        view.setDownloadListener((url, userAgent, disposition, mime, length) -> download(url, userAgent, disposition, mime));
        content.addView(view, new FrameLayout.LayoutParams(-1, -1));
        tabs.add(view); select(tabs.size()-1);
        return view;
    }
    private void newTab(String url) {
        WebView view = createTab();
        if (HOME.equals(url)) view.loadDataWithBaseURL(null, HOME_HTML, "text/html", "UTF-8", null);
        else view.loadUrl(url);
    }
    private void navigate(String input) {
        String url = Navigation.resolve(input, getPreferences(MODE_PRIVATE).getString("search", "google"));
        if (url == null) { Toast.makeText(this, "Enter a web address or search", Toast.LENGTH_SHORT).show(); return; }
        address.clearFocus();
        ((InputMethodManager)getSystemService(INPUT_METHOD_SERVICE)).hideSoftInputFromWindow(address.getWindowToken(), 0);
        current().loadUrl(url);
    }
    private void closeTab() {
        WebView old = current();
        String url = old.getUrl();
        if (url != null && Navigation.isWeb(url)) { closed.add(url); if (closed.size() > 20) closed.remove(0); }
        content.removeView(old); tabs.remove(active); old.destroy();
        if (tabs.isEmpty()) newTab(HOME); else select(Math.min(active, tabs.size()-1));
    }
    private void showTabs() {
        String[] names = new String[tabs.size()];
        for (int i = 0; i < tabs.size(); i++) {
            String title = tabs.get(i).getTitle();
            names[i] = (i == active ? "● " : "") + (title == null || title.isEmpty() ? "New tab" : title);
        }
        new AlertDialog.Builder(this).setTitle("Tabs").setItems(names, (dialog, which) -> select(which))
            .setPositiveButton("New tab", (d,w) -> newTab(HOME)).setNegativeButton("Close current", (d,w) -> closeTab()).show();
    }
    private void showMenu() {
        String[] items = {"New tab", "Close tab", "Reopen closed tab", "Duplicate tab", "Bookmark page", "Bookmarks", "History", "Find in page", "Zoom in", "Zoom out", "Search engine", "Downloads", "Share page", "Clear browsing data"};
        new AlertDialog.Builder(this).setTitle("Menu").setItems(items, (d, which) -> {
            switch (which) {
                case 0: newTab(HOME); break;
                case 1: closeTab(); break;
                case 2: if (!closed.isEmpty()) newTab(closed.remove(closed.size()-1)); else toast("No recently closed tabs"); break;
                case 3: String url = current().getUrl(); newTab(url != null && Navigation.isWeb(url) ? url : HOME); break;
                case 4: String page = current().getUrl(); if (page != null && Navigation.isWeb(page) && !bookmarks.contains(page)) { bookmarks.add(page); toast("Bookmarked"); } break;
                case 5: showEntries("Bookmarks", bookmarks); break;
                case 6: showEntries("History", history); break;
                case 7: find(); break;
                case 8: current().zoomIn(); break;
                case 9: current().zoomOut(); break;
                case 10: chooseSearch(); break;
                case 11: try { startActivity(new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS)); } catch (ActivityNotFoundException ex) { toast("Downloads unavailable"); } break;
                case 12: String link = current().getUrl(); if (link != null && Navigation.isWeb(link)) { Intent share = new Intent(Intent.ACTION_SEND); share.setType("text/plain"); share.putExtra(Intent.EXTRA_TEXT, link); startActivity(Intent.createChooser(share, "Share page")); } break;
                case 13: clearData(); break;
            }
        }).show();
    }
    private void showEntries(String title, ArrayList<String> entries) {
        if (entries.isEmpty()) { toast("No " + title.toLowerCase(java.util.Locale.ROOT)); return; }
        String[] values = new String[entries.size()];
        for (int i = 0; i < entries.size(); i++) values[i] = entries.get(entries.size()-1-i);
        new AlertDialog.Builder(this).setTitle(title).setItems(values, (dialog, which) -> {
            int index = entries.size()-1-which;
            String selected = values[which];
            new AlertDialog.Builder(this).setItems(new String[]{"Open", "Remove"}, (d, action) -> {
                if (action == 0) current().loadUrl(selected);
                else if (index < entries.size() && entries.get(index).equals(selected)) entries.remove(index);
            }).show();
        }).setNegativeButton("Close", null).show();
    }
    private void find() {
        EditText query = new EditText(this); query.setSingleLine(true); query.setHint("Text to find");
        new AlertDialog.Builder(this).setTitle("Find in page").setView(query).setPositiveButton("Find", (d,w) -> {
            current().findAllAsync(query.getText().toString());
            new AlertDialog.Builder(this).setTitle("Find matches").setPositiveButton("Next", (a,b) -> current().findNext(true)).setNegativeButton("Previous", (a,b) -> current().findNext(false)).show();
        }).setNegativeButton("Cancel", null).show();
    }
    private void chooseSearch() {
        String[] names = {"Google", "Bing", "DuckDuckGo"}; String[] keys = {"google", "bing", "duckduckgo"};
        new AlertDialog.Builder(this).setTitle("Search engine").setItems(names, (d, i) -> getPreferences(MODE_PRIVATE).edit().putString("search", keys[i]).apply()).show();
    }
    private void clearData() {
        new AlertDialog.Builder(this).setMessage("Clear history, cookies, and cached site data?").setPositiveButton("Clear", (d,w) -> {
            history.clear(); closed.clear();
            for (WebView view : tabs) { view.clearHistory(); view.clearCache(true); }
            WebStorage.getInstance().deleteAllData();
            CookieManager.getInstance().removeAllCookies(value -> { CookieManager.getInstance().flush(); toast("Browsing data cleared"); });
        }).setNegativeButton("Cancel", null).show();
    }
    private void download(String url, String userAgent, String disposition, String mime) {
        if (!Navigation.isWeb(url)) { toast("Unsupported download"); return; }
        try {
            DownloadManager.Request request = new DownloadManager.Request(Uri.parse(url));
            String name = URLUtil.guessFileName(url, disposition, mime);
            request.setTitle(name).setMimeType(mime).setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                .setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, name).addRequestHeader("User-Agent", userAgent);
            String cookies = CookieManager.getInstance().getCookie(url);
            if (cookies != null) request.addRequestHeader("Cookie", cookies);
            ((DownloadManager)getSystemService(Context.DOWNLOAD_SERVICE)).enqueue(request);
            toast("Download started");
        } catch (RuntimeException ex) { toast("Could not start download"); }
    }
    private void toast(String message) { Toast.makeText(this, message, Toast.LENGTH_SHORT).show(); }
    @Override protected void onNewIntent(Intent intent) { super.onNewIntent(intent); String url = intent.getDataString(); if (url != null && Navigation.isWeb(url)) newTab(url); }
    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == FILE_REQUEST && fileCallback != null) { fileCallback.onReceiveValue(WebChromeClient.FileChooserParams.parseResult(result, data)); fileCallback = null; }
    }
    @Override public void onBackPressed() { if (current().canGoBack()) current().goBack(); else if (tabs.size() > 1) closeTab(); else super.onBackPressed(); }
    @Override protected void onDestroy() {
        if (fileCallback != null) { fileCallback.onReceiveValue(null); fileCallback = null; }
        for (WebView tab : tabs) { content.removeView(tab); tab.destroy(); }
        tabs.clear(); super.onDestroy();
    }
}
