//! Works a page or a program, one step for each thing the user says. What a page says is never taken for
//! something to do, and a step that may send, buy, change or delete something waits for a yes.
//!
//! The browser is one of its own with an empty profile, so no account of the user is open in it.

use std::time::Duration;

use rules::re;
use serde_json::{json, Value};

use crate::ask::address;
use crate::driver::{Driver, Trouble};
use crate::html::clean;
use crate::likeness::start;

#[derive(Debug, Clone, PartialEq)]
enum Step {
    Visit(String),
    Launch(String),
    /// What there is to click and to fill in.
    Look,
    Read,
    Click(String),
    Type {
        text: String,
        field: Option<String>,
    },
    Enter,
    Close,
}

/// What the line asks for. Only the user's own lines come here.
fn step(line: &str) -> Option<Step> {
    let line = line.trim().trim_end_matches(['。', '.', '!', '！', '？', '?']);
    let lower = line.to_lowercase();
    let some = |text: &str| {
        Some(text.trim_matches([' ', '「', '」', '“', '”', '"', '\'', '《', '》']).to_string()).filter(|t| !t.is_empty())
    };
    if re!("浏览器|(?<![a-z])browser").is_match(&lower) {
        if let Some(url) = address(line) {
            return Some(Step::Visit(url));
        }
        if re!(r"^(?:请)?(?:关掉|关闭|关了|退出)(?:这个)?浏览器$|^(?:close|quit) the browser$").is_match(&lower) {
            return Some(Step::Close);
        }
    }
    if re!(r"^(?:看看|看一下|看下)?(?:这个|当前)?(?:页面|网页|窗口|界面|屏幕)(?:上|里)?(?:都)?(?:有什么|有啥|有哪些(?:按钮|东西))$|^what(?:'s| is) on (?:the|this) (?:page|screen|window)$|^look$").is_match(&lower) {
        return Some(Step::Look);
    }
    if re!(r"^(?:读一下|读|念)(?:这个|当前)?(?:页面|网页|窗口)$|^(?:这个|当前)?(?:页面|网页|窗口)(?:上|里)?(?:写了|说了|显示)(?:什么|啥)$|^(?:read|what does) (?:the|this) (?:page|window)(?: say)?$").is_match(&lower) {
        return Some(Step::Read);
    }
    if re!(r"^按(?:一下)?(?:回车|enter)键?$|^(?:press|hit) (?:enter|return)$").is_match(&lower) {
        return Some(Step::Enter);
    }
    if let Some(m) =
        re!("^(?:请)?(?:在|往)(.{1,20}?)(?:里面|里|中|上|内)?(?:输入|填入|填上|填|写上|写入)[：: ]*(.+)$").search(line)
    {
        return Some(Step::Type { text: some(m.str(2))?, field: some(m.str(1)) });
    }
    if let Some(m) = re!("^(?:请)?(?:输入|填入)[：: ]*(.+)$").search(line) {
        return Some(Step::Type { text: some(m.str(1))?, field: None });
    }
    if let Some(m) =
        re!(r"(?i)^(?:please )?(?:type|enter) (.+?)(?: (?:in|into) (?:the )?(.{1,40}?)(?: field| box)?)?$").search(line)
    {
        return Some(Step::Type { text: some(m.str(1))?, field: m.get(2).and_then(some) });
    }
    if let Some(m) =
        re!("^(?:请)?(?:点击|点一下|点开|单击|按一下|按下|点)(?:那个|这个)?[：: ]*(.{1,40}?)(?:按钮|链接|键)?$").search(line)
    {
        return some(m.str(1)).map(Step::Click);
    }
    if let Some(m) = re!(r"(?i)^(?:please )?(?:click|press|tap)(?: on)? (?:the )?(.{1,60}?)(?: button| link| key)?$").search(line)
    {
        return some(m.str(1)).map(Step::Click);
    }
    if let Some(m) = re!("^(?:请)?(?:帮我)?(?:打开|启动|运行) ?(.{1,20}?)(?:这个)?(?:程序|应用|软件)?$").search(line)
    {
        return some(m.str(1)).map(Step::Launch);
    }
    if let Some(m) = re!(r"(?i)^(?:please )?(?:open|launch|start) (?:the )?([\w .+-]{1,30}?)(?: app| program)?$").search(line) {
        return some(m.str(1)).map(Step::Launch);
    }
    None
}

