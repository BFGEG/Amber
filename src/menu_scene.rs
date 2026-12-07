use std::path::Path;

use bfge::math::{self, Quat, Vec3};
use bfge::{
    Engine, EngineApi, FrameContext, MouseButton, SceneApi, SceneError, SceneNodeId, SceneObjectId,
    Transform, WindowSize,
};

use crate::input::ButtonInput;
#[path = "menu_layout.rs"]
mod layout;
use layout::{BUTTON_BOUNDS, CARD_HEIGHT, CARD_WIDTH};

const CARD_DISTANCE: f32 = 0.25;
const CURSOR_DISTANCE: f32 = 0.24;
const ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ui");

pub const PAUSE_CARDS: [&str; 3] = ["pause-card", "pause-card-menu", "pause-card-hover"];
pub const TITLE_CARDS: [&str; 3] = ["title-card", "title-card-play", "title-card-exit"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuButton {
    Primary,
    Exit,
}

/// Карточка перед камерой. Текстуры и указатель загружаются один раз.
pub struct MenuOverlay {
    root: SceneNodeId,
    cards: [SceneObjectId; 3],
    cursor_node: SceneNodeId,
    cursor: SceneObjectId,
    input: MenuInput,
    visible_card: Option<usize>,
}

impl MenuOverlay {
    pub fn load(
        engine: &mut Engine,
        models: [&str; 3],
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let root = engine.scene().root_node();
        let card_node = engine.scene().create_node(root)?;
        let cursor_node = engine.scene().create_node(root)?;
        let [base, primary, exit] = models;
        let mut load = |name| engine.load_model(&Path::new(ASSET_DIR).join(name), card_node);
        let cards = [
            load(format!("{base}.obj"))?,
            load(format!("{primary}.obj"))?,
            load(format!("{exit}.obj"))?,
        ];
        for card in cards {
            engine.scene().set_object_visible(card, false)?;
        }
        let cursor =
            engine.load_model(&Path::new(ASSET_DIR).join("pause-cursor.obj"), cursor_node)?;
        engine.scene().set_object_visible(cursor, false)?;
        Ok(Self {
            root: card_node,
            cards,
            cursor_node,
            cursor,
            input: MenuInput::default(),
            visible_card: None,
        })
    }

    pub fn interact(
        &mut self,
        context: &mut FrameContext<'_>,
        visible: bool,
    ) -> Result<Option<MenuButton>, SceneError> {
        let active = visible && context.input().is_focused();
        let cursor = context.input().cursor_position();
        let held = context.input().is_mouse_pressed(MouseButton::Left);
        let size = context.window_size();
        let fov = context.scene().viewpoint().fov_y;
        let scale = card_scale(size, fov);
        let hovered = if active {
            hit_button(cursor, size, fov, scale)
        } else {
            None
        };
        let clicked = self.input.click(active, held, hovered);
        if visible {
            self.show(context.scene(), hovered, scale)?;
            self.update_cursor(context.scene(), active, cursor, size)?;
        } else {
            self.hide(context.scene())?;
        }
        Ok(clicked)
    }

    fn show(
        &mut self,
        scene: &mut dyn SceneApi,
        hovered: Option<MenuButton>,
        scale: f32,
    ) -> Result<(), SceneError> {
        let view = scene.viewpoint();
        let inverse_view = math::view(view.position, view.direction, view.roll).inverse();
        scene.set_node_transform(
            self.root,
            Transform {
                translation: view.position + view.direction.normalize() * CARD_DISTANCE,
                rotation: Quat::from_mat4(&inverse_view),
                scale: Vec3::splat(scale),
            },
        )?;
        let card = match hovered {
            None => 0,
            Some(MenuButton::Primary) => 1,
            Some(MenuButton::Exit) => 2,
        };
        self.set_card(scene, Some(card))
    }

    pub fn hide(&mut self, scene: &mut dyn SceneApi) -> Result<(), SceneError> {
        self.input.was_active = false;
        if self.visible_card.is_some() {
            scene.set_object_visible(self.cursor, false)?;
        }
        self.set_card(scene, None)
    }

    fn set_card(
        &mut self,
        scene: &mut dyn SceneApi,
        card: Option<usize>,
    ) -> Result<(), SceneError> {
        if self.visible_card != card {
            for (index, object) in self.cards.iter().enumerate() {
                scene.set_object_visible(*object, card == Some(index))?;
            }
            self.visible_card = card;
        }
        Ok(())
    }

    fn update_cursor(
        &self,
        scene: &mut dyn SceneApi,
        active: bool,
        (x, y): (f64, f64),
        size: WindowSize,
    ) -> Result<(), SceneError> {
        let visible = active
            && (0.0..f64::from(size.width)).contains(&x)
            && (0.0..f64::from(size.height)).contains(&y);
        if visible {
            let view = scene.viewpoint();
            let inverse_view = math::view(view.position, view.direction, view.roll).inverse();
            // Указатель ближе карточки, а его размер задан в пикселях окна.
            let units_per_pixel =
                2.0 * CURSOR_DISTANCE * (view.fov_y * 0.5).tan() / size.height as f32;
            let position = Vec3::new(
                (x as f32 - size.width as f32 * 0.5) * units_per_pixel,
                (size.height as f32 * 0.5 - y as f32) * units_per_pixel,
                -CURSOR_DISTANCE,
            );
            scene.set_node_transform(
                self.cursor_node,
                Transform {
                    translation: inverse_view.transform_point3(position),
                    rotation: Quat::from_mat4(&inverse_view),
                    scale: Vec3::splat(units_per_pixel),
                },
            )?;
        }
        scene.set_object_visible(self.cursor, visible)
    }
}

fn card_scale(size: WindowSize, fov: f32) -> f32 {
    if size.width == 0
        || size.height == 0
        || !(0.0..std::f32::consts::PI).contains(&fov)
        || fov == 0.0
    {
        return 1.0;
    }
    let viewport_height = 2.0 * (fov * 0.5).tan() * CARD_DISTANCE;
    let viewport_width = viewport_height * size.width as f32 / size.height as f32;
    1.0_f32.min(0.9 * viewport_width / CARD_WIDTH)
}

fn hit_button(
    cursor: (f64, f64),
    size: WindowSize,
    fov: f32,
    card_scale: f32,
) -> Option<MenuButton> {
    if size.width == 0
        || size.height == 0
        || !(0.0..std::f32::consts::PI).contains(&fov)
        || fov == 0.0
    {
        return None;
    }
    let scale =
        f64::from(size.height) / (2.0 * f64::from((fov * 0.5).tan() * CARD_DISTANCE * card_scale));
    let x = (cursor.0 - f64::from(size.width) * 0.5) / scale / f64::from(CARD_WIDTH) + 0.5;
    let y = 0.5 + (cursor.1 - f64::from(size.height) * 0.5) / scale / f64::from(CARD_HEIGHT);
    [MenuButton::Primary, MenuButton::Exit]
        .into_iter()
        .zip(BUTTON_BOUNDS)
        .find_map(|(button, bounds)| {
            let [left, top, right, bottom] = bounds.map(f64::from);
            (x >= left && x <= right && y >= top && y <= bottom).then_some(button)
        })
}

#[derive(Default)]
struct MenuInput {
    click: ButtonInput,
    was_active: bool,
}

impl MenuInput {
    fn click(
        &mut self,
        active: bool,
        held: bool,
        hovered: Option<MenuButton>,
    ) -> Option<MenuButton> {
        let entering = !self.was_active;
        self.was_active = active;
        if !active || entering {
            self.click.pause(held);
            return None;
        }
        self.click.sample(held);
        if self.click.take() { hovered } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor_at(x: f32, y: f32, size: WindowSize, fov: f32, shrink: f32) -> (f64, f64) {
        let scale =
            f64::from(size.height) / (2.0 * f64::from((fov * 0.5).tan() * CARD_DISTANCE * shrink));
        (
            f64::from(size.width) * 0.5 + f64::from((x - 0.5) * CARD_WIDTH) * scale,
            f64::from(size.height) * 0.5 + f64::from((y - 0.5) * CARD_HEIGHT) * scale,
        )
    }

    #[test]
    fn both_buttons_follow_drawn_card_in_resized_windows() {
        for size in [
            WindowSize::new(1280, 720),
            WindowSize::new(360, 1280),
            WindowSize::new(2560, 1440),
        ] {
            for fov in [55.0_f32.to_radians(), 90.0_f32.to_radians()] {
                let shrink = card_scale(size, fov);
                for (button, [left, top, right, bottom]) in [MenuButton::Primary, MenuButton::Exit]
                    .into_iter()
                    .zip(BUTTON_BOUNDS)
                {
                    let center = cursor_at(
                        (left + right) * 0.5,
                        (top + bottom) * 0.5,
                        size,
                        fov,
                        shrink,
                    );
                    assert!(center.0 > 0.0 && center.0 < f64::from(size.width));
                    assert_eq!(hit_button(center, size, fov, shrink), Some(button));
                    for (x, y) in [
                        (left - 0.01, top),
                        (right + 0.01, top),
                        (left, top - 0.01),
                        (left, bottom + 0.01),
                    ] {
                        assert_eq!(
                            hit_button(cursor_at(x, y, size, fov, shrink), size, fov, shrink),
                            None
                        );
                    }
                }
            }
        }
        assert_eq!(
            hit_button((0.0, 0.0), WindowSize::new(0, 0), 1.0, 1.0),
            None
        );
    }

    #[test]
    fn dragging_a_held_click_cannot_trigger_a_button() {
        let mut input = MenuInput::default();
        let exit = Some(MenuButton::Exit);
        assert_eq!(input.click(true, false, None), None);
        assert_eq!(input.click(true, true, None), None);
        assert_eq!(input.click(true, true, exit), None);
        assert_eq!(input.click(true, false, exit), None);
        assert_eq!(input.click(true, true, exit), exit);
    }

    #[test]
    fn opening_or_refocusing_menu_does_not_replay_held_click() {
        let mut input = MenuInput::default();
        let primary = Some(MenuButton::Primary);
        assert_eq!(input.click(false, true, None), None);
        assert_eq!(input.click(true, true, primary), None);
        assert_eq!(input.click(true, true, primary), None);
        assert_eq!(input.click(true, false, primary), None);
        assert_eq!(input.click(true, true, primary), primary);
        assert_eq!(input.click(true, true, primary), None);
        assert_eq!(input.click(false, true, None), None);
        assert_eq!(input.click(true, true, primary), None);
    }
}
