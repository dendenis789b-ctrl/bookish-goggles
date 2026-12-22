use horizon_mod_api::prelude::*;

const KEYCAPS: &[(&str, &str)] = &[
    ("ALT+F4", "УДАЛЕНИЕ МОБА ИЗ ПАМЯТИ"),
    ("CTRL+Z", "ОТКАТ В ПРОШЛУЮ ТОЧКУ"),
    ("SHIFT+A", "СПАВН ЛИШНЕГО КУБА"),
    ("R", "БЕСКОНЕЧНОЕ ВРАЩЕНИЕ ПО ОСИ Z"),
    ("S", "СПЛЮЩИВАНИЕ В БЛИН"),
    ("G", "ТЕЛЕПОРТ В СЛУЧАЙНЫЙ ВЕКТОР"),
    ("TAB", "РЕЖИМ СЕТКИ (WIREFRAME)"),
    ("ESC", "ОТМЕНА ГРАВИТАЦИИ"),
    ("DEL", "КРИТИЧЕСКИЙ УРОН ПО МЕШУ"),
    ("F12", "ОСЛЕПЛЕНИЕ РЕНДЕРОМ CYCLES"),
];

#[derive(Default)]
pub struct OpenSourceChaosMod {
    boss_spawned: bool,
    bodycam_active: bool,
    shot_idx: usize,
    tick_counter: u64,
}

