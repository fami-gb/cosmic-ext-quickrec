# cosmic-ext-quickrec (QuickRec)

COSMIC デスクトップ用の、ワンクリックで画面録画を開始・停止するパネルアプレット。

- パネルのボタンを押すと、ポータルの画面でモニターかウィンドウを選んで録画が始まる
- 録画中はボタンが赤い丸になり、もう一度押すと停止する
- 動画は `~/Videos/Screencast_<日時>.mp4` に保存する(映像 H.264 + PC の音 AAC)

xdg-desktop-portal の ScreenCast + PipeWire で映像を受け取り、`gst-launch-1.0` で書き出す。

## 必要なもの

- `gstreamer1.0-pipewire`、`gstreamer1.0-plugins-good`(pulsesrc)、`gstreamer1.0-plugins-bad`(openh264enc、voaacenc)
- `xdg-desktop-portal-cosmic`

## ビルドとインストール

```sh
cargo build --release
install -Dm755 target/release/cosmic-ext-quickrec ~/.local/bin/cosmic-ext-quickrec
install -Dm644 res/io.github.fami_gb.CosmicExtQuickRec.desktop ~/.local/share/applications/io.github.fami_gb.CosmicExtQuickRec.desktop
```

その後、COSMIC の設定 → デスクトップ → パネル → アプレットから「QuickRec」を追加する。

## ライセンス

GPL-3.0-only。全文は [LICENSE](LICENSE) を参照。