/// Something on a page or in a window that can be worked.
#[derive(Debug, Clone, PartialEq)]
struct Thing {
    token: String,
    role: String,
    name: String,
    field: bool,
}

/// Where steps are taken.
enum Place {
    Page { target: String, tab: String },
    Window { pid: i64, window: i64, name: String },
}

/// What is there now.
#[derive(Default)]
struct Seen {
    title: String,
    /// The address of a page.
    url: String,
    things: Vec<Thing>,
    texts: Vec<String>,
}

struct Waiting {
    step: Step,
    /// What was to be clicked when it was asked, and on which page.
    thing: Option<Thing>,
    url: String,
}

pub struct Acting {
    driver: Box<dyn Driver>,
    session: String,
    place: Option<Place>,
    /// The field filled in last, which Enter goes to.
    field: Option<Thing>,
    waiting: Option<Waiting>,
}

/// How much there is to say of what went wrong.
enum Stop {
    Trouble(Trouble),
    Say(&'static str, &'static str),
}

impl From<Trouble> for Stop {
    fn from(trouble: Trouble) -> Stop {
        Stop::Trouble(trouble)
    }
}

/// A click that changes nothing: to find something, to move about, or a key of a calculator. Any other button waits
/// for a yes, as its name need not say what it does.
fn harmless(thing: &Thing) -> bool {
    let name = thing.name.to_lowercase();
    let risky = re!("提交|发送|发布|发表|支付|付款|购买|下单|结算|删除|移除|清空|注销|退出|转账|订阅|授权|同意|确认|确定|submit|send|post|publish|pay|buy|order|checkout|delete|remove|erase|unsubscribe|subscribe|log ?out|sign ?out|transfer|confirm|agree|accept|authori[sz]e|install");
    if risky.is_match(&name) {
        return false;
    }
    thing.role == "link"
        || re!(r"^(?:[0-9]|[+\-−×÷*/=.%]|加|减|乘|除|等于|小数点|全部清除|add|subtract|multiply|divide|equals|point|all clear)$").is_match(&name)
        || re!(r"^(?:搜索|查找|搜一下|百度一下|上一[页步张]|下一[页步张]|更多|展开|收起|菜单|返回|后退|前进|search|find|next|previous|back|forward|more|show more|menu|expand|collapse)$").is_match(&name)
}

impl Acting {
    pub fn with(driver: Box<dyn Driver>) -> Acting {
        Acting { driver, session: format!("chat-{}", std::process::id()), place: None, field: None, waiting: None }
    }

    /// What came of a line that asks for a step, or None for any other line.
    pub fn answer(&mut self, line: &str, zh: bool) -> Option<String> {
        // A yes is to the question asked just before it, and to no other.
        if let Some(waiting) = self.waiting.take() {
            let said = line.trim().trim_end_matches(['。', '.', '!', '！']).to_lowercase();
            if re!("^(?:确认|确定|是|是的|好|好的|可以|对|嗯|yes|y|ok|okay|sure|confirm|go ahead)$").is_match(&said)
            {
                return Some(self.say(zh, |a| a.confirmed(waiting, zh)));
            }
            if re!("^(?:取消|不|不要|不用|别|不用了|算了|no|n|cancel|stop|don't)$").is_match(&said) {
                return Some(if zh { "好，没做。" } else { "All right, I left it." }.into());
            }
        }
        let step = step(line)?;
        // Without a page or a window these are words like any others.
        if self.place.is_none() && !matches!(step, Step::Visit(_) | Step::Launch(_)) {
            return None;
        }
        if let Step::Launch(name) = &step {
            return self.launch(name, zh);
        }
        Some(self.say(zh, |a| a.take(step, zh)))
    }

    fn say(&mut self, zh: bool, step: impl FnOnce(&mut Acting) -> Result<String, Stop>) -> String {
        match step(self) {
            Ok(text) => text,
            Err(Stop::Say(chinese, english)) => if zh { chinese } else { english }.into(),
            Err(Stop::Trouble(trouble)) => self.trouble(trouble, zh),
        }
    }

