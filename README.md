# kotose

レトロゲーム風の効果音（SE）を生成するデスクトップアプリです。Rust 製 (egui/eframe)。
A desktop sound-effect generator for retro-style game SFX, written in Rust (egui/eframe).

## 特徴 / Features

- プリセット12種（コイン / レーザー / 爆発 / パワーアップ / 被弾 / ジャンプ / セレクト / キャンセル / レベルアップ / バッド / グッド / ファンタスティック）からランダム生成
- 「おまかせ」ランダム生成と「微変異」(Mutate)
- 波形（矩形・のこぎり波・サイン・三角・ノイズ）、エンベロープ、周波数、ビブラート、アルペジオ等のパラメータ編集
- 秒数指定、インタラクティブグラフでの高さ・傾きの編集
- 波形表示、再生、WAV 書き出し

## ビルド / Build

[Rust](https://www.rust-lang.org/tools/install)（edition 2024 対応の安定版）が必要です。

```sh
cargo run --release
```

主に Windows で開発・動作確認しています。

## ライセンス / License

本ソフトウェアは [MIT License](LICENSE) で公開されています。

同梱フォント Noto Sans JP は SIL Open Font License 1.1 です。
詳細は [assets/fonts/NotoSansJP-LICENSE.txt](assets/fonts/NotoSansJP-LICENSE.txt) を参照してください。
