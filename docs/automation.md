# Alt-Docs の CLI と MCP

## ファイルを調べて変換する

PowerShell でビルド先の CLI を指定します。次の例では作業フォルダーにある report.docx を読みます。

~~~powershell
$cli = ".\target\debug\alt-docs-cli.exe"
& $cli info .\report.docx
& $cli inspect .\report.docx
& $cli text .\report.docx
& $cli convert .\report.docx .\report.pdf
~~~

info は文書の統計、inspect は内部構造、text は本文を返します。変換後に PDF を開き、原稿とページ数や表の位置を見比べます。利用できる編集コマンドは commands、スクリプトの渡し方は run --help で確認できます。

## MCP クライアントから編集する

読み込み用と書き込み用のフォルダーを作成し、読み込み側に原稿のコピーを置きます。stdio に対応するクライアントで次の設定例の3つのパスを実際の絶対パスに置き換えます。

~~~json
{
  "mcpServers": {
    "alt-docs": {
      "command": "C:/tools/alt-docs/target/debug/alt-docs-cli.exe",
      "args": [
        "mcp", "--headless",
        "--automation-read-root", "C:/work/docs/input",
        "--automation-write-root", "C:/work/docs/output"
      ]
    }
  }
}
~~~

この設定は画面を開かずに処理します。クライアントでツール一覧を取得し、まず入力文書の本文を読み取れるか確認します。次に編集結果を出力フォルダーの別名ファイルへ保存します。接続できない場合は実行ファイルの場所と両フォルダーの存在を確認し、CLI の mcp --help で起動引数を照合します。
