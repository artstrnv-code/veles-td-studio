use pvz2_engine::{GameCommand, scripting::LuaRuntime};

#[test]
fn lua_produces_typed_commands() {
    let runtime = LuaRuntime::new().unwrap();
    runtime
        .run("engine.set_damage(7, 41); engine.deal_damage(8, 13)")
        .unwrap();
    let commands = runtime.take_commands().unwrap();
    assert_eq!(commands.len(), 2);
    assert!(matches!(commands[0], GameCommand::SetDamage { .. }));
    assert!(matches!(commands[1], GameCommand::DealDamage { .. }));
}

#[test]
fn lua_rejects_negative_damage() {
    let runtime = LuaRuntime::new().unwrap();
    assert!(runtime.run("engine.deal_damage(8, -1)").is_err());
}