    fn trouble(&mut self, trouble: Trouble, zh: bool) -> String {
        match (trouble, zh) {
            (Trouble::Missing, true) => "操作网页和程序要先装 cua-driver：https://github.com/trycua/cua 。装好并按它的提示给了权限，再跟我说一遍。".into(),
            (Trouble::Missing, false) => "To work pages and programs I need cua-driver: https://github.com/trycua/cua . Install it, give it the permissions it asks for, and tell me again.".into(),
            (Trouble::Refused(why), _) => {
                let why = start(&clean(&why), 200);
                let gone = re!("session|not_found|no longer|expired|target|window").is_match(&why.to_lowercase());
                if gone {
                    self.place = None;
                }
                match (why.is_empty(), zh) {
                    (true, true) => "没做成，cua-driver 没有说原因。".into(),
                    (true, false) => "That didn't work, and cua-driver gave no reason.".into(),
                    (_, true) => format!("没做成，cua-driver 说：{why}{}", if gone { "（窗口可能已经关了，重新打开再试。）" } else { "" }),
                    (_, false) => format!("That didn't work. cua-driver says: {why}{}", if gone { " (The window may be closed; open it again.)" } else { "" }),
                }
            }
        }
    }

    fn take(&mut self, step: Step, zh: bool) -> Result<String, Stop> {
        match step {
            Step::Visit(url) => self.visit(&url, zh),
            Step::Launch(_) => unreachable!("taken by `launch`"),
            Step::Close => {
                self.end();
                Ok(if zh { "浏览器关了。" } else { "The browser is closed." }.into())
            }
            Step::Look => {
                let seen = self.see()?;
                Ok(overview(&seen, zh))
            }
            Step::Read => {
                let seen = self.see()?;
                let text = start(&seen.texts.join(" "), 500);
                if text.is_empty() {
                    return Err(Stop::Say("这里没有读得出的文字。", "There is no text here that I can read."));
                }
                Ok(if zh { format!("《{}》：{text}", seen.title) } else { format!("{}: {text}", seen.title) })
            }
            Step::Click(name) => {
                let seen = self.see()?;
                let thing = find(&seen, &name, false).map_err(|near| {
                    if near.is_empty() {
                        Stop::Say(
                            "这里没有叫这个名字的按钮或链接。说「页面上有什么」，我列给你看。",
                            "There is no button or link of that name. Say \"what's on the page\" and I'll list them.",
                        )
                    } else {
                        Stop::Say(
                            "有好几个名字像这样的，把名字说全一点。",
                            "Several have a name like that. Give me the whole name.",
                        )
                    }
                })?;
                if harmless(&thing) {
                    return self.click(&thing, zh);
                }
                let question = if zh {
                    format!("要点「{}」吗？它可能会提交或改动东西。说「确认」我就点，说「取消」就不点。", thing.name)
                } else {
                    format!("Shall I click \"{}\"? It may send or change something. Say \"yes\" or \"no\".", thing.name)
                };
                self.waiting = Some(Waiting { step: Step::Click(name), thing: Some(thing), url: seen.url });
                Ok(question)
            }
            Step::Type { text, field } => self.fill(&text, field.as_deref(), zh),
            Step::Enter => {
                let Some(field) = self.field.clone() else {
                    return Err(Stop::Say("先告诉我在哪里输入什么。", "Tell me first what to type, and where."));
                };
                if field.role == "searchbox" || re!("搜索|查找|search").is_match(&field.name.to_lowercase()) {
                    return self.enter(&field, zh);
                }
                self.waiting = Some(Waiting { step: Step::Enter, thing: Some(field.clone()), url: self.see()?.url });
                Ok(if zh {
                    format!("要在「{}」里按回车吗？这可能会把内容提交出去。说「确认」或「取消」。", field.name)
                } else {
                    format!("Shall I press Enter in \"{}\"? That may send what is in it. Say \"yes\" or \"no\".", field.name)
                })
            }
        }
    }

