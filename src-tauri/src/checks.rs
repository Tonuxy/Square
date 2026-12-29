use super::*;

#[test]
fn discovery_preserves_history() {
    let mut l = Library::default();
    let mut i = Item::game("Old name", "Steam", "550", "550");
    i.product = "550".into();
    i.favorite = true;
    i.last = 42;
    i.groups.push("test".into());
    let id = i.id.clone();
    l.items.push(i.clone());
    games::merge(&mut l, games::Scan::default());
    assert!(!l.items[0].installed);
    assert_eq!(l.items[0].id, id);
    i.name = "New metadata".into();
    games::merge(
        &mut l,
        games::Scan {
            items: vec![i],
            ..Default::default()
        },
    );
    assert_eq!(l.items.len(), 1);
    let item = &l.items[0];
    assert!(item.installed && item.favorite);
    assert_eq!(item.name, "Old name");
    assert_eq!(item.last, 42);
    assert_eq!(item.groups, ["test"]);
}

#[test]
fn pins_and_manual_games_survive_reopening() -> Result<()> {
    let path = std::env::temp_dir().join(format!("square-{}.db", uuid()));
    let work = std::env::current_dir()?;
    let file = work.join("Cargo.toml");
    let source = std::fs::read(&file)?;
    {
        let st = State(
            Mutex::new(Vault::open(rusqlite::Connection::open(&path)?)?),
            0,
        );
        add(&st, vec![work, file.clone()], "file", "")?;
        let exe = std::env::current_exe()?;
        let lib = add(&st, vec![exe.clone()], "game", "")?;
        assert!(add(&st, vec![exe], "game", "").is_err());
        assert_eq!(lib.items.len(), 3);
        assert!(lib.items[0].favorite && lib.items[1].favorite);
        assert!(lib.items[2].product.is_empty() && lib.items[2].key.is_empty());
    }
    let data = std::fs::read(&path)?;
    assert!(!data.windows(10).any(|p| p == b"Cargo.toml"));
    {
        let v = Vault::open(rusqlite::Connection::open(&path)?)?;
        assert_eq!(v.library.items[1].name, "Cargo.toml");
        assert_eq!(v.library.items[2].kind, "Game");
    }
    assert_eq!(std::fs::read(file)?, source);
    std::fs::remove_file(path)?;
    Ok(())
}
