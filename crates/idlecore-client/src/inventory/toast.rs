use super::*;

pub fn friendly_toast(line: &str) -> Option<String> {
    if !toast_worthy(line) {
        return None;
    }
    let msg = line.split_once(" FAILED: ").map(|(_, m)| m).unwrap_or(line).trim();
    if msg.ends_with("cooldown") {
        return None;
    }
    let pt = match msg {
        "Not logged in — connect first" => "Você não está conectado",
        "Out of range (1 hex)" | "Hex is out of interaction range (1 hex)" => "Longe demais",
        "Dead — respawn timer is still running" => "Você está caído, aguarde",
        "Hex is full" | "Hex full (max 8 players)" => "Este lugar está cheio",
        "That spot is already taken" => "Este espaço já está ocupado",
        "Not your item" => "Esse item não é seu",
        "Not enough items in your inventory" | "Not enough materials" => "Materiais insuficientes",
        "Slot is outside the selected hex" => "Fora da área selecionada",
        "You can only remove your own structures" => "Você só pode remover suas construções",
        "You already have a capital" => "Você já tem uma capital",
        "Place your capital first" => "Coloque sua capital primeiro",
        "Structure is already max level" => "Construção já está no nível máximo",
        "The chest does not hold that item" => "O baú não tem esse item",
        "Only the owner withdraws from a chest" | "Only the owner stores items here" => "Só o dono pode usar este baú",
        "Hex busy — another player is acting on it" => "Outro jogador está usando isto",
        "Hex occupied — closer player wins" => "Outro jogador chegou antes",
        other => other,
    };
    Some(pt.to_string())
}

pub fn toast_worthy(line: &str) -> bool {
    if line.contains("FAILED") || line.starts_with("Error") || line.starts_with("Disconnected") {
        return true;
    }
    !(line.contains(" ok") || line.starts_with("login:") || line.starts_with("Connected"))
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
    if let Some(latest) = net.log.back().and_then(|l| friendly_toast(l)) {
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