#[mod_api::horizon_mod]
impl Hooks for OpenSourceChaosMod {
    fn on_init(&mut self, host: &mut Host) {
        // === 1. БЛОКИ ===
        // Сломанная реалистичная трава (крафт: 1 земля + 1 камень)
        host.register_block(BlockSpec {
            id: "opensource_chaos:broken_realistic_grass".into(),
            hardness: 1.5,
            texture_top: "opensource_chaos:textures/block/broken_realistic_grass.png".into(),
            texture_side: "opensource_chaos:textures/block/broken_realistic_grass.png".into(),
            texture_bottom: "opensource_chaos:textures/block/broken_realistic_grass.png".into(),
            glitched_normals: true,
        });

        // Сетка портала с системными ошибками
        host.register_block(BlockSpec {
            id: "opensource_chaos:error_portal_grid".into(),
            hardness: -1.0,
            no_collision: true,
            luminance: 14,
            texture_all: "opensource_chaos:textures/block/error_portal_grid.png".into(),
        });

        // Турникет КПП (пропускает только с бумажным пропуском или взрывается)
        host.register_block(BlockSpec {
            id: "opensource_chaos:kpp_turnstile".into(),
            hardness: 50.0,
            texture_all: "opensource_chaos:textures/block/kpp_turnstile.png".into(),
        });

        // Блок компилятора GCC (заменяет печку, спамит ошибки)
        host.register_block(BlockSpec {
            id: "opensource_chaos:gcc_compiler_block".into(),
            hardness: 3.0,
            texture_all: "opensource_chaos:textures/block/gcc_compiler.png".into(),
        });

        // === 2. КРАФТЫ ===
        // 1 земля + 1 камень = 1 сломанная реалистичная трава
        host.register_shapeless_recipe(ShapelessRecipeSpec {
            id: "opensource_chaos:broken_grass_craft".into(),
            ingredients: vec!["minecraft:dirt".into(), "minecraft:stone".into()],
            result: "opensource_chaos:broken_realistic_grass".into(),
            count: 1,
        });

        // 1 редстоун + 1 кнопка = Клавиша F12
        host.register_shapeless_recipe(ShapelessRecipeSpec {
            id: "opensource_chaos:f12_key_craft".into(),
            ingredients: vec!["minecraft:redstone".into(), "minecraft:stone_button".into()],
            result: "opensource_chaos:f12_render_key".into(),
            count: 1,
        });

        // 1 бумага + 1 чернильный мешок = Пропуск на КПП
        host.register_shapeless_recipe(ShapelessRecipeSpec {
            id: "opensource_chaos:kpp_pass_craft".into(),
            ingredients: vec!["minecraft:paper".into(), "minecraft:ink_sac".into()],
            result: "opensource_chaos:kpp_pass".into(),
            count: 1,
        });

        // === 3. ПРЕДМЕТЫ ===
        // Клавиша F12 (активатор портала)
        host.register_item(ItemSpec {
            id: "opensource_chaos:f12_render_key".into(),
            max_stack: 1,
            texture: "opensource_chaos:textures/item/f12_render_key.png".into(),
        });

        // Нагрудная камера Bodycam (переключает вид Fisheye + REC + инерцию)
        host.register_item(ItemSpec {
            id: "opensource_chaos:bodycam_unit".into(),
            max_stack: 1,
            texture: "opensource_chaos:textures/item/bodycam_unit.png".into(),
        });

        // Меч компилятора rustc (единственное оружие ближнего боя, пробивающее Delete Cube)
        host.register_item(ItemSpec {
            id: "opensource_chaos:rustc_sword".into(),
            max_stack: 1,
            melee_damage: 85.0,
            texture: "opensource_chaos:textures/item/rustc_sword.png".into(),
        });

        // Зелье перегруза Audacity (+500 дБ ко всем звукам)
        host.register_item(ItemSpec {
            id: "opensource_chaos:audacity_earrape_potion".into(),
            max_stack: 16,
            consumable: true,
            texture: "opensource_chaos:textures/item/audacity_potion.png".into(),
        });

        // Бумажный пропуск с печатью для КПП
        host.register_item(ItemSpec {
            id: "opensource_chaos:kpp_pass".into(),
            max_stack: 1,
            texture: "opensource_chaos:textures/item/kpp_pass.png".into(),
        });

        // Лут с босса: Хоткей-Пушка Blender (стреляет клавишами со спецэффектами)
        host.register_item(ItemSpec {
            id: "opensource_chaos:blender_hotkey_cannon".into(),
            max_stack: 1,
            texture: "opensource_chaos:textures/item/blender_hotkey_cannon.png".into(),
        });

        // === 4. СУЩНОСТИ И БОСС ===
        // Снаряд-клавиша
        host.register_entity(EntitySpec {
            id: "opensource_chaos:flying_keycap".into(),
            max_health: 1.0,
            hitbox: [0.6, 0.6, 0.6],
            render_style: RenderStyle::BillboardSprite {
                texture: "opensource_chaos:textures/entity/flying_keycap.png".into(),
                scale: 1.15,
            },
            boss_bar: None,
        });

        // Миньон: Обезьяна Сюзанна из Blender
        host.register_entity(EntitySpec {
            id: "opensource_chaos:suzanne_minion".into(),
            max_health: 60.0,
            hitbox: [1.2, 1.2, 1.2],
            render_style: RenderStyle::BillboardSprite {
                texture: "opensource_chaos:textures/entity/suzanne_mesh.png".into(),
                scale: 1.4,
            },
            boss_bar: None,
        });

        // Главный босс: Прозрачный Delete Cube с оранжевыми гранями и заглушкой
        host.register_entity(EntitySpec {
            id: "opensource_chaos:delete_cube_boss".into(),
            max_health: 3000.0,
            hitbox: [4.5, 4.5, 4.5],
            render_style: RenderStyle::TranslucentWireframeCube {
                alpha: 0.45,
                edge_color: 0xFF9900,
                edge_thickness: 3.5,
                texture: "opensource_chaos:textures/entity/delete_cube_placeholder.png".into(),
            },
            boss_bar: Some(BossBarSpec {
                title_key: "boss.opensource_chaos.delete_cube.name".into(),
                color: BossBarColor::Orange,
            }),
        });

        // === 5. ИЗМЕРЕНИЕ МИР РЕНДЕРА ===
        host.register_dimension(DimensionSpec {
            id: "opensource_chaos:viewport_gray".into(),
            sky_color: 0x3A3A3A,
            fog_color: 0x555555,
            ambient_light: 1.0,
            force_monochrome_gray: true,
        });
    }

