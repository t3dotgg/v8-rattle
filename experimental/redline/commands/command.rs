// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/command.h

use crate::experimental::redline::base::flags::Flags;
use rt::{Place as _, Ptr, Text as _};

/// A redline subcommand: "redline <name> [flags] [positional args]".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Command {
    pub name: Ptr<i8>,
    pub summary: Ptr<i8>,
    /// Full usage text, printed by "redline help <name>".
    pub usage: Ptr<i8>,
    pub run: Option<unsafe fn(*const Flags) -> i32>,
}

/// Exit codes shared by all commands.
pub const EXIT_OK: i32 = 0;

pub const EXIT_FAILURE: i32 = 1;

pub const EXIT_USAGE: i32 = 2;