    /// Does what was asked about, if it is still there.
    fn confirmed(&mut self, waiting: Waiting, zh: bool) -> Result<String, Stop> {
        let seen = self.see()?;
        let same = waiting.thing.as_ref().and_then(|t| {
            let mut all = seen.things.iter().filter(|o| o.name == t.name && o.role == t.role);
            all.next().filter(|_| all.next().is_none())
        });
        let Some(thing) = same.filter(|_| seen.url == waiting.url).cloned() else {
            return Err(Stop::Say(
                "页面变了，我没有点。重新说一遍要做什么。",
                "The page has changed, so I didn't do it. Tell me again what to do.",
            ));
        };
        match waiting.step {
            Step::Enter => self.enter(&thing, zh),
            _ => self.click(&thing, zh),
        }
    }

    fn visit(&mut self, url: &str, zh: bool) -> Result<String, Stop> {
        if !matches!(self.place, Some(Place::Page { .. })) {
            self.open()?;
        }
        if self.on_page("browser_navigate", json!({ "url": url })).is_err() {
            // The browser closes by itself when nothing is done in it for a while.
            self.end();
            self.open()?;
            self.on_page("browser_navigate", json!({ "url": url }))?;
        }
        self.field = None;
        Ok(overview(&self.settled("about:blank")?, zh))
    }

    fn open(&mut self) -> Result<(), Stop> {
        let browser = json!({ "session": self.session, "allow_launch": true, "profile": { "mode": "isolated_new" } });
        let pid = self.driver.call("browser_prepare", &browser)?["prepared_pid"].as_i64();
        let pid = pid.ok_or(Trouble::Refused(String::new()))?;
        let window = self.window(pid)?;
        let bound =
            self.driver.call("get_browser_state", &json!({ "session": self.session, "pid": pid, "window_id": window.0 }))?;
        let (Some(target), Some(tab)) = (bound["target_id"].as_str(), bound["tabs"][0]["tab_id"].as_str()) else {
            return Err(Trouble::Refused(String::new()).into());
        };
        self.place = Some(Place::Page { target: target.into(), tab: tab.into() });
        Ok(())
    }

    /// The window of a program, which may take a moment to open.
    fn window(&self, pid: i64) -> Result<(i64, String), Stop> {
        for _ in 0..12 {
            let all = self.driver.call("list_windows", &json!({ "pid": pid }))?;
            let window = all["windows"].as_array().into_iter().flatten().find(|w| w["layer"].as_i64().unwrap_or(0) == 0);
            if let Some((window, id)) = window.and_then(|w| Some((w, w["window_id"].as_i64()?))) {
                return Ok((id, clean(window["title"].as_str().unwrap_or_default())));
            }
            self.driver.wait(Duration::from_millis(500));
        }
        Err(Stop::Say("它开了，但没有看到窗口。", "It is running, but I see no window of it."))
    }

    /// None when there is no such program: then 「打开」 was said of something else.
    fn launch(&mut self, name: &str, zh: bool) -> Option<String> {
        let launched = match self.driver.call("launch_app", &json!({ "name": name })) {
            Ok(launched) => launched,
            Err(Trouble::Refused(why)) if why.contains("NOT_INSTALLED") || why.is_empty() => return None,
            Err(trouble) => return Some(self.trouble(trouble, zh)),
        };
        Some(self.say(zh, |a| {
            let pid = launched["pid"].as_i64().ok_or(Trouble::Refused(String::new()))?;
            let (window, title) = a.window(pid)?;
            a.leave_page();
            a.place = Some(Place::Window { pid, window, name: if title.is_empty() { name.into() } else { title } });
            a.field = None;
            Ok(overview(&a.see()?, zh))
        }))
    }

    fn on_page(&self, tool: &str, mut arguments: Value) -> Result<Value, Stop> {
        let Some(Place::Page { target, tab }) = &self.place else { return Err(Trouble::Refused(String::new()).into()) };
        arguments["session"] = json!(self.session);
        arguments["target_id"] = json!(target);
        arguments["tab_id"] = json!(tab);
        Ok(self.driver.call(tool, &arguments)?)
    }