    fn on_tick(&mut self, host: &mut Host) {
        self.tick_counter += 1;

        // Каждые 30 секунд (600 тиков) босс Delete Cube применяет Alt+G (Reset Transform)
        if self.boss_spawned && self.tick_counter % 600 == 0 {
            if let Some(boss) = host.find_first_entity("opensource_chaos:delete_cube_boss") {
                let bpos = host.get_entity_pos(boss).unwrap_or([0.0, 80.0, 0.0]);
                // Спавним пару миньонов Сюзанн и сбрасываем позиции игроков ближе к центру сцены
                host.spawn_entity("opensource_chaos:suzanne_minion", [bpos[0] + 4.0, bpos[1], bpos[2]]);
                host.spawn_entity("opensource_chaos:suzanne_minion", [bpos[0] - 4.0, bpos[1], bpos[2]]);
                host.broadcast_actionbar("§6[Delete Cube] §fПрименил §eAlt+G (Reset Location)§f и призвал Сюзанн!");
            }
        }
    }

    fn on_item_use(&mut self, host: &mut Host, player: EntityId, item: &str) {
        match item {
            // Переключение режима реалистичной нагрудной камеры BODYCAM
            "opensource_chaos:bodycam_unit" => {
                self.bodycam_active = !self.bodycam_active;
                if self.bodycam_active {
                    host.set_camera_profile(player, CameraProfile::Bodycam {
                        fov_fisheye: 112.0,
                        chest_offset: [0.12, -0.28, 0.18],
                        sway_intensity: 1.85,
                        film_grain: 0.35,
                        chromatic_aberration: 0.4,
                    });
                    host.set_hud_overlay(player, Some("opensource_chaos:textures/overlay/bodycam_rec_hud.png"));
                    host.send_actionbar(player, "§c[REC ●] §fНагрудная камера AXON-BODY включена");
                } else {
                    host.reset_camera_profile(player);
                    host.set_hud_overlay(player, None);
                    host.send_actionbar(player, "§7[OFF] §fНагрудная камера выключена");
                }
            }

            // Выстрел из Блендер-пушки с уникальным эффектом каждой клавиши
            "opensource_chaos:blender_hotkey_cannon" => {
                let (key, effect_desc) = KEYCAPS[self.shot_idx % KEYCAPS.len()];
                self.shot_idx = self.shot_idx.wrapping_add(3);

                let pos = host.get_entity_pos(player).unwrap_or([0.0, 80.0, 0.0]);
                let look = host.get_entity_look_dir(player).unwrap_or([0.0, 0.0, 1.0]);

                let proj = host.spawn_projectile(
                    "opensource_chaos:flying_keycap",
                    [pos[0] + look[0], pos[1] + 1.3 + look[1], pos[2] + look[2]],
                    [look[0] * 2.6, look[1] * 2.6, look[2] * 2.6],
                    90.0,
                );
                host.set_entity_custom_name(proj, &format!("[{}]", key));
                host.set_entity_tag(proj, &format!("key:{}", key));
                host.send_actionbar(player, &format!("§6[Blender Gun] §e[{}] §f-> {}", key, effect_desc));
            }

            // Зелье Audacity: дикий перегруз звука на 15 секунд
            "opensource_chaos:audacity_earrape_potion" => {
                host.set_audio_gain_boost(player, 24.0, 300); // +24 дБ клиппинг на 300 тиков
                host.send_actionbar(player, "§4[AUDACITY +500dB] §fУровень громкости превысил порог боли!");
            }
            _ => {}
        }
    }

    // Обработка попаданий клавиш из Блендер-пушки
    fn on_projectile_hit_entity(
        &mut self,
        host: &mut Host,
        projectile: EntityId,
        target: EntityId,
    ) {
        if host.get_entity_type(projectile).as_deref() == Some("opensource_chaos:flying_keycap") {
            let tag = host.get_entity_tag(projectile).unwrap_or_default();
            let tpos = host.get_entity_pos(target).unwrap_or([0.0, 80.0, 0.0]);
            let is_boss = host.get_entity_type(target).as_deref() == Some("opensource_chaos:delete_cube_boss");

            match tag.as_str() {
                "key:ALT+F4" if !is_boss => {
                    host.despawn_entity(target);
                }
                "key:SHIFT+A" => {
                    host.set_block([tpos[0] as i32, (tpos[1] + 3.0) as i32, tpos[2] as i32], "opensource_chaos:broken_realistic_grass");
                }
                "key:R" => {
                    host.add_entity_velocity(target, [0.0, 1.4, 0.0]);
                    host.spin_entity(target, 720.0);
                }
                "key:G" => {
                    host.set_entity_pos(target, [tpos[0] + 6.0, tpos[1] + 4.0, tpos[2] - 6.0]);
                }
                _ => {}
            }
        }
    }

