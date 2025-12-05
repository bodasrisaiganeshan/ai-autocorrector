# VS Code Extension - Updated Setup (2024)

## ✅ Setup Complete!

This extension was created using the **latest 2024 best practices**:
- **esbuild** bundler (fast, modern)
- **ES2022** TypeScript target
- **Node16** module resolution
- VS Code API 1.85+

---

## 🚀 How to Test

### Method 1: Press F5 (Recommended)

1. **Open the extension folder in VS Code:**
   ```bash
   code ai-autocorrect-vscode
   ```

2. **Press F5** to launch Extension Development Host

3. In the new VS Code window, **open a `.c` file**

4. The extension will activate automatically!

### Method 2: Run Commands Manually

```bash
cd ai-autocorrect-vscode
npm run compile
```

Then press F5.

---

## 📁 Project Structure

```
ai-autocorrect-vscode/
├── .vscode/
│   ├── launch.json      # F5 debug configuration
│   └── tasks.json       # Build tasks
├── dist/
│   ├── extension.js     # Compiled bundle (13.3kb)
│   └── extension.js.map # Source maps
├── src/
│   ├── extension.ts     # Entry point
│   ├── analyzer.ts      # CLI wrapper
│   ├── diagnostics.ts   # VS Code diagnostics
│   └── statusBar.ts     # Status bar UI
├── package.json         # Extension manifest
└── tsconfig.json        # TypeScript config
```

---

## ⚙️ Configuration

Set executable path in VS Code settings (if needed):

```json
{
  "aiAutocorrect.executablePath": "C:\\path\\to\\autocorrect.exe",
  "aiAutocorrect.analyzeOnSave": true
}
```

Auto-detects from:
- `../ai-autocorrect/target/debug/autocorrect.exe`
- `../ai-autocorrect/target/release/autocorrect.exe`

---

## 🎯 Features

- ✅ Auto-activate for C files
- ✅ Status bar with issue count
- ✅ Inline diagnostics (squiggly lines)
- ✅ Problems panel integration
- ✅ Auto-analyze on save
- ✅ Command palette commands

---

## 📦 Package as VSIX

```bash
npm install -g @vscode/vsce
vsce package
```

Creates: `ai-autocorrect-0.1.0.vsix`

Install with:
```bash
code --install-extension ai-autocorrect-0.1.0.vsix
```

---

## 🧪 Testing Checklist

- [ ] Open `ai-autocorrect-vscode` in VS Code
- [ ] Press F5 to launch Extension Development Host
- [ ] Open a `.c` file (from `../ai-autocorrect/examples/`)
- [ ] Check status bar shows "AI Autocorrect"
- [ ] Run command: "AI Autocorrect: Analyze Current File"
- [ ] Verify issues in Problems panel
- [ ] Verify squiggly lines in editor

---

**Build Time:** 14ms (esbuild)  
**Bundle Size:** 13.3kb  
**Status:** ✅ Ready to test!