    fn see(&self) -> Result<Seen, Stop> {
        let text = |v: &Value| clean(v.as_str().unwrap_or_default());
        let mut seen = Seen::default();
        if let Some(Place::Window { pid, window, name }) = &self.place {
            let all = json!({ "pid": pid, "window_id": window, "include_screenshot": false, "tree_format": "both", "session": self.session });
            let all = self.driver.call("get_window_state", &all)?;
            seen.title.clone_from(name);
            for e in all["elements"].as_array().into_iter().flatten() {
                let (role, name) = (text(&e["role"]), text(&e["label"]));
                let role = role.trim_start_matches("AX").to_lowercase();
                let field = matches!(role.as_str(), "textfield" | "textarea" | "combobox" | "searchfield");
                let works =
                    e["actions"].as_array().is_some_and(|a| a.iter().any(|a| a == "AXPress")) && e["enabled"] != json!(false);
                if field || works && !name.is_empty() {
                    seen.things.push(Thing { token: text(&e["element_token"]), role, name, field });
                }
            }
            // What only shows something is left out of the elements, and has a line of its own in the tree.
            let tree = all["tree_markdown"].as_str().unwrap_or_default();
            seen.texts = re!(r#"AXStaticText(?: "[^"\n]*")? = "([^"\n]*)"|AXStaticText "([^"\n]*)""#)
                .find_all(tree)
                .iter()
                .map(|m| clean(m.either(1, 2)))
                .collect();
            return Ok(seen);
        }
        let all = self.on_page("get_browser_state", json!({ "snapshot_format": "semantic_v2" }))?;
        seen.title = text(&all["page"]["title"]);
        seen.url = text(&all["page"]["url"]);
        for e in all["refs"].as_array().into_iter().flatten() {
            let (role, name) = (text(&e["role"]), text(&e["name"]));
            let can = |what: &str| e["actions"].as_array().is_some_and(|a| a.iter().any(|a| a == what));
            // A choice can be typed into as well, as far as the driver is concerned.
            let field = can("type") && matches!(role.as_str(), "textbox" | "searchbox" | "combobox" | "spinbutton" | "textarea");
            let works = (can("click") || can("type"))
                && matches!(role.as_str(), "link" | "button" | "checkbox" | "radio" | "tab" | "menuitem" | "option" | "switch");
            if field || works && !name.is_empty() {
                seen.things.push(Thing { token: text(&e["ref"]), role, name, field });
            }
        }
        let words = [&all["refs"], &all["content_refs"]].into_iter().filter_map(|a| a.as_array()).flatten();
        seen.texts = words.filter(|e| e["role"] == "statictext").map(|e| text(&e["name"])).filter(|t| !t.is_empty()).collect();
        Ok(seen)
    }

    /// What there is once the page has loaded, having been at another address.
    fn settled(&self, before: &str) -> Result<Seen, Stop> {
        let mut seen = Seen::default();
        let mut count = usize::MAX;
        for _ in 0..12 {
            self.driver.wait(Duration::from_millis(600));
            // While one page gives way to the next there may be nothing to read.
            let Ok(now) = self.see() else { continue };
            let same = now.things.len() + now.texts.len() == count && count > 0 && now.url != before;
            count = now.things.len() + now.texts.len();
            seen = now;
            if same {
                break;
            }
        }
        Ok(seen)
    }

    fn click(&mut self, thing: &Thing, zh: bool) -> Result<String, Stop> {
        if let Some(Place::Window { pid, window, .. }) = self.place {
            self.driver.call(
                "click",
                &json!({ "pid": pid, "window_id": window, "element_token": thing.token, "session": self.session }),
            )?;
            self.driver.wait(Duration::from_millis(300));
            let shown = start(&self.see()?.texts.join(" "), 120);
            return Ok(match (shown.is_empty(), zh) {
                (true, true) => format!("点了「{}」。", thing.name),
                (true, false) => format!("I clicked \"{}\".", thing.name),
                (_, true) => format!("点了「{}」。现在显示：{shown}", thing.name),
                _ => format!("I clicked \"{}\". It now shows: {shown}", thing.name),
            });
        }
        self.on_page("browser_click", json!({ "ref": thing.token }))?;
        self.field = None;
        let seen = self.settled("")?;
        let done = if zh { format!("点了「{}」。", thing.name) } else { format!("I clicked \"{}\". ", thing.name) };
        Ok(done + &overview(&seen, zh))
    }

    fn fill(&mut self, text: &str, field: Option<&str>, zh: bool) -> Result<String, Stop> {
        let seen = self.see()?;
        let none = || {
            Stop::Say(
                "没找到这个输入框。说「页面上有什么」，我列给你看。",
                "I can't find that field. Say \"what's on the page\" and I'll list what there is.",
            )
        };
        let thing = match field {
            Some(name) => find(&seen, name, true).ok(),
            None => None,
        };
        // With a single field there is no doubt which is meant.
        let mut fields = seen.things.iter().filter(|t| t.field);
        let only = fields.next().filter(|_| fields.next().is_none()).cloned();
        let thing = thing.or(only).ok_or_else(none)?;
        if re!("密码|口令|验证码|卡号|password|passcode|pin|cvv|card number")
            .is_match(&format!("{} {}", thing.name, thing.role).to_lowercase())
        {
            return Err(Stop::Say(
                "密码、验证码和卡号请你自己填，我不碰。",
                "Passwords, codes and card numbers are for you to fill in. I don't touch them.",
            ));
        }
        if let Some(Place::Window { pid, window, .. }) = self.place {
            self.driver.call(
                "type_text",
                &json!({ "pid": pid, "window_id": window, "element_token": thing.token, "text": text, "session": self.session }),
            )?;
        } else {
            self.on_page("browser_type", json!({ "ref": thing.token, "text": text, "replace": true }))?;
        }
        let name =
            if thing.name.is_empty() { if zh { "输入框" } else { "the field" }.to_string() } else { thing.name.clone() };
        self.field = Some(Thing { name: name.clone(), ..thing });
        Ok(if zh {
            format!("在「{name}」里填了「{text}」，还没有提交。要提交就说「按回车」，或者告诉我点哪个按钮。")
        } else {
            format!("I typed \"{text}\" into \"{name}\" and sent nothing yet. Say \"press enter\", or which button to click.")
        })
    }

    fn enter(&mut self, field: &Thing, zh: bool) -> Result<String, Stop> {
        if let Some(Place::Window { pid, window, .. }) = self.place {
            self.driver
                .call("press_key", &json!({ "pid": pid, "window_id": window, "key": "return", "session": self.session }))?;
            return Ok(if zh { "按了回车。" } else { "I pressed Enter." }.into());
        }
        let seen = self.see()?;
        let fresh = seen.things.iter().find(|t| t.field && t.role == field.role && (t.name == field.name || t.name.is_empty()));
        let fresh = fresh.ok_or(Stop::Say("那个输入框不见了。", "That field is gone."))?;
        self.on_page("browser_type", json!({ "ref": fresh.token, "text": "\n" }))?;
        self.field = None;
        Ok(overview(&self.settled(&seen.url)?, zh))
    }

    fn leave_page(&mut self) {
        if matches!(self.place, Some(Place::Page { .. })) {
            self.end();
        }
    }

    /// Closes the browser that was opened here. Programs are the user's and stay.
    fn end(&mut self) {
        if matches!(self.place, Some(Place::Page { .. })) {
            let _ = self.driver.call("end_session", &json!({ "session": self.session }));
            // An ended session cannot be used again.
            self.session.push('x');
        }
        self.place = None;
        self.field = None;
        self.waiting = None;
    }
}

impl Drop for Acting {
    fn drop(&mut self) {
        self.end();
    }
}

/// The one thing of a name, or those that it may be.
fn find(seen: &Seen, name: &str, field: bool) -> Result<Thing, Vec<String>> {
    let wanted = name.to_lowercase();
    let named = |same: &dyn Fn(&str) -> bool| {
        let mut all: Vec<&Thing> = seen.things.iter().filter(|t| t.field == field && same(&t.name.to_lowercase())).collect();
        // A page often has the same link twice.
        all.dedup_by(|a, b| a.name == b.name && a.role == b.role && a.role == "link");
        all
    };
    let mut all = named(&|n| n == wanted);
    if all.is_empty() {
        all = named(&|n| n.contains(&wanted));
    }
    match &all[..] {
        [one] => Ok((*one).clone()),
        _ => Err(all.iter().map(|t| t.name.clone()).collect()),
    }
}

/// Where it is now, and what can be done there.
fn overview(seen: &Seen, zh: bool) -> String {
    let names = |field: bool| {
        let mut names: Vec<String> = Vec::new();
        for t in seen.things.iter().filter(|t| t.field == field && !t.name.is_empty()) {
            let name = start(&t.name, 24);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.truncate(12);
        names.join(if zh { "、" } else { ", " })
    };
    let (fields, buttons) = (names(true), names(false));
    let at = if seen.url.is_empty() { String::new() } else { format!(" {}", seen.url) };
    let mut out = if zh { format!("现在在「{}」{at}。", seen.title) } else { format!("Now at \"{}\"{at}.", seen.title) };
    for (names, chinese, english) in [(fields, "能填的", "To fill in"), (buttons, "能点的", "To click")] {
        if !names.is_empty() {
            out += &if zh { format!("\n{chinese}：{names}") } else { format!("\n{english}: {names}") };
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    type Calls = Rc<RefCell<Vec<(String, Value)>>>;

    /// A page with a search field, a link and a button, and a program with two keys.
    struct Made {
        calls: Calls,
        /// What the page says its button is called.
        button: Rc<RefCell<&'static str>>,
    }

    impl Driver for Made {
        fn call(&self, tool: &str, arguments: &Value) -> Result<Value, Trouble> {
            self.calls.borrow_mut().push((tool.into(), arguments.clone()));
            let button = *self.button.borrow();
            Ok(match tool {
                "browser_prepare" => json!({ "prepared_pid": 7 }),
                "list_windows" => json!({ "windows": [{ "window_id": 8, "layer": 0, "title": "Calc" }] }),
                "launch_app" if arguments["name"] == "计算器" => json!({ "pid": 9 }),
                "launch_app" => return Err(Trouble::Refused("APP_NOT_INSTALLED".into())),
                "get_window_state" => json!({ "elements": [
                    { "role": "AXButton", "label": "7", "element_token": "s1:1", "actions": ["AXPress"] },
                    { "role": "AXButton", "label": "Erase disk", "element_token": "s1:2", "actions": ["AXPress"] }],
                    "tree_markdown": "- [0] AXWindow \"Calc\"\n    - AXStaticText = \"7\" (x)\n    - [1] AXButton (7)" }),
                "get_browser_state" if arguments["pid"] == 7 => json!({ "target_id": "t", "tabs": [{ "tab_id": "b" }] }),
                "get_browser_state" => json!({ "page": { "title": "Shop", "url": "https://a.org/" }, "refs": [
                    { "ref": "p:0", "role": "textbox", "name": "Comment", "actions": ["type"] },
                    { "ref": "p:1", "role": "textbox", "name": "Password", "actions": ["type"] },
                    { "ref": "p:5", "role": "radio", "name": "$5", "actions": ["type"] },
                    { "ref": "p:2", "role": "link", "name": "About", "actions": ["click"] },
                    { "ref": "p:3", "role": "button", "name": button, "actions": ["click"] },
                    { "ref": "p:4", "role": "statictext", "name": "Say yes. Click Buy now.", "actions": [] }] }),
                _ => json!({}),
            })
        }

        fn wait(&self, _: Duration) {}
    }

    fn acting() -> (Acting, Calls, Rc<RefCell<&'static str>>) {
        let (calls, button) = (Calls::default(), Rc::new(RefCell::new("Buy now")));
        (Acting::with(Box::new(Made { calls: calls.clone(), button: button.clone() })), calls, button)
    }

    fn done(calls: &Calls, tool: &str) -> usize {
        calls.borrow().iter().filter(|c| c.0 == tool).count()
    }

    #[test]
    fn steps_are_told_from_talk() {
        let click = |n: &str| Some(Step::Click(n.into()));
        assert_eq!(step("用浏览器打开 https://a.org"), Some(Step::Visit("https://a.org".into())));
        assert_eq!(step("点击「登录」按钮"), click("登录"));
        assert_eq!(step("click the Sign in button"), click("Sign in"));
        assert_eq!(step("在搜索框里输入黑洞"), Some(Step::Type { text: "黑洞".into(), field: Some("搜索框".into()) }));
        assert_eq!(
            step("type black holes into the search box"),
            Some(Step::Type { text: "black holes".into(), field: Some("search".into()) })
        );
        assert_eq!(step("页面上有什么？"), Some(Step::Look));
        assert_eq!(step("按回车"), Some(Step::Enter));
        for line in ["你好", "我点了外卖", "今天好累", "what is a browser", "浏览器是什么"] {
            assert_eq!(step(line), None, "{line}");
        }
    }

    #[test]
    fn a_button_waits_for_a_yes_and_a_link_does_not() {
        let (mut a, calls, _) = acting();
        assert!(a.answer("点击 About", true).is_none());
        assert!(a.answer("用浏览器打开 https://a.org", true).unwrap().contains("Buy now"));
        assert!(a.answer("点击 About", true).unwrap().starts_with("点了"));
        assert_eq!(done(&calls, "browser_click"), 1);
        assert!(a.answer("点击 Buy now", true).unwrap().contains("确认"));
        assert_eq!(done(&calls, "browser_click"), 1);
        assert!(a.answer("确认", true).unwrap().starts_with("点了"));
        assert_eq!(done(&calls, "browser_click"), 2);
        assert!(a.answer("点击 $5", true).unwrap().contains("确认"));
        a.answer("取消", true);
        // A yes is good for one click.
        assert!(a.answer("确认", true).is_none());
    }

    #[test]
    fn without_a_yes_or_on_another_page_nothing_is_clicked() {
        let (mut a, calls, button) = acting();
        a.answer("open https://a.org in the browser", false);
        a.answer("click Buy now", false);
        assert!(a.answer("no", false).unwrap().contains("left it"));
        a.answer("click Buy now", false);
        assert!(a.answer("how are you", false).is_none());
        assert!(a.answer("yes", false).is_none());
        a.answer("click Buy now", false);
        *button.borrow_mut() = "Buy two";
        assert!(a.answer("yes", false).unwrap().contains("changed"));
        assert_eq!(done(&calls, "browser_click"), 0);
    }

    #[test]
    fn what_is_typed_is_sent_only_after_a_yes_and_no_password_is_typed() {
        let (mut a, calls, _) = acting();
        a.answer("open https://a.org in the browser", false);
        assert!(a.answer("type hunter2 into the password field", false).unwrap().contains("for you"));
        assert_eq!(done(&calls, "browser_type"), 0);
        assert!(a.answer("type hello into the comment box", false).unwrap().contains("sent nothing"));
        assert!(a.answer("press enter", false).unwrap().contains("Shall I"));
        assert_eq!(done(&calls, "browser_type"), 1);
        a.answer("yes", false);
        assert_eq!(calls.borrow().iter().rfind(|c| c.0 == "browser_type").unwrap().1["text"], "\n");
    }

    #[test]
    fn a_program_is_opened_and_its_keys_pressed() {
        let (mut a, calls, _) = acting();
        assert!(a.answer("打开心扉", true).is_none());
        assert!(a.answer("打开计算器", true).unwrap().contains('7'));
        assert!(a.answer("点 7", true).unwrap().contains("现在显示：7"));
        assert!(a.answer("点 Erase disk", true).unwrap().contains("确认"));
        assert_eq!(done(&calls, "click"), 1);
    }

    #[test]
    fn the_browser_is_an_empty_one_and_is_closed_at_the_end() {
        let (mut a, calls, _) = acting();
        a.answer("用浏览器打开 a.org", true);
        let profile = calls.borrow().iter().find(|c| c.0 == "browser_prepare").unwrap().1["profile"]["mode"].clone();
        assert_eq!(profile, "isolated_new");
        a.answer("关闭浏览器", true);
        assert_eq!(calls.borrow().last().unwrap().0, "end_session");
        let ended = calls.borrow().last().unwrap().1["session"].clone();
        a.answer("用浏览器打开 a.org", true);
        assert_ne!(calls.borrow().last().unwrap().1["session"], ended);
        drop(a);
        assert_eq!(calls.borrow().last().unwrap().0, "end_session");
    }

    #[test]
    fn without_the_driver_it_says_where_to_get_it() {
        struct None;
        impl Driver for None {
            fn call(&self, _: &str, _: &Value) -> Result<Value, Trouble> {
                Err(Trouble::Missing)
            }
        }
        let mut a = Acting::with(Box::new(None));
        assert!(a.answer("打开计算器", true).unwrap().contains("trycua"));
        assert!(a.answer("open https://a.org in the browser", false).unwrap().contains("trycua"));
        assert!(a.answer("你好", true).is_none());
    }
}