    fn on_item_use_on_block(
        &mut self,
        host: &mut Host,
        player: EntityId,
        item: &str,
        pos: [i32; 3],
    ) {
        let block = host.get_block_id(pos);
        // Активация портала из сломанной травы клавишей F12
        if item == "opensource_chaos:f12_render_key"
            && block.as_deref() == Some("opensource_chaos:broken_realistic_grass")
        {
            for dy in 1..=3 {
                for dx in 0..=1 {
                    let target = [pos[0] + dx, pos[1] + dy, pos[2]];
                    if host.is_air(target) {
                        host.set_block(target, "opensource_chaos:error_portal_grid");
                    }
                }
            }
            host.send_actionbar(player, "§c[F12] Render Viewport... Портал ошибок открыт!");
        }

        // Предъявление пропуска на турникете КПП
        if item == "opensource_chaos:kpp_pass"
            && block.as_deref() == Some("opensource_chaos:kpp_turnstile")
        {
            host.set_block(pos, "minecraft:air");
            host.send_actionbar(player, "§a[КПП] §fПропуск действителен. Проходите, гражданин.");
        }
    }

    fn on_entity_collide_block(
        &mut self,
        host: &mut Host,
        entity: EntityId,
        block: &str,
        pos: [i32; 3],
    ) {
        if block == "opensource_chaos:error_portal_grid" {
            host.teleport_dimension(entity, "opensource_chaos:viewport_gray", [0.0, 80.0, 0.0]);
        } else if block == "opensource_chaos:kpp_turnstile" {
            host.send_actionbar(entity, "§c[КПП] СТОЙ! Предъявите бумажный пропуск!");
            host.knockback_entity(entity, [0.0, 0.5, -1.2]);
        } else if block == "opensource_chaos:gcc_compiler_block" {
            host.send_actionbar(entity, "§eerror: segmentation fault (core dumped)");
            let _ = pos;
        }
    }

    fn on_dimension_change(&mut self, host: &mut Host, player: EntityId, dim: &str) {
        if dim == "opensource_chaos:viewport_gray" && !self.boss_spawned {
            let pos = host.get_entity_pos(player).unwrap_or([0.0, 80.0, 0.0]);
            host.spawn_entity(
                "opensource_chaos:delete_cube_boss",
                [pos[0], pos[1] + 6.0, pos[2] + 16.0],
            );
            host.broadcast_translatable("boss.opensource_chaos.delete_cube.lore");
            self.boss_spawned = true;
        }
    }

    fn on_entity_damage(&mut self, host: &mut Host, target: EntityId, amount: f32) -> f32 {
        if host.get_entity_type(target).as_deref() == Some("opensource_chaos:delete_cube_boss") {
            if amount < 50.0 {
                host.send_actionbar_all("§6[Delete Cube] §fОбычный урон заблокирован! Нужен меч §erustc§f или §eХоткей-Пушка§f.");
                return amount * 0.05;
            }
        }
        amount
    }

    fn on_entity_death(&mut self, host: &mut Host, entity: EntityId) {
        if host.get_entity_type(entity).as_deref() == Some("opensource_chaos:delete_cube_boss") {
            let pos = host.get_entity_pos(entity).unwrap_or([0.0, 80.0, 0.0]);
            host.spawn_item_drop(pos, "opensource_chaos:blender_hotkey_cannon", 1);
            host.spawn_item_drop(pos, "opensource_chaos:bodycam_unit", 1);
            host.broadcast_translatable("boss.opensource_chaos.delete_cube.drop_msg");
        }
    }
}
