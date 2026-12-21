// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/libplatform/libplatform.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IdleTaskSupport {
    Disabled,
    Enabled,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InProcessStackDumping {
    Disabled,
    Enabled,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MessageLoopBehavior {
    DoNotWait = 0,
    WaitForWork = 1,
}

impl MessageLoopBehavior {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::WaitForWork as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PriorityMode {
    DontApply,
    Apply,
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/libplatform/libplatform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
