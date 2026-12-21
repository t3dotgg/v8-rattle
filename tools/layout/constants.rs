//! Which statics never change. The compiler takes a static for a constant only if no raw pointer and no pointer to a function is in it, so for it a table of virtual functions
//! is a variable. In the source both have a type of their own, `rt::Const` and `rt::Global`: what C++ says of them. tools/pointers.py writes a list of that.

use std::collections::HashMap;

/// By the names of the file's module and of the static: whether each static of that name there is a constant. Within the module it may be in a function or in a module inside.
#[derive(Default)]
pub struct Constants(HashMap<String, HashMap<String, bool>>);

impl Constants {
    /// A line for each: `+` or `-`, the module, the name.
    pub fn read(text: &str) -> Constants {
        let mut all: HashMap<String, HashMap<String, bool>> = HashMap::new();
        for line in text.lines() {
            let words: Vec<&str> = line.split(' ').collect();
            let [sign @ ("+" | "-"), module, name] = words[..] else { panic!("the list of constants has a line `{line}`") };
            all.entry(module.to_string()).or_default().insert(name.to_string(), sign == "+");
        }
        Constants(all)
    }

    pub fn has(&self, name: &[u8]) -> bool {
        let Ok(name) = std::str::from_utf8(name) else { return false };
        let Some((mut module, name)) = name.rsplit_once("::") else { return false };
        loop {
            if let Some(is_constant) = self.0.get(module).and_then(|it| it.get(name)) {
                return *is_constant;
            }
            let Some((outer, _)) = module.rsplit_once("::") else { return false };
            module = outer;
        }
    }
}
