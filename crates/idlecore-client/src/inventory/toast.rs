use super::*;
use idlecore_core::notices as nt;

pub fn friendly_toast(line: &str) -> Option<String> {
    if !toast_worthy(line) {
        return None;
    }
    let msg = line.split_once(" FAILED: ").map(|(_, m)| m).unwrap_or(line).trim();
    if msg.ends_with("cooldown") || [nt::ATTACK_WAIT.text, nt::DODGE_WAIT.text].contains(&msg) {
        return None;
    }
    let pt = match msg {
        "Not logged in — connect first" => "Você não está conectado",
        "Out of range (1 hex)" | "Hex is out of interaction range (1 hex)" => "Longe demais",
        "Dead — respawn timer is still running" => "Você está caído, aguarde",
        "Hex is full" => "Este lugar está cheio",
        "That spot is already taken" => "Este espaço já está ocupado",
        "Not your item" => "Esse item não é seu",
        "Not enough items in your inventory" | "Not enough materials" => "Materiais insuficientes",
        "Slot is outside the selected hex" => "Fora da área selecionada",
        "The chest does not hold that item" => "O baú não tem esse item",
        "Only the owner withdraws from a chest" | "Only the owner stores items here" => "Só o dono pode usar este baú",
        "Not your cosmetic" | "Cosmetic not found" | "Unknown cosmetic" | "No such item" => "Esse item não existe mais",
        "Cosmetic already owned" => "Você já tem isso",
        "Chest not found" | "That structure is not a chest" => "Esse baú não existe mais",
        "Object not found" => "Isso já foi levado",
        "Hex not found" | "Destination hex does not exist" => "Esse lugar não existe",
        "No pending idle gains" => "Nada para receber agora",
        "No seeds — destroy tall grass first" => "Sem sementes: corte capim alto para achar",
        "Player not found" => "Jogador não encontrado",
        other => return Some(loose(other)),
    };
    Some(pt.to_string())
}

fn between<'a>(text: &'a str, from: &str, to: &str) -> Option<&'a str> {
    text.strip_prefix(from)?.split(to).next()
}

fn loose(msg: &str) -> String {
    if msg.starts_with("Action cooldown") {
        return "Espere um instante".to_string();
    }
    if msg.starts_with("Chest is full") {
        return "O baú está cheio".to_string();
    }
    if let Some((kind, rest)) = msg.split_once(" still growing (") {
        return format!("{} ainda está crescendo: faltam {}", crate::net::forge::item_label(kind), rest.split(" left").next().unwrap_or_default());
    }
    if msg.starts_with("Cannot grow ") {
        return "Isso não cresce neste tipo de terreno".to_string();
    }
    if let Some(need) = between(msg, "Insufficient gold (need ", ",") {
        return format!("Ouro insuficiente: precisa de {need}");
    }
    if let Some(item) = between(msg, "No ", " — craft more in the forge") {
        return format!("Sem {}: crie mais na bancada", crate::net::forge::item_label(item).to_lowercase());
    }
    if msg.ends_with("cannot be gathered") {
        return "Isso não pode ser coletado".to_string();
    }
    msg.to_string()
}

pub fn toast_worthy(line: &str) -> bool {
    if line.contains("FAILED") || line.starts_with("Error") || line.starts_with("Disconnected") {
        return true;
    }
    !(line.contains(" ok") || line.starts_with("login:") || line.starts_with("Connected") || line.starts_with("session restored"))
}

pub(super) const ERROR_TOAST_SECS: f32 = 3.5;

pub(super) fn update_toast(
    net: Res<crate::net::plugin::Net>,
    time: Res<Time>,
    mut toast: Query<(&mut Text, &mut TextColor), With<ToastText>>,
    mut card: Query<(&mut Visibility, &mut UiTransform, &mut BackgroundGradient, &mut BorderColor), With<ToastCard>>,
    mut shown: Local<(String, f64)>,
) {
    let (Ok((mut text, mut color)), Ok((mut vis, mut xf, mut grad, mut border))) = (toast.single_mut(), card.single_mut()) else { return };
    if let Some(latest) = net.log.back().and_then(|l| friendly_toast(l)).map(|l| crate::settings::hint(&l)) {
        if latest != shown.0 {
            shown.0 = latest;
            shown.1 = time.elapsed_secs_f64();
        }
    }
    let age = (time.elapsed_secs_f64() - shown.1) as f32;
    if shown.0.is_empty() || age >= ERROR_TOAST_SECS {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    if text.0 != shown.0 {
        text.0 = shown.0.clone();
    }
    let (alpha, dy) = theme::toast_motion(age, ERROR_TOAST_SECS);
    color.set_if_neq(TextColor(Color::srgb(1.0, 0.86, 0.66).with_alpha(alpha)));
    let want_grad = theme::vgrad(Color::srgba(0.16, 0.10, 0.07, 0.94 * alpha), Color::srgba(0.08, 0.05, 0.04, 0.94 * alpha));
    if *grad != want_grad {
        *grad = want_grad;
    }
    let edge = Color::srgba(1.0, 0.6, 0.4, 0.3 * alpha);
    let want_border = BorderColor { left: Color::srgb(1.0, 0.55, 0.35).with_alpha(alpha), top: edge, right: edge, bottom: edge };
    if *border != want_border {
        *border = want_border;
    }
    let want_xf = UiTransform { translation: Val2::px(0.0, dy), ..default() };
    if *xf != want_xf {
        *xf = want_xf;
    }
    vis.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod loose_tests {
    use super::*;

    #[test]
    fn refusals_with_numbers_are_told_in_portuguese() {
        let say = |m: &str| friendly_toast(&format!("x FAILED: {m}")).unwrap();
        assert_eq!(say("Insufficient gold (need 50, have 3)"), "Ouro insuficiente: precisa de 50");
        assert_eq!(say("Chest is full (20 stacks)"), "O baú está cheio");
        assert_eq!(say("Action cooldown (2s)"), "Espere um instante");
        assert_eq!(say("Cannot grow trees on Desert here"), "Isso não cresce neste tipo de terreno");
        assert!(say("Grass still growing (4s left)").ends_with("faltam 4s"));
        assert_eq!(say("No seeds — destroy tall grass first"), "Sem sementes: corte capim alto para achar");
        assert_eq!(say("Baú trancado"), "Baú trancado");
        assert_eq!(friendly_toast(&format!("x FAILED: {}", nt::text(&nt::DODGE_WAIT.wire()))), None);
    }
}
