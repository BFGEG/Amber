use crate::{input::ButtonInput, scene_state::SceneKind};

/// Средства разработки принадлежат приложению и не пересоздаются при загрузке.
pub struct SceneControls {
    primary: SceneKind,
    switch: ButtonInput,
    reload: ButtonInput,
    was_focused: bool,
}

impl SceneControls {
    pub fn new(primary: SceneKind) -> Self {
        Self {
            primary: if primary == SceneKind::Physics {
                SceneKind::Physics
            } else {
                SceneKind::Course
            },
            switch: ButtonInput::default(),
            reload: ButtonInput::default(),
            was_focused: false,
        }
    }

    pub fn request(
        &mut self,
        current: SceneKind,
        focused: bool,
        switch: bool,
        reload: bool,
    ) -> Option<SceneKind> {
        let entering = !self.was_focused;
        self.was_focused = focused;
        if !focused || entering {
            self.switch.pause(switch);
            self.reload.pause(reload);
            return None;
        }
        self.switch.sample(switch);
        self.reload.sample(reload);
        let switch = self.switch.take();
        let reload = self.reload.take();
        if switch {
            Some(match current {
                SceneKind::Reflections => SceneKind::Kolvir,
                SceneKind::Kolvir => SceneKind::Tir,
                SceneKind::Tir => SceneKind::Rebma,
                SceneKind::Rebma => SceneKind::Demo,
                SceneKind::Demo => self.primary,
                SceneKind::Course | SceneKind::Physics => SceneKind::Reflections,
            })
        } else if reload {
            Some(current)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_and_reload_do_not_repeat_while_held() {
        let mut controls = SceneControls::new(SceneKind::Course);
        controls.request(SceneKind::Course, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Course, true, true, false),
            Some(SceneKind::Reflections)
        );
        assert_eq!(
            controls.request(SceneKind::Reflections, true, true, false),
            None
        );
        controls.request(SceneKind::Reflections, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Reflections, true, true, false),
            Some(SceneKind::Kolvir)
        );
        controls.request(SceneKind::Kolvir, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Kolvir, true, true, false),
            Some(SceneKind::Tir)
        );
        controls.request(SceneKind::Tir, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Tir, true, true, false),
            Some(SceneKind::Rebma)
        );
        controls.request(SceneKind::Rebma, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Rebma, true, true, false),
            Some(SceneKind::Demo)
        );
        controls.request(SceneKind::Demo, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Demo, true, true, false),
            Some(SceneKind::Course)
        );
        controls.request(SceneKind::Course, true, false, false);
        controls.request(SceneKind::Course, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Course, true, false, true),
            Some(SceneKind::Course)
        );
        assert_eq!(controls.request(SceneKind::Course, true, false, true), None);
    }

    #[test]
    fn focus_return_does_not_load_from_an_old_held_key() {
        let mut controls = SceneControls::new(SceneKind::Physics);
        controls.request(SceneKind::Physics, true, false, false);
        controls.request(SceneKind::Physics, false, true, true);
        assert_eq!(controls.request(SceneKind::Physics, true, true, true), None);
        controls.request(SceneKind::Physics, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Physics, true, true, false),
            Some(SceneKind::Reflections)
        );
        controls.request(SceneKind::Reflections, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Reflections, true, true, false),
            Some(SceneKind::Kolvir)
        );
        controls.request(SceneKind::Kolvir, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Kolvir, true, true, false),
            Some(SceneKind::Tir)
        );
        controls.request(SceneKind::Tir, true, false, false);
        assert_eq!(
            controls.request(SceneKind::Tir, true, true, false),
            Some(SceneKind::Rebma)
        );
    }
    #[test]
    fn direct_chapter_launch_keeps_the_complete_scene_cycle() {
        let cycle = [
            SceneKind::Course,
            SceneKind::Reflections,
            SceneKind::Kolvir,
            SceneKind::Tir,
            SceneKind::Rebma,
            SceneKind::Demo,
        ];
        for (start, &kind) in cycle.iter().enumerate() {
            let mut controls = SceneControls::new(kind);
            let mut current = kind;
            controls.request(current, true, false, false);
            for offset in 1..=cycle.len() {
                let next = controls
                    .request(current, true, true, false)
                    .expect("новое нажатие F5 переключает сцену");
                assert_eq!(next, cycle[(start + offset) % cycle.len()]);
                current = next;
                controls.request(current, true, false, false);
            }
        }
    }
}
