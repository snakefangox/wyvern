use mlua::{chunk, prelude::*};

pub const FENNEL: &str = include_str!("fennel-1.6.1.lua");

pub struct WyvEngine {
    vm: Lua,
}

impl WyvEngine {
    pub fn new() -> LuaResult<Self> {
        let vm = create_fnl_vm()?;

        load_wyv_module(&vm)?;

        Ok(Self { vm })
    }

    pub fn init(&self) -> LuaResult<()> {
        self.vm
            .load(chunk! {
                require("init")
            })
            .exec()?;

        Ok(())
    }

    pub fn emit(&self, event: &str, value: impl IntoLuaMulti + Clone) -> LuaResult<()> {
        let listeners: LuaTable = self.vm.globals().get_path("wyv['listeners']")?;

        if listeners.contains_key(event)? {
            let l: LuaTable = listeners.get(event)?;
            l.for_each(|_: LuaNumber, f: LuaFunction| {
                f.call::<()>(value.clone())?;
                Ok(())
            })?;
        }

        Ok(())
    }
}

fn create_fnl_vm() -> LuaResult<Lua> {
    let vm = Lua::new();

    vm.globals()
        .set("fnl", vm.load(FENNEL).eval::<LuaTable>()?)?;
    vm.load(chunk! {
        fnl.install({allowedGlobals = {"fnl", "wyv", "print"}})
        table.insert(package.loaders or package.searchers, fnl.searcher)
    })
    .exec()?;

    vm.globals().set(
        "print",
        vm.create_function(|l, val: LuaValue| {
            tracing::info!(
                "Fnl: {}",
                l.globals()
                    .get_path::<LuaFunction>("fnl['view']")?
                    .call::<String>(val.clone())?
            );

            Ok(val)
        })?,
    )?;

    Ok(vm)
}

fn load_wyv_module(vm: &Lua) -> LuaResult<()> {
    let wyv = vm.create_table()?;

    wyv.set("listeners", vm.create_table()?)?;
    let listen = vm.create_function(|l, (name, f): (String, LuaFunction)| {
        let listeners: LuaTable = l.globals().get_path("wyv['listeners']")?;
        if !listeners.contains_key(&*name)? {
            listeners.set(&*name, l.create_table()?)?;
        }

        listeners.get::<LuaTable>(&*name)?.push(f)?;

        Ok(())
    })?;

    wyv.set("listen", listen)?;

    vm.globals().set("wyv", wyv)?;
    Ok(())
}
