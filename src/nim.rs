//! Graffiti Nim GUI toolkit model: nimble package manifest parsing
//! and a widget-tree/event model (Graffiti/NimGUI conventions).
#![forbid(unsafe_code)]
use std::collections::BTreeMap;

/// A `*.nimble` package manifest (subset).
#[derive(Debug, Clone, Default)]
pub struct Nimble {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub license: String,
    pub src_dir: String,
    pub bin_dir: String,
    /// `requires "pkg"` dependencies.
    pub requires: Vec<String>,
}

/// Parse nimble key=value lines.
pub fn parse_nimble(text: &str) -> Nimble {
    let mut n = Nimble::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // requires "a", "b"  (list form)
        if let Some(rest) = line.strip_prefix("requires") {
            for tok in rest.split(',') {
                let t = tok.trim().trim_matches('"');
                if !t.is_empty() {
                    n.requires.push(t.to_string());
                }
            }
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let k = line[..eq].trim().to_string();
        let v = line[eq + 1..].trim().trim_matches('"').to_string();
        match k.as_str() {
            "name" => n.name = v,
            "version" => n.version = v,
            "author" => n.author = v,
            "description" => n.description = v,
            "license" => n.license = v,
            "srcDir" => n.src_dir = v,
            "binDir" => n.bin_dir = v,
            _ => {}
        }
    }
    n
}

// ---------- widget tree ----------

/// Graffiti/NimGUI widget kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetKind {
    Window,
    Panel,
    Label,
    Button,
    TextEdit,
    Input,
    Checkbox,
    Radiobutton,
    Combobox,
    Listview,
    Treeview,
    Slider,
    Progress,
    Image,
    Separator,
    Spacer,
    Unknown,
}

impl WidgetKind {
    pub fn parse(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "window" => Self::Window,
            "panel" | "box" | "hbox" | "vbox" => Self::Panel,
            "label" | "text" => Self::Label,
            "button" => Self::Button,
            "textedit" | "textarea" | "editor" => Self::TextEdit,
            "input" | "entry" | "textfield" => Self::Input,
            "checkbox" => Self::Checkbox,
            "radiobutton" => Self::Radiobutton,
            "combobox" | "dropdown" => Self::Combobox,
            "listview" | "list" => Self::Listview,
            "treeview" | "tree" => Self::Treeview,
            "slider" => Self::Slider,
            "progress" | "progressbar" => Self::Progress,
            "image" | "picture" => Self::Image,
            "separator" | "divider" => Self::Separator,
            "spacer" => Self::Spacer,
            _ => Self::Unknown,
        }
    }
}

/// Layout direction for panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Horizontal,
    Vertical,
    Overlay,
    Grid { cols: u32 },
}

/// A widget node.
#[derive(Debug, Clone)]
pub struct Widget {
    pub id: usize,
    pub kind: WidgetKind,
    pub text: String,
    pub layout: Option<Layout>,
    /// children widget ids.
    pub children: Vec<usize>,
    /// parent id (None = root).
    pub parent: Option<usize>,
    /// event callbacks registered (event name → handler id).
    pub events: BTreeMap<String, usize>,
}

/// The UI tree + event registry.
#[derive(Debug, Default)]
pub struct Ui {
    pub widgets: Vec<Widget>,
    /// handler id → name
    pub handlers: Vec<String>,
}

impl Ui {
    pub fn add(&mut self, kind: WidgetKind, parent: Option<usize>) -> usize {
        let id = self.widgets.len();
        self.widgets.push(Widget {
            id,
            kind,
            text: String::new(),
            layout: None,
            children: Vec::new(),
            parent,
            events: BTreeMap::new(),
        });
        if let Some(p) = parent {
            self.widgets[p].children.push(id);
        }
        id
    }

    /// Depth-first walk.
    pub fn walk<'a>(&'a self, root: usize, f: &mut impl FnMut(&'a Widget)) {
        f(&self.widgets[root]);
        for &c in &self.widgets[root].children {
            self.walk(c, f);
        }
    }

    /// Register an event handler; returns handler id.
    pub fn on(&mut self, widget: usize, event: &str, name: &str) -> usize {
        let hid = self.handlers.len();
        self.handlers.push(name.to_string());
        self.widgets[widget].events.insert(event.to_string(), hid);
        hid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nimble() {
        let n = parse_nimble(
            "name = \"myapp\"\nversion = \"1.2.0\"\nauthor = \"A\"\nlicense = \"MIT\"\nsrcDir = \"src\"\nrequires \"chronos\", \"flatty\"\n",
        );
        assert_eq!(n.name, "myapp");
        assert_eq!(n.version, "1.2.0");
        assert_eq!(n.requires, vec!["chronos", "flatty"]);
    }

    #[test]
    fn builds_tree() {
        let mut ui = Ui::default();
        let win = ui.add(WidgetKind::Window, None);
        let panel = ui.add(WidgetKind::Panel, Some(win));
        ui.widgets[panel].layout = Some(Layout::Vertical);
        let btn = ui.add(WidgetKind::Button, Some(panel));
        ui.widgets[btn].text = "OK".into();
        ui.on(btn, "clicked", "on_ok");
        assert_eq!(ui.widgets[win].children, vec![panel]);
        assert_eq!(ui.widgets[panel].children, vec![btn]);
        assert_eq!(ui.handlers, vec!["on_ok".to_string()]);
    }

    #[test]
    fn walk_visits_all() {
        let mut ui = Ui::default();
        let r = ui.add(WidgetKind::Window, None);
        let a = ui.add(WidgetKind::Panel, Some(r));
        let _b = ui.add(WidgetKind::Button, Some(a));
        let mut count = 0;
        ui.walk(r, &mut |_| count += 1);
        assert_eq!(count, 3);
    }
}
