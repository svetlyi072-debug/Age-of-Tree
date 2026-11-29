//! Музыка: трек по кругу с плавным нарастанием. В главном меню — своя тема, в матче — спокойная
//! тема фракции игрока, а пока идёт бой — боевая тема фракции (плавный переход туда и обратно).
//! Играет, только если в «Настройках» включена «Музыка»; при снимках экрана для проверок
//! (`AOT_SCREENSHOT`) молчит.

use godot::classes::{AudioStream, AudioStreamMp3, AudioStreamOggVorbis, AudioStreamPlayer, Node};
use godot::prelude::*;

use crate::profile::Faction;

const DIR: &str = "res://assets/audio/music";

/// Тема главного меню.
pub fn menu_track() -> String {
    format!("{DIR}/Horns_of_the_Unbroken.mp3")
}

/// Спокойная тема фракции для матча.
pub fn faction_track(f: Faction) -> String {
    if let Some(t) = f.info().music_calm {
        return t;
    }
    let name = match f.base() {
        Faction::Scandinavians => "Under_a_Pale_Winter_Sun",
        Faction::Aztecs => "Floating_Gardens_at_Dawn",
        Faction::Chinese => "Pavilion_in_the_Rain",
        _ => "Under_a_Pale_Winter_Sun",
    };
    format!("{DIR}/{name}.mp3")
}

/// Боевая тема фракции: играет, пока игрок дерётся.
pub fn battle_track(f: Faction) -> String {
    if let Some(t) = f.info().music_battle {
        return t;
    }
    let name = match f.base() {
        Faction::Scandinavians => "Fjord_Under_Siege",
        Faction::Aztecs => "BATTLE_THEME_—_AZTEC_Postclas",
        Faction::Chinese => "The_General_s_Order",
        _ => "Fjord_Under_Siege",
    };
    format!("{DIR}/{name}.mp3")
}

/// Снимок экрана для проверки — без звука (иначе окно теста заиграет у пользователя).
pub fn muted_for_tests() -> bool {
    std::env::var("AOT_SCREENSHOT").is_ok_and(|v| !v.is_empty())
}

/// Проигрыватель с треком по кругу, ещё не запущенный (ребёнок `owner`). `None` — трека нет.
pub fn looping_player(owner: &mut Gd<Node>, path: &str, name: &str) -> Option<Gd<AudioStreamPlayer>> {
    let stream = match crate::assets::audio(path) {
        Some(s) => s,
        None => {
            godot_warn!("музыка не найдена: {path}");
            return None;
        }
    };
    if let Ok(mut mp3) = stream.clone().try_cast::<AudioStreamMp3>() {
        mp3.set_loop(true);
    } else if let Ok(mut ogg) = stream.clone().try_cast::<AudioStreamOggVorbis>() {
        ogg.set_loop(true);
    }
    godot_print!("музыка: {path}, {:.0} с, по кругу", stream.get_length());
    let mut player = AudioStreamPlayer::new_alloc();
    player.set_name(name);
    player.set_stream(&stream);
    owner.add_child(&player);
    Some(player)
}

/// Включить (с нарастанием до `volume_db` за `fade` секунд) или выключить.
pub fn set_playing(owner: &mut Gd<Node>, player: &mut Gd<AudioStreamPlayer>, on: bool, volume_db: f32, fade: f64) {
    if on && !player.is_playing() {
        player.set_volume_db(-30.0);
        player.play();
        if let Some(mut tw) = owner.create_tween() {
            tw.tween_property(&*player, "volume_db", &volume_db.to_variant(), fade);
        }
    } else if !on && player.is_playing() {
        player.stop();
    }
}

/// Громкость в матче (дБ): спокойная — фоном под звуки игры, боевая — чуть громче.
const CALM_DB: f32 = -12.0;
const BATTLE_DB: f32 = -9.0;
/// Бой начался — переход за 2 с; бой кончился (12 с без ударов, но не раньше чем через 20 с
/// после начала) — обратно за 4 с.
const TO_BATTLE_S: f32 = 2.0;
const TO_CALM_S: f32 = 4.0;
const CALM_AFTER: f32 = 12.0;
const MIN_BATTLE: f32 = 20.0;

/// Музыка матча: спокойная тема фракции и боевая, с плавным переходом между ними.
pub struct MatchMusic {
    calm: Option<Gd<AudioStreamPlayer>>,
    battle: Option<Gd<AudioStreamPlayer>>,
    /// Звук включён (галочка «Музыка» и не проверка).
    audible: bool,
    /// 0 — спокойная, 1 — боевая.
    mix: f32,
    /// Нарастание в начале матча (0..1).
    fade_in: f32,
    fighting: bool,
    since: f32,
}

fn db(base: f32, amp: f32) -> f32 {
    base + 20.0 * amp.max(0.001).log10()
}

impl MatchMusic {
    pub fn new(owner: &mut Gd<Node>, f: Faction, audible: bool) -> Self {
        let calm = looping_player(owner, &faction_track(f), "CalmMusic");
        let battle = looping_player(owner, &battle_track(f), "BattleMusic");
        Self { calm, battle, audible, mix: 0.0, fade_in: 0.0, fighting: false, since: 0.0 }
    }

    /// `now` и `last_combat` — время мира (последний удар игрока или по игроку), `dt` — реальное время кадра.
    pub fn update(&mut self, now: f32, last_combat: f32, dt: f32) {
        // бой: удар в последнюю секунду; конец боя — тишина CALM_AFTER секунд, но не раньше MIN_BATTLE
        if !self.fighting && now - last_combat < 1.0 {
            self.fighting = true;
            self.since = now;
            godot_print!("музыка: бой (t={now:.0})");
        } else if self.fighting && now - last_combat > CALM_AFTER && now - self.since > MIN_BATTLE {
            self.fighting = false;
            godot_print!("музыка: спокойно (t={now:.0})");
        }
        if !self.audible {
            return;
        }
        let target = if self.fighting { 1.0 } else { 0.0 };
        let rate = if target > self.mix { 1.0 / TO_BATTLE_S } else { 1.0 / TO_CALM_S };
        self.mix = if target > self.mix { (self.mix + rate * dt).min(target) } else { (self.mix - rate * dt).max(target) };
        self.fade_in = (self.fade_in + dt / 4.0).min(1.0);
        // равная мощность при переходе: косинус и синус
        let a = self.mix * std::f32::consts::FRAC_PI_2;
        let (calm_amp, battle_amp) = (a.cos() * self.fade_in, a.sin());
        if let Some(p) = self.calm.as_mut() {
            if calm_amp < 0.005 {
                if p.is_playing() && !p.get_stream_paused() {
                    p.set_stream_paused(true); // спокойная ждёт на паузе и потом продолжит с того же места
                }
            } else {
                if p.get_stream_paused() {
                    p.set_stream_paused(false);
                }
                if !p.is_playing() {
                    p.play();
                }
                p.set_volume_db(db(CALM_DB, calm_amp));
            }
        }
        if let Some(p) = self.battle.as_mut() {
            if battle_amp < 0.005 {
                if p.is_playing() {
                    p.stop();
                }
            } else {
                if !p.is_playing() {
                    p.play(); // боевая — каждый раз с начала (со вступления)
                }
                p.set_volume_db(db(BATTLE_DB, battle_amp));
            }
        }
    }
}