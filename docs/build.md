# Alt-Docs のビルドと検査

Windows の PowerShell でリポジトリのルートを開きます。Rust 1.95 以上の MSVC ツールチェーン、C++ ビルドツール、Windows SDK、Git を使用します。

## 初期公開版の E0027 を解消する

初期コミット a34c4209 では crates/doc/src/document.rs の same_content が新しい保存形式フラグに対応していません。エラーが出る場合は、その関数内の左右の Document 分解パターンで、それぞれ次のように fit_state の直前に1行追加します。すでに指定がある場合は追加不要です。

~~~rust
json_as_text: _,
fit_state: _,
~~~

これで文書内容を比較するときに保存形式の違いを無視します。この2行を加えた Windows 環境で GUI と CLI のビルドおよび GUI 起動を確認しています。

## ビルドと起動

~~~powershell
cargo build --locked -j 4 --bin alt-docs --bin alt-docs-cli
.\target\debug\alt-docs.exe --sample
.\target\debug\alt-docs-cli.exe --help
~~~

配布用の最適化を有効にする場合は build に --release を加えます。出力先は target/release になります。CARGO_TARGET_DIR を設定した場合は指定先の debug または release を使います。

## 変更後の確認

~~~powershell
cargo fmt --all -- --check
cargo test --locked -j 4 --workspace
cargo clippy --locked -j 4 --workspace --all-targets -- -D warnings
~~~

実画面では白紙の文書と日本語の原稿を開き、保存後に開き直します。DOCX は段落の書式と表、Markdown は見出しと箇条書き、TXT は改行、一般 JSON はキーと値を確認します。
