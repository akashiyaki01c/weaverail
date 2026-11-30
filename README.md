# Weaverail

<p align="center">
  <img src="docs/image/diagram_logo.svg" alt="Weaverail Logo" width="200"/>
</p>

![GitHub release](https://img.shields.io/github/v/release/akashiyaki01c/weaverail)
![License](https://img.shields.io/github/license/akashiyaki01c/weaverail)

Weaverail は直感的で強力な次世代の鉄道ダイヤグラムエディタです。
複数路線を跨ぐ列車の定義、スクリプトによるデータ変換、拡張機能プラグインに対応します。

## 特徴

- 複数の路線を跨いだ列車が直感的に設定可能
- スクリプト機能によるデータの自動加工
- 拡張機能による機能追加が可能
- Windows, macOS, Linuxに対応

![window image](./docs/image/window-image.png)

## インストール方法

### リリースページからダウンロード (推奨)

1. [リリースページ](https://github.com/akashiyaki01c/weaverail/releases) から対応するOSの最新バージョンをダウンロードします。
2. 解凍し、実行ファイルを実行します。

### ソースからビルド

1. Tauri をビルドするための準備を行います。([Tauri 公式サイト](https://v2.tauri.app/ja/start/)を参照)
2. 以下を実行します。

```bash
git clone https://github.com/akashiyaki01c/weaverail.git
cd weaverail

cargo tauri build
```

## ロードマップ

- [x] 基本機能(編集/表示/読み込み保存機能)
- [x] スクリプト機能
- [x] 拡張機能対応
- [ ] 安定版

## ライセンス

Weaverail は [MIT License](./LICENSE-MIT) または [Apache License 2.0](./LICENSE-APACHE) の下で公開されています。
