# 韩语、西班牙语、法语、德语、俄语和阿拉伯语

这六种语言由 `crates/bot_intl` 回答，不经过翻译。它们共用一套引擎，每种语言在 `data/` 下有自己的一个目录；
PyBot 没有这些语言，所以规则和知识都是新写的，不是移植。

```text
tú: Hola, me llamo Lucía
rustbot: ¡Encantado, Lucía! ¿De qué te apetece hablar?
tú: ¿Cuál es la capital de Francia?
rustbot: La capital de Francia es París.
tú: ¿y la de Japón?
rustbot: La capital de Japón es Tokio.
```

## 会什么

六种语言会的事相同，措辞和内容各写各的：

| 方面 | 内容 |
|---|---|
| 计算 | 四则、乘方、开方、百分数、质数，以及 `treinta y dos`、`quatre-vingt-dix-sept`、`zweiunddreißig` 这样的数词（到 99） |
| 数字写法 | 按语言读写小数点和千位：西、法、德、俄用 `1.250,5` 一类，韩、阿用 `1,250.5`；阿拉伯文数字 `٢٥` 也认 |
| 单位 | 公制、英制、温度，以及韩国的 `평`、`근`、`돈`、俄国的 `верста`、`пуд`、埃及的 `فدان` |
| 日期 | 星期、倒数、闰年、各语言地区的节日；复活节（含东正教）按规则推算，农历和伊斯兰历的节日按历法推算 |
| 地理和单词 | 80 多个国家的首都和所在洲，100 多个常用词的互译 |
| 其他 | 每种语言约 100 条闲聊、常识和安全条目，10 个谜语，抛硬币、猜数字，记住用户说过的事 |
| 安全 | 急救、火灾、燃气、地震、轻生、暴力、诈骗等，优先于所有其他回答 |

伊斯兰历的节日以观测新月为准，回答里会说明日期可能差一天。

`soy Marta`、`ich bin Lena` 这样的自我介绍与 `soy feliz` 句式相同，所以只有常见的名字才算（`pack.txt` 的 `name.first`）；
西、法、俄语里首字母大写的其他词也算，`name.other` 列出的国籍、星座等除外。德语名词都大写，阿、韩没有大写，不在表里的名字要说 `ich heiße …`、`اسمي …`、`제 이름은 …`。

## 按句判断语言

多语言版里，韩、俄、阿三种看文字就能认出。西、法、德与英语共用拉丁字母，靠 `crates/cli/data/*.txt` 里的常用词和
`ñ`、`ß`、`ç` 这类字母判断：外语词必须多于英语词，否则算英语。看不出来的（人名、`pizza`、算式）沿用正在说的语言。

换了语言也能接着问首都和日期：先问 `what's the capital of Australia?`，再说 `Et du Canada ?`，会答渥太华（`crates/cli/src/topic.rs`）。
换到英语时不行，中文也接不上日期，因为这两种语言的规则与原版保持一致。

太短的句子会认错，例如单独一个 `no` 或 `non` 在对话开头算英语。只用一种语言时，加 `-l es` 或者用单语言版就没有这个问题。

## 求助电话

安全条目里的号码只能是 `crates/bot_intl/tests/phones.rs` 列出的，2026 年 12 月 29 日对照过下面的页面。
**它们的可靠程度不一样**，发布前应由当地人再核对一次：

| 语言 | 覆盖 | 来源 |
|---|---|---|
| 法语 | 法国 | [内政部 masecurite](https://www.masecurite.interieur.gouv.fr/fr/fiches-pratiques/famille-et-aides-aux-victimes/numeros-utiles-nationaux) |
| 德语 | 德国、奥地利、瑞士 | [Hilfetelefon](https://www.hilfetelefon.de/)、[betanet](https://www.betanet.de/notfall-und-beratungsnummern.html) |
| 韩语 | 韩国 | [korea.kr](https://www.korea.kr/news/reporterView.do?newsId=148972268)、[京乡新闻](https://www.khan.co.kr/article/202511010800041) |
| 西班牙语 | 西班牙、墨西哥 | 墨西哥的号码只查到[第三方名录](https://www.mindove.org/ayuda-inmediata/)，没有查到官方页面 |
| 俄语 | 俄罗斯 | [第三方汇总](https://mentavita.app/blog/besplatnaya-psihologicheskaya-pomoshch)，没有查到官方页面 |
| 阿拉伯语 | 埃及、沙特、阿联酋、约旦 | [第三方汇总](https://www.sihtak.com/en/articles/emergency-numbers-arab-countries/)、[Zain](https://sa.zain.com/ar/personal/emergency-number-in-saudi-arabia)；没有给出心理援助热线 |

其他国家的人会看到"拨打当地急救电话"一类的话，或者只看到上面这些国家的号码。

## 修改和添加

| 文件 | 内容 |
|---|---|
| `data/<语言>/know.txt`、`talk.txt`、`safety.txt` | 问答条目，格式见 `crates/rules/src/book.rs` 的开头 |
| `data/<语言>/pack.txt` | 其余功能的说法和回复，每行一个键，说明见 `src/pack.rs` 的开头 |
| `data/<语言>/riddles.txt` | 谜语 |
| `data/countries.txt`、`data/words.txt` | 国家和单词，每种语言一列 |

比较之前会去掉重音和大小写（`Cómo` 与 `como` 相同），条目里的正则也一样，照正常写法写就行。

再加一种语言：新建一个 `data/<语言>` 目录，在 `src/lib.rs` 末尾加一行 `language!`，在两个 `Cargo.toml` 里加 feature，
给两个共用的表各加一列，再在 `crates/cli/src` 的 `language.rs`、`router.rs`、`screen.rs` 里各加一项。
漏掉必需的键时，测试会指出是哪一个。

## 验证

没有原版可以对比，把握不如英文和中文。做过的检查：

| 检查 | 结果 |
|---|---|
| `crates/bot_intl/tests/talk.rs`：每种语言手写的句子和答案，日期题用固定时钟 | 全部通过 |
| 每种语言 14–17 句求助的话，单独说、游戏中说、夹在长文里说、全大写 | 都由安全条目回答；`me muero de risa` 这类夸张说法不会触发 |
| 每种语言 3,600 句随机拼成的话 | 不崩溃，都有回复 |
| 原版英文语料 76,229 行的语言识别 | 25 行判为外语，几乎都是单个外语词或人名 |
| 英文 400 行的回复，与加入这六种语言之前比 | 逐字节相同 |

没有做过的：**母语者审阅**、真实用户语料、胜率评测。知识条目凭常识写成，没有逐条查证来源。
