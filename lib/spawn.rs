// Definitions for POSIX spawn interface.
// Copyright (C) 2000-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/spawn.h

use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_sched_param::sched_param;
use crate::opaque::__spawn_action;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct posix_spawnattr_t {
    pub __flags: i16,
    pub __pgrp: i32,
    pub __sd: __sigset_t,
    pub __ss: __sigset_t,
    pub __sp: sched_param,
    pub __policy: i32,
    pub __pad: [i32; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct posix_spawn_file_actions_t {
    pub __allocated: i32,
    pub __used: i32,
    pub __actions: Ptr<__spawn_action>,
    pub __pad: [i32; 16],
}
