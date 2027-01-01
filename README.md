# MusicMenker Digital Silence Remover

**English** | [日本語](#日本語)

Remove leading and trailing silence from integer and IEEE floating-point PCM WAV files without changing retained sample values. Two lightweight CLI commands support exact digital silence and adjustable amplitude thresholds, batch processing, silence retention and JSON reports. No audio device or GUI is required.

[Releases](https://github.com/musicmenker/MusicMenker-Digital-Silence-Remover/releases) · [Issues](https://github.com/musicmenker/MusicMenker-Digital-Silence-Remover/issues)

## Installation

Download the DEB for your architecture from Releases (repository access required if private). Debian 13 x86_64 is the target environment. Install using the actual downloaded filename:

```bash
sudo apt install ./mm-silence-trim_1.0.1-0_amd64.deb
mm-silence-trim --version
mm-threshold-trim --version
```

## User manual

| Command | Purpose |
|---|---|
| `mm-silence-trim input.wav` | Exact zero-amplitude silence |
| `mm-threshold-trim input.wav -t -80` | Silence at or below -80 dBFS |
| `mm-silence-trim input.wav -o output.wav` | Custom output |
| `mm-silence-trim input.wav --leading` | Trim only the beginning |
| `mm-silence-trim input.wav --trailing` | Trim only the end |
| `mm-silence-trim input.wav --keep-ms 100` | Retain up to 100 ms at each selected end |
| `mm-silence-trim input.wav --keep-leading-ms 100 --keep-trailing-ms 500` | Different retention per end |
| `mm-silence-trim input.wav --keep-frames 4410` | Retain 4410 frames (100 ms at 44.1 kHz) |
| `mm-silence-trim a.wav b.wav` | Batch processing |
| `mm-silence-trim *.wav` | Shell wildcard batch (may include earlier outputs) |
| `mm-silence-trim input.wav --analyze-only --report -` | JSON analysis without audio output |
| `mm-silence-trim input.wav --report report.json` | Save audio and JSON |

Default output: `input_trimmed.wav` beside the input. Existing files are never overwritten. Quote paths containing spaces. Use `--` before positional paths beginning with a hyphen.

## Command and option reference

`mm-silence-trim [OPTIONS] INPUT...` / `mm-threshold-trim [OPTIONS] -t DBFS INPUT...`

| Option | Meaning | Default |
|---|---|---|
| `INPUT...` | One or more WAV paths | Required |
| `-o, --output PATH` | Output WAV | Automatic |
| `-t, --threshold DBFS` | Finite nonpositive threshold; threshold command only | Required in threshold mode |
| `--leading` | Leading only | Off |
| `--trailing` | Trailing only | Off |
| `--keep-ms N` | Retain milliseconds at selected ends | 0 |
| `--keep-leading-ms N` | Leading retention in ms | 0 |
| `--keep-trailing-ms N` | Trailing retention in ms | 0 |
| `--keep-frames N` | Retain frames at selected ends | 0 |
| `--keep-leading-frames N` | Leading retention in frames | 0 |
| `--keep-trailing-frames N` | Trailing retention in frames | 0 |
| `--analyze-only` | No audio output | Off |
| `--report PATH` | JSON file or `-` for stdout | Off |
| `-h, --help` | Help | — |
| `-V, --version` | Version | — |

Both ends are selected by default. Direction flags conflict. Common retention options conflict with individual options; milliseconds and frames conflict for the same end. Retention is a nonnegative integer. Output cannot be specified for multiple inputs or analysis-only mode.

## Formats and behavior

RIFF WAV integer PCM: 8, 16, 24 and 32 bits; mono, stereo and compatible multichannel files. IEEE Float32/Float64 (plain and extensible) are supported. Compressed WAV, RF64, FLAC, MP3 and OGG are not supported. Sample rate, channel count, bit depth and retained sample values are preserved for supported files. The fmt information and channel mask are retained; general metadata is not preserved.

`[silence][audio][internal silence][audio][silence]` → `[audio][internal silence][audio]`

A frame is silent only if every channel meets the criterion. Exact mode uses zero amplitude (stored value 128 for unsigned 8-bit PCM). Threshold mode uses `floor(2^(bits-1) * 10^(dBFS/20))` and compares absolute sample values inclusively. Start at -80 dBFS and adjust cautiously; higher thresholds may cut quiet musical details. Zero effective threshold produces a warning. For integer PCM, 0 dBFS qualifies all samples. Float uses absolute amplitude <= 10^(dBFS/20), with 1.0 as full scale. Both signed zeros are exact silence; nonzero subnormals are not. NaN and infinity are rejected throughout the input. Float values above 1.0 remain valid and are not clipped. Milliseconds are rounded up to frames; no silence is added. No normalization, fading, dithering, resampling or noise reduction is performed.

| Situation | Behavior |
|---|---|
| No removable silence | INFO; success; WAV still generated unless analysis-only |
| All frames silent | Error, no WAV |
| Retention exceeds silence | Keep existing silence |
| Internal silence | Unchanged |
| Existing output | Error, no overwrite |
| Batch failure | Continue remaining inputs; final exit 1 |
| Report write failure | Keep already generated audio |

## JSON and exit status

Single input produces an object; multiple inputs produce an array. Logs go to stderr; `--report -` writes JSON to stdout. Success fields:

| Field | Meaning |
|---|---|
| `status`, `input`, `output` | success, input path, output path or null |
| `analyze_only`, `version` | Analysis flag, product version |
| `sample_rate`, `channels`, `bits_per_sample`, `sample_format` | Hz, channel count, bit depth, `integer` or `float` |
| `threshold_db`, `effective_threshold` | Requested dBFS or null, integer amplitude or floating-point amplitude |
| `input_frames`, `output_frames` | Original and planned retained frame counts |
| `input_duration_seconds`, `output_duration_seconds` | Original and planned retained seconds |
| `leading_silence_frames`, `trailing_silence_frames` | Detected silence |
| `removed_leading_frames`, `removed_trailing_frames`, `removed_frames` | Actual removal (zero in analysis) |
| `removed_duration_seconds` | Actual removed seconds |
| `planned_removed_frames` | Planned removal including analysis |
| `processing_seconds` | Processing elapsed seconds |

Failure object: `{"input":"input.wav","status":"error","error":{"code":"ALL_SILENT","message":"...","cause":"...","solution":"..."}}`.

Exit codes: 0 success/help/version; 1 processing/report failure; 2 invalid arguments. INFO indicates normal operation, WARNING indicates a nonfatal condition, ERROR includes code, file, cause and solution.

## Error reference

| Code | Cause | Solution |
|---|---|---|
| `INPUT_NOT_FOUND` | Missing input | Check path |
| `INPUT_NOT_FILE` | Not a regular file | Select a WAV file |
| `INPUT_EMPTY` | Zero-byte input | Export again |
| `INPUT_PERMISSION_DENIED` | Cannot read input | Check permissions |
| `INVALID_WAV` | Invalid or unsupported WAV | Export supported PCM WAV |
| `UNSUPPORTED_SAMPLE_FORMAT` | Unsupported codec | Export supported PCM WAV |
| `UNSUPPORTED_BIT_DEPTH` | Invalid WAV specification | Use supported bit depth, rate and channels |
| `CORRUPTED_PCM` | Incomplete or inconsistent PCM | Restore or export again |
| `NO_AUDIO_FRAMES` | No frames | Check source |
| `ALL_SILENT` | All frames silent | Check source or lower threshold |
| `OUTPUT_EXISTS` | Output occupied or input path | Choose unused path |
| `PATH_CONFLICT` | Report path occupied or conflicting | Choose separate unused path |
| `OUTPUT_DIRECTORY_NOT_FOUND` | Missing destination | Create directory |
| `OUTPUT_PERMISSION_DENIED` | Cannot write | Check permissions |
| `DISK_FULL` | No free space | Free space |
| `READ_ONLY_FILESYSTEM` | Read-only filesystem | Choose writable destination |
| `READ_FAILED` | Other read error | Check OS error and storage |
| `WRITE_FAILED` | Other write error | Check storage and permissions |
| `REPORT_FAILED` | JSON serialization failure | Check report error |

## FAQ and troubleshooting

| Problem | Action |
|---|---|
| Silence remains | Try threshold mode; check retention and direction flags. |
| Quiet audio disappears | Lower the threshold (more negative). |
| Internal silence remains | Intentional; only ends are trimmed. |
| Audio quality | Retained samples are unchanged; metadata is not guaranteed. |
| Command not found | Install the package and check PATH. |
| APT rejects path | Check actual filename with `find target -name '*.deb'`. |
| cargo-about missing | `cargo install --locked cargo-about --features cli` |
| cargo-deb missing | `cargo install --locked cargo-deb` |
| Integration | Use exit status and JSON, not human-readable logs. |

Update by installing a newer DEB. Uninstall with `sudo apt remove mm-silence-trim`; generated audio is not removed.

## Technical and development information

Rust 2024; shared engine scans PCM, then seeks and streams retained frames to a temporary file before publishing without overwrite. Dependencies: waveadapter (WAV), clap (CLI), serde/serde_json (JSON), tempfile (safe output). `src/lib.rs` coordinates commands and reporting; `src/cli.rs` parses options; `src/trim.rs` handles WAV and trimming; `src/error.rs` handles errors; `src/bin/` contains entry points.

```bash
./install-dependencies.sh
./build.sh
```

The build checks, formats, runs Clippy and available tests, builds binaries, generates third-party notices and packages a DEB. The actual install command is printed. Rust stable with let chains and integer `is_multiple_of` support is required. For executable-only builds use `cargo build --release`.

Maintainers: run `./upload-github.sh` separately after building. It verifies identity, destination and package, asks for confirmation, creates a private repository if necessary, pushes main and the version tag, and creates a pre-release with the DEB. Existing releases are not overwritten.

## License

BSD-2-Clause. See [LICENSE](LICENSE), [third-party notices](THIRD_PARTY_LICENSES.md) and the generated `THIRD_PARTY_LICENSES.html`.

Copyright © 2026 MusicMenker.

---

# 日本語

[English](#musicmenker-digital-silence-remover) | **日本語**

整数・IEEE浮動小数点PCM WAVの先頭・末尾の無音を、保持対象のサンプル値を変更せず除去する軽量CLIです。完全無音・閾値方式、一括処理、無音保持、JSON出力に対応します。GUIや音声デバイスは不要です。

[ダウンロード](https://github.com/musicmenker/MusicMenker-Digital-Silence-Remover/releases) · [不具合報告](https://github.com/musicmenker/MusicMenker-Digital-Silence-Remover/issues)

## 導入

Releasesから対応DEBを取得します（Privateの場合はアクセス権が必要）。対象環境はDebian 13 x86_64です。

```bash
sudo apt install ./mm-silence-trim_1.0.1-0_amd64.deb
mm-silence-trim --version
mm-threshold-trim --version
```

## 利用者マニュアル

| コマンド | 用途 |
|---|---|
| `mm-silence-trim input.wav` | 完全無音除去 |
| `mm-threshold-trim input.wav -t -80` | -80 dBFS以下を無音判定 |
| `mm-silence-trim input.wav -o output.wav` | 出力先指定 |
| `mm-silence-trim input.wav --leading` | 先頭のみ |
| `mm-silence-trim input.wav --trailing` | 末尾のみ |
| `mm-silence-trim input.wav --keep-ms 100` | 選択した端に最大100ms保持 |
| `mm-silence-trim input.wav --keep-leading-ms 100 --keep-trailing-ms 500` | 両端別々に保持 |
| `mm-silence-trim input.wav --keep-frames 4410` | 4410フレーム保持（44.1kHzで100ms） |
| `mm-silence-trim a.wav b.wav` | 一括処理 |
| `mm-silence-trim *.wav` | ワイルドカード（過去の出力も対象になり得る） |
| `mm-silence-trim input.wav --analyze-only --report -` | 音声なしでJSON解析 |
| `mm-silence-trim input.wav --report report.json` | 音声とJSONを保存 |

既定出力は入力と同じ場所の `input_trimmed.wav`。既存ファイルは上書きしません。空白を含むパスは引用符で囲み、ハイフンから始まる入力パスの前には `--` を指定します。

## 全引数一覧

| 引数 | 内容 | 既定値 |
|---|---|---|
| `INPUT...` | WAV入力 | 必須 |
| `-o, --output PATH` | 出力先 | 自動 |
| `-t, --threshold DBFS` | 有限・0以下の閾値 | 閾値方式で必須 |
| `--leading` | 先頭のみ | 無効 |
| `--trailing` | 末尾のみ | 無効 |
| `--keep-ms N` | 選択端の保持ms | 0 |
| `--keep-leading-ms N` | 先頭保持ms | 0 |
| `--keep-trailing-ms N` | 末尾保持ms | 0 |
| `--keep-frames N` | 選択端の保持フレーム | 0 |
| `--keep-leading-frames N` | 先頭保持フレーム | 0 |
| `--keep-trailing-frames N` | 末尾保持フレーム | 0 |
| `--analyze-only` | 解析のみ | 無効 |
| `--report PATH` | JSON出力先、`-`は標準出力 | 無効 |
| `-h, --help` | ヘルプ | — |
| `-V, --version` | バージョン | — |

既定は両端処理。方向指定は排他。共通保持指定と個別指定、同一端のmsとフレーム指定は排他。保持量は非負整数。複数入力・解析のみでは出力先指定不可。

## 対応形式・挙動

RIFF WAV整数PCM 8/16/24/32bit、モノラル・ステレオ・互換性のあるマルチチャンネルに対応。IEEE Float32/Float64（通常・EXTENSIBLE）にも対応。圧縮WAV、RF64、FLAC、MP3、OGGは非対応。対応形式ではサンプルレート・チャンネル数・ビット深度・保持サンプル値を維持します。fmt情報・チャンネルマスクを保持します。一般メタデータは保持対象外です。

全チャンネルが条件を満たすフレームだけを無音と判定します。完全無音は振幅0（8bit格納値128）。閾値は `floor(2^(bits-1) * 10^(dBFS/20))` 以下の絶対振幅。-80 dBFSを出発点に調整してください。高すぎる閾値は余韻を削る可能性があります。整数閾値0では警告、整数PCMでは0 dBFSで全区間が無音判定されます。Floatは振幅1.0を基準に絶対振幅が10^(dBFS/20)以下を無音判定します。正負ゼロは完全無音、非ゼロの非正規化数は非無音です。NaN・Infinityは入力全体で拒否し、振幅1.0超はクリッピングせず保持します。msはフレームに切り上げ、無音追加はしません。音量調整・フェード・再サンプリング等は行いません。

| 条件 | 挙動 |
|---|---|
| 除去対象なし | INFO・正常終了、解析以外はWAV生成 |
| 全区間無音 | エラー・WAVなし |
| 保持量が無音より長い | 元の無音を維持 |
| 内部無音 | 維持 |
| 出力先が存在 | エラー・上書きなし |
| 一括処理の一部失敗 | 残りを継続・終了1 |
| レポート失敗 | 生成済み音声を維持 |

## JSON・終了コード

単一入力はオブジェクト、複数は配列。ログは標準エラー、`--report -` は標準出力。成功時の全フィールドは以下の通りです。

| フィールド | 内容 |
|---|---|
| `status`, `input`, `output` | 成功状態・入力・出力（解析時null） |
| `analyze_only`, `version` | 解析フラグ・製品版 |
| `sample_rate`, `channels`, `bits_per_sample`, `sample_format` | Hz・チャンネル数・ビット深度・`integer` または `float` |
| `threshold_db`, `effective_threshold` | dBFS（完全無音時null）・整数または浮動小数点振幅閾値 |
| `input_frames`, `output_frames` | 入力・予定保持フレーム |
| `input_duration_seconds`, `output_duration_seconds` | 入力・予定出力秒数 |
| `leading_silence_frames`, `trailing_silence_frames` | 検出無音フレーム |
| `removed_leading_frames`, `removed_trailing_frames`, `removed_frames` | 実除去フレーム（解析時0） |
| `removed_duration_seconds` | 実除去秒数 |
| `planned_removed_frames` | 予定除去フレーム |
| `processing_seconds` | 処理時間（秒） |

失敗時は `input`, `status: error`, `error`（`code`, `message`, `cause`, `solution`）を出力します。終了コード0は成功・ヘルプ・版表示、1は処理失敗、2は引数エラー。INFOは正常情報、WARNINGは注意、ERRORは原因・対処を含む失敗です。

## エラーコード一覧

| コード | 原因 | 対処 |
|---|---|---|
| `INPUT_NOT_FOUND` | 入力なし | パス確認 |
| `INPUT_NOT_FILE` | 通常ファイルでない | WAVを指定 |
| `INPUT_EMPTY` | 空ファイル | 再出力 |
| `INPUT_PERMISSION_DENIED` | 読込権限不足 | 権限確認 |
| `INVALID_WAV` | 不正・非対応WAV | 対応PCM WAVへ再出力 |
| `UNSUPPORTED_SAMPLE_FORMAT` | 非対応コーデック | 対応PCM WAVへ再出力 |
| `UNSUPPORTED_BIT_DEPTH` | 非対応ビット深度等 | 対応形式へ変換 |
| `CORRUPTED_PCM` | PCM不整合 | 復元・再出力 |
| `NO_AUDIO_FRAMES` | フレームなし | 元音源確認 |
| `ALL_SILENT` | 全区間無音 | 音源確認・閾値を下げる |
| `OUTPUT_EXISTS` | 出力先競合 | 未使用パス指定 |
| `PATH_CONFLICT` | レポート先競合 | 別の未使用パス指定 |
| `OUTPUT_DIRECTORY_NOT_FOUND` | 出力先なし | ディレクトリ作成 |
| `OUTPUT_PERMISSION_DENIED` | 書込権限不足 | 権限確認 |
| `DISK_FULL` | 容量不足 | 空き容量確保 |
| `READ_ONLY_FILESYSTEM` | 読取専用 | 書込可能な場所を指定 |
| `READ_FAILED` | 読込失敗 | OSエラー・媒体確認 |
| `WRITE_FAILED` | 書込失敗 | 媒体・権限確認 |
| `REPORT_FAILED` | JSON生成失敗 | エラー詳細確認 |

## FAQ・困ったとき

| 症状 | 対処 |
|---|---|
| 無音が残る | 閾値方式・保持量・方向を確認 |
| 小さな音が消える | より負の閾値にする |
| 内部無音が残る | 正常仕様 |
| 音質が心配 | 保持サンプルは変更しない。メタデータは保証外 |
| コマンドがない | DEB導入・PATH確認 |
| APTが拒否 | `find target -name '*.deb'` で実ファイル確認 |
| cargo-aboutがない | `cargo install --locked cargo-about --features cli` |
| cargo-debがない | `cargo install --locked cargo-deb` |
| 外部連携 | 終了コードとJSONを使用 |

更新は新しいDEBを導入。削除は `sudo apt remove mm-silence-trim`。生成済み音声は削除されません。

## 技術・開発

Rust 2024。PCMを走査後、保持範囲をシークして一時ファイルに書き出し、上書きなしで確定します。waveadapter（WAV）、clap（CLI）、serde/serde_json（JSON）、tempfile（一時ファイル）を使用。`src/lib.rs` は実行・レポート、`src/cli.rs` は引数、`src/trim.rs` はWAV処理、`src/error.rs` はエラー、`src/bin/` は起動点です。

```bash
./install-dependencies.sh
./build.sh
```

整形・検査・既存テスト・リリースビルド・第三者ライセンス生成・DEB生成を行い、実際の導入コマンドを表示します。let chainsと `is_multiple_of` に対応するRust stableが必要です。実行ファイルのみは `cargo build --release`。

配布担当者はビルド後に独立して `./upload-github.sh` を実行します。名義・配布先・パッケージを確認し、承認後にPrivateリポジトリ作成、mainとタグのPush、DEB付きPre-release作成を行います。既存リリースは上書きしません。

## ライセンス・クレジット

BSD-2-Clause。[LICENSE](LICENSE)、[第三者ライセンス](THIRD_PARTY_LICENSES.md)、生成される `THIRD_PARTY_LICENSES.html` を参照してください。

Copyright © 2026 MusicMenker.
