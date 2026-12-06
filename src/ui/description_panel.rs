use egui::{Color32, RichText, Ui};

/// Parameter or category help information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTopic {
    General,
    Duration,
    Waveform,
    Attack,
    Sustain,
    Punch,
    Decay,
    BaseFreq,
    FreqLimit,
    FreqRamp,
    FreqDramp,
    VibStrength,
    VibSpeed,
    ArpMod,
    ArpSpeed,
    Duty,
    DutyRamp,
    RepeatSpeed,
    PhaserOffset,
    PhaserRamp,
    LpfFreq,
    LpfRamp,
    LpfResonance,
    HpfFreq,
    HpfRamp,
    Volume,
}

impl HelpTopic {
    pub fn title(&self) -> &'static str {
        match self {
            HelpTopic::General => "SE作成ガイド (SE Generator Guide)",
            HelpTopic::Duration => "音の長さ / 秒数 (Sound Duration)",
            HelpTopic::Waveform => "波形の種類 (Waveform Type)",
            HelpTopic::Attack => "アタック時間 (Attack Time)",
            HelpTopic::Sustain => "サステイン時間 (Sustain Time)",
            HelpTopic::Punch => "アタックパンチ (Attack Punch)",
            HelpTopic::Decay => "ディケイ時間 (Decay Time)",
            HelpTopic::BaseFreq => "基本周波数 (Base Frequency)",
            HelpTopic::FreqLimit => "周波数下限 (Frequency Limit)",
            HelpTopic::FreqRamp => "周波数変化 / スウィープ (Frequency Ramp)",
            HelpTopic::FreqDramp => "周波数加速度 (Frequency Delta Ramp)",
            HelpTopic::VibStrength => "ビブラート深さ (Vibrato Strength)",
            HelpTopic::VibSpeed => "ビブラート速度 (Vibrato Speed)",
            HelpTopic::ArpMod => "アルペジオの変化幅 (Arpeggio Mod)",
            HelpTopic::ArpSpeed => "アルペジオ速度 (Arpeggio Speed)",
            HelpTopic::Duty => "デューティ比 (Duty Cycle)",
            HelpTopic::DutyRamp => "デューティ変化 (Duty Ramp)",
            HelpTopic::RepeatSpeed => "リピート速度 (Repeat Speed)",
            HelpTopic::PhaserOffset => "フェイザーオフセット (Phaser Offset)",
            HelpTopic::PhaserRamp => "フェイザースウィープ (Phaser Ramp)",
            HelpTopic::LpfFreq => "ローパスカットオフ (LPF Cutoff)",
            HelpTopic::LpfRamp => "ローパススウィープ (LPF Ramp)",
            HelpTopic::LpfResonance => "ローパスレゾナンス (LPF Resonance)",
            HelpTopic::HpfFreq => "ハイパスカットオフ (HPF Cutoff)",
            HelpTopic::HpfRamp => "ハイパススウィープ (HPF Ramp)",
            HelpTopic::Volume => "マスター音量 (Master Volume)",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            HelpTopic::General => {
                "【ヒント】各パラメータの上にマウスを重ねるかスライダーを操作すると、詳細説明が表示されます。\n\
                 ・短音SE（決定音・打撃・コインなど）を作る場合は「秒数」を0.1〜0.3秒程度にし、Decayを短く設定するのがコツです。\n\
                 ・上部のグラフをマウスでドラッグ（上下：高さ/音量・ピッチ、左右：時間/傾き）することで、直感的に微調整できます。"
            }
            HelpTopic::Duration => {
                "効果音全体の時間長（倍率）を調整します。\n\
                 ・ショート (0.15秒): コイン、セレクト音、打撃音など短いSE向け\n\
                 ・ノーマル (0.5秒): レーザー、ジャンプ、パワーアップなど標準的なSE向け\n\
                 ・ロング (1.5秒): 爆発音、ファンファーレ、警告音など長めの効果音向け"
            }
            HelpTopic::Waveform => {
                "ベースとなる音の波形を選択します。\n\
                 ・矩形波 (Square): ピコピコしたファミコン風の標準的ゲーム音\n\
                 ・ノコギリ波 (Sawtooth): 尖った鋭い音（レーザーや剣の振り）\n\
                 ・サイン波 (Sine): 柔らかく丸みのあるクリアな音（チャイムやフルート）\n\
                 ・三角波 (Triangle): サイン波に近いウォームな低音向け波形\n\
                 ・ノイズ (Noise): 爆発音、打撃、風、足音などに適した白色雑音"
            }
            HelpTopic::Attack => {
                "音が鳴り始めてから最大音量に達するまでの時間（立ち上がり時間）です。\n\
                 ・0で即座にアタック（打撃やアタック感のある音）\n\
                 ・大きくすると徐々に音量が上がる（フェードイン・効果音の余韻）"
            }
            HelpTopic::Sustain => {
                "最大音量（またはパンチ音量）を維持する時間です。\n\
                 ・伸ばすと持続する音（ビームやファンファーレ）になります。"
            }
            HelpTopic::Punch => {
                "アタック開始直後の音量を瞬間的に持ち上げる強さ（アタックの力強さ・パンチ感）です。\n\
                 ・高くするとインパクトのあるアタック音（打撃音や発射音のキレ）が得られます。"
            }
            HelpTopic::Decay => {
                "サステイン終了後、音量がゼロに向かって衰退（フェードアウト）する時間です。\n\
                 ・短いと歯切れの良い歯切れSE、長いと余韻の残る効果音になります。"
            }
            HelpTopic::BaseFreq => {
                "音の基準となる高さ（基本ピッチ / 周波数）です。\n\
                 ・左（低音）: 爆発、重い打撃、足音\n\
                 ・右（高音）: コイン、レーザー、コインゲット、チャイム"
            }
            HelpTopic::FreqLimit => {
                "周波数が下降スウィープ（Freq Ramp）する際の下限ピッチです。\n\
                 ・一定の低いピッチに達するとそれ以上音が高くならず下がります。"
            }
            HelpTopic::FreqRamp => {
                "音の高さの時間経過に伴う傾き・スウィープ（変化）です。\n\
                 ・プラス（右へドラッグ/正の値）: ピッチが急激または緩やかに上昇（ジャンプ音、パワーアップ）\n\
                 ・マイナス（左へドラッグ/負の値）: ピッチが下降（レーザー発射、被弾音、落下音）"
            }
            HelpTopic::FreqDramp => {
                "周波数のスウィープ変化率に対する加速度（カーブの急激さ）です。\n\
                 ・ピッチの変化スピードが加速または減速します。"
            }
            HelpTopic::VibStrength => {
                "音の高さを周期的に揺らすビブラート効果の深さ（強さ）です。\n\
                 ・SFの怪しい音や、レトロゲームの警報・魔法音などに活用できます。"
            }
            HelpTopic::VibSpeed => "ビブラートによるピッチ振動の速度（周期の早さ）です。",
            HelpTopic::ArpMod => {
                "音の途中でピッチを跳ねさせるアルペジオ（高速ピッチ変調）の変化幅です。\n\
                 ・ファミコン等の和音表現や「コイン取得音（ピロ〜ン）」の作成に不可欠です。"
            }
            HelpTopic::ArpSpeed => "アルペジオの音程切り替えのスピードです。",
            HelpTopic::Duty => {
                "矩形波のパルス幅（デューティ比 50% = 正方形波、10〜20% = 薄い金属的サウンド）です。"
            }
            HelpTopic::DutyRamp => "デューティ比を時間経過とともに変化させるスウィープ率です。",
            HelpTopic::RepeatSpeed => {
                "音を連続して再発動（リトリガー/連打）させる速度です。\n\
                 ・マシンガン連射や、アラーム音、シレンの足音のような連続SEを作成できます。"
            }
            HelpTopic::PhaserOffset => {
                "音の位相をずらして干渉させるフェイザー/ジェット音効果のオフセットです。\n\
                 ・SF的なうねりや特撮風のレーザー音・爆発の広がりに効果的です。"
            }
            HelpTopic::PhaserRamp => "フェイザーの位相ずれを時間経過で推移させる変化率です。",
            HelpTopic::LpfFreq => {
                "ローパスフィルターの遮断周波数（カットオフ）です。\n\
                 ・下げることで高周波カットし、こもった落ち着いた音に変化します。"
            }
            HelpTopic::LpfRamp => "ローパスフィルターのカットオフ周波数を時間推移させる変化率です。",
            HelpTopic::LpfResonance => {
                "ローパスフィルターのレゾナンス（カットオフ周辺の強調感・ミョンミョン感）です。"
            }
            HelpTopic::HpfFreq => {
                "ハイパスフィルターの遮断周波数（カットオフ）です。\n\
                 ・上げることで低音成分をカットし、シャリシャリした軽快な音にします。"
            }
            HelpTopic::HpfRamp => "ハイパスフィルターのカットオフ周波数を時間推移させる変化率です。",
            HelpTopic::Volume => "出力される音声のマスター音量（ボリューム）です。",
        }
    }
}

pub fn description_panel(ui: &mut Ui, active_topic: Option<HelpTopic>) {
    let topic = active_topic.unwrap_or(HelpTopic::General);

    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(85.0);

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("ℹ️").size(15.0));
                ui.heading(RichText::new(topic.title()).size(14.0));
            });
            ui.add_space(2.0);
            ui.separator();
            ui.add_space(2.0);

            ui.label(
                RichText::new(topic.description())
                    .size(12.0)
                    .color(Color32::from_rgb(0xd0, 0xd0, 0xe0)),
            );
        });
    });
}
