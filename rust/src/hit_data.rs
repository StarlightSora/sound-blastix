use godot::prelude::*;

use crate::file_io::GdChartNote;

#[derive(Debug, Clone, Default, Var, Export, GodotConvert)]
#[godot(via = u32)]
pub enum NoteInteractedFlag {
    #[default]
    /// The note did not show up.
    /// Should be treated as a hard miss for scoring.
    NotEncountered,
    /// The note showed up, but was never interacted with.
    /// Should be treated as a hard miss for scoring.
    Skipped,
    /// The note was interacted with.
    /// Judgement depends on `was_hit_offset_ms`.
    Interacted,
}

#[derive(Debug, Clone, Default, Var, Export, GodotConvert)]
#[godot(via = u32)]
pub enum HeldStartedFlag {
    #[default]
    NotStarted,
    Started,
    Finished,
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct NoteHitData {
    base: Base<Resource>,
    #[export]
    note_data: Option<Gd<GdChartNote>>,
    #[export]
    /// The offset of when the note was hit relative to when it was supposed to be hit.
    /// Positive values mean the note was hit later than it should have been.
    /// Negative values mean the note was hit earlier than it should have been.
    ///
    /// Note that slide notes (ll, lr) cannot be hit early.
    ///
    /// This value is irrelevant if `interacted_as` != Interacted.
    was_hit_offset_ms: f64,
    #[export]
    /// The offset of when the note was let go relative to when it was supposed to be let go.
    ///
    /// Positive values mean the note was hit later than it should have been.
    /// Negative values mean the note was hit earlier than it should have been.
    ///
    /// This value is irrelevant if `note_data.hol`d <= 0.0.
    was_let_go_offset_ms: f64,
    #[export]
    /// If the hold note wasn't ever held, started to be held, or held and let go.
    ///
    /// This value is irrelevant if `note_data.hold` <= 0.0.
    held_started: HeldStartedFlag,
    #[export]
    /// How the note was handled.
    interacted_as: NoteInteractedFlag,
}

#[godot_api]
impl NoteHitData {
    #[func]
    pub fn blank_from_note(note_data: Gd<GdChartNote>) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            note_data: Some(note_data),
            was_hit_offset_ms: 0.0,
            was_let_go_offset_ms: 0.0,
            held_started: HeldStartedFlag::NotStarted,
            interacted_as: NoteInteractedFlag::NotEncountered,
        })
    }
}
