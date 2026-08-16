use mlua::prelude::*;

pub const FENNEL: &str = include_str!("fennel-1.6.1.lua");

pub struct WyvEngine {
    vm: Lua,
}

impl WyvEngine {
    pub fn new() -> LuaResult<Self> {
        let vm = Lua::new();
        vm.globals()
            .set("fennel", vm.load(FENNEL).eval::<LuaTable>()?)?;
        vm.globals()
            .set("fennel", vm.load(FENNEL).eval::<LuaTable>()?)?;
        vm.load(r#"fennel.install({allowedGlobals = {"listen-for"}).dofile("init.fnl")"#)
            .exec()?;

        Ok(Self { vm })
    }
}

#[derive(Default)]
struct Wyvern {}

impl LuaUserData for Wyvern {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut("add", |_, mut this, value: i32| {
            this.0 += value;
            Ok(())
        });
    }
}
