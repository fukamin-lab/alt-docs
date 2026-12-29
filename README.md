<img src="assets/app-icon/alt-docs.png" width="80" height="80" alt="">

# Alt-Docs

Alt-Docs は、Word 文書のレイアウトを整えたり、Markdown の原稿やテキストのメモを書いたりできるデスクトップエディターです。同じ文書を CLI から変換・検査でき、MCP クライアントからの操作にも対応します。

日本語のリボン、文書用の訳語表、JSON をテキストとして扱う編集機能を備えています。開発中のため、検索欄や一部のコマンドには英語が残っています。

## 文書を開いて編集する

1. Alt-Docs を起動し、［ファイル］→［開く］で文書を選びます。新しく書くときは、起動時の白紙のページに入力します。
2. ［ホーム］で文字の大きさや段落の配置を整えます。見出しにはスタイルを使うと、章ごとの体裁をそろえられます。
3. 原本を残したいときは、［ファイル］→［名前を付けて保存］で別名を付けます。保存した文書を開き直して、改ページや表の位置を確認します。

| 形式 | 向いている作業 | 保存時の注意 |
| --- | --- | --- |
| DOCX | 見出し、表、画像を含む報告書 | フォントが異なる環境では折り返しやページ数が変わることがあります。 |
| Markdown | 見出しや箇条書きのある原稿 | 読み込みと書き出しで記号や空行の表現が変わる場合があります。 |
| TXT | 書式が不要なメモ | 文字装飾や画像は保存されません。 |
| JSON | 一般の JSON ファイルのテキスト編集 | 保存前に構文を確認してください。独自文書形式の判定条件は[編集ガイド](docs/guide.md)に記載しています。 |

## Windows でビルドする

Rust 1.95 以上、Git、Visual Studio Build Tools の C++ ビルドツールと Windows SDK を用意します。初回は依存パッケージの取得にネットワーク接続が必要です。

**既知のビルド問題**　初期公開版では、文書の内容比較で JSON 保存用のフィールドを扱っていないため、コンパイル時に E0027 が発生します。[ビルド手順と対処方法](docs/build.md)を確認してください。

~~~powershell
git clone https://github.com/fukamin-lab/alt-docs.git
Set-Location alt-docs
cargo build --locked -j 4 --bin alt-docs --bin alt-docs-cli
.\target\debug\alt-docs.exe
~~~

## コマンドラインで使う

たとえば、報告書のページ数や段落数を確認し、本文を取り出してから、配布用の PDF を作成できます。

~~~powershell
$cli = ".\target\debug\alt-docs-cli.exe"
& $cli info .\report.docx
& $cli text .\report.docx
& $cli convert .\report.docx .\report.pdf
~~~

## 目的別ガイド

- [原稿を編集して保存する](docs/guide.md)
- [CLI で文書を調べる・MCP クライアントに登録する](docs/automation.md)
- [ビルドとテストを実行する](docs/build.md)

## クレジット

Alt-Docs は WordCraft をベースに開発しています。コードのライセンスは [MIT](LICENSE-MIT) または [Apache-2.0](LICENSE-APACHE) から選べます。

[著作権表示と素材のクレジット](docs/credits.md) · [NOTICE](NOTICE) · [素材別の出典](ATTRIBUTION.md)
