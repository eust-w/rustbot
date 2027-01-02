# Online

`rustbot --online` may use the network. Without it, or without the cargo feature `online`, it does not.

## What is sent, and where

| For | Goes to | What goes |
|---|---|---|
| A question that the rules cannot answer, or `search for …` | `{language}.wikipedia.org`, then `html.duckduckgo.com` | the question |
| The weather | `geocoding-api.open-meteo.com`, `api.open-meteo.com` | the place |
| How something is done in a programming language | `api.stackexchange.com` | its words in English |
| Projects and libraries | `api.github.com`, `crates.io`, `registry.npmjs.org` | the search words |
| `open https://…`, `open 2` | that site | nothing else |

Each of them also sees your IP address, as any site you visit does. Nothing else of the conversation is sent.

A question is looked up by itself only if it reads as a question and has no name of yours, no "I" or "my", and no long number or
mail address in it. That is a rule over words, and misses things: what you tell it to search for is sent as it is. A cry for
help is answered from the rules and never sent.

Requests say that they come from `chat-client/1.0`. Wikimedia [asks programs for a way to reach whoever runs them](https://foundation.wikimedia.org/wiki/Policy:Wikimedia_Foundation_User-Agent_Policy);
set `RUSTBOT_USER_AGENT` to say so, for example with a mail address.

GitHub shows code only to people who are signed in. `search code for …` works once `RUSTBOT_GITHUB_TOKEN` has a token of yours. It is
sent to `api.github.com` only.

## What to expect

- It quotes the start of an article or the sentence with the words of the question. It does not sum up, and it cannot tell whether
  a page is right. Read the source for anything that matters.
- Questions about news, prices and results get a list of pages, not an answer.
- The rules answer first. When they are wrong about something, `search for …` gets past them.
- Questions on programming are put in English word by word from a small list. What is not in it is left out.
- DuckDuckGo has no interface for programs, so its plain page is read. If that changes or it refuses, only Wikipedia is left.
  GitHub and Stack Overflow allow a limited number of searches for each address.
- It speaks Chinese and English about what it did. In the other languages it gives the text that it found.

## Pages and programs

`rustbot --act` also works a browser and programs, by way of [cua-driver](https://github.com/trycua/cua), which has to be installed
and, on macOS, allowed to use the screen. Each line is one step:

| English | Chinese |
|---|---|
| `open https://… in the browser`, `close the browser` | `用浏览器打开 https://…`、`关闭浏览器` |
| `open Calculator` | `打开计算器` |
| `what's on the page`, `read the page` | `页面上有什么`、`读一下页面` |
| `type … into the … field`, `press enter` | `在……里输入……`、`按回车` |
| `click …` | `点击……` |

- The browser starts with an empty profile, apart from yours: no account of yours is open in it. It closes when RustBot ends, or
  after some minutes without use.
- Links, search buttons, "next" and the like, and the keys of a calculator are clicked at once. Every other button, and Enter outside
  a search field, waits for your "yes". A link can do more than its name says, so look at where it leads.
- If the page has changed since it asked, it does not click.
- It types no passwords, codes or card numbers, going by the name of the field.
- What a page says is only shown. No text of a page is taken for something to do.
- Only the macOS version has been tried. Programs are worked in their first window.
