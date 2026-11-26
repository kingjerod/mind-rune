//! Everything the window knows, as plain data: no UI code and no adapter code.

mod app;
mod attach;
mod backend;
mod changes;
mod conversation;
mod git;
mod groups;
mod saved;
mod session;
mod sessions;
pub mod theme;
mod tiles;
mod tools;
mod usage;

pub use app::{
    App, Busy, DEFAULT_WIDTH, DELETED_SECONDS, Deleting, ELSEWHERE_SECONDS, Effect, HISTORY_ITEMS,
    IDLE_SECONDS, LET_GO_SECONDS, Launch, Leaving, Listing, MIN_WIDTH, OWN_EXIT_SLACK_SECONDS,
    PromptChoice, RECENT_DAYS, RELIST_SECONDS, Screen, Standing, USAGE_RETRY_SECONDS, Width,
};
pub use attach::{
    Chip, ChipState, Kind as AttachKind, MAX_BYTES, MAX_PIXELS, MAX_SIDE, Prepared, Problem,
    READ_LIMIT, Source, THUMB_SIDE, Thumb, name_of, picture_of, prepare,
};
pub use backend::{Backend, FromBackend, ToBackend, Wake};
pub use changes::{Changes, FileChange};
pub use conversation::{
    Conversation, DID_NOT_FINISH, Item, ItemBody, ItemId, NoticeKind, RequestState, ThinkingTime,
    thinking_label,
};
pub use git::{Branch, branch};
pub use groups::{
    Group, GroupId, Groups, Line, Row, Section, SidebarModel, SidebarView, sidebar_model,
};
pub use saved::{RECENT_FOLDERS, SAVED_VERSION, Saved, SavedBelow, SavedDeleted, SavedTile};
pub use session::{
    FullImage, HistoryState, Outgoing, Phase, Remote, Session, Undelivered, answer_words,
    mode_label, model_option_label,
};
pub use sessions::{Alert, Deleted, Entry, EntryMut, Mark, Prompt, SessionKey, Sessions};
pub use tiles::{
    Column, Laid, Level as TileLevel, MIN_TILE_HEIGHT, MIN_TILE_WIDTH, Part, Place, RowSize, Spot,
    Tiles, Under, part_at,
};
pub use tools::{
    Clip, OUTPUT_CHARS, OUTPUT_LINES, ToolCall, ToolFamily, ToolGroup, clip, family, fenced,
    file_name, line_counts, unified_diff,
};
pub use usage::{Level, UsageLine, account_line, resets_in, usage_lines};
