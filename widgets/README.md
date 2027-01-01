# Adaptive Widgets (`.adwidget` Format)

This directory is reserved for built-in and third-party `.adwidget` packages.

## Standard `.adwidget` Package Structure

A `.adwidget` file is a standard ZIP archive containing a `manifest.json` at the root:

```text
my-widget.adwidget (ZIP)
├── manifest.json
├── index.html
└── assets/          (optional CSS/JS/images)
```

### Example `manifest.json`

```json
{
  "id": "com.example.hello-widget",
  "name": "Hello Widget",
  "version": "1.0.0",
  "author": "Your Name",
  "description": "A simple custom desktop widget.",
  "entry": "index.html",
  "defaultWidth": 320,
  "defaultHeight": 200,
  "permissions": ["context.read"]
}
```

### Installation & Sandboxing

- Extracted packages are stored under `%APPDATA%\com.adaptive.desktop\widgets\<manifest_id>\`.
- Third-party widgets run inside a sandboxed `<iframe sandbox="allow-scripts">` (`srcDoc`) without access to `window.__TAURI__` or the local filesystem.
- Adaptive posts read-only workspace context (`{ type: "adaptive:context", workspace, workspaceWidgetId, config }`) via `window.postMessage`.
