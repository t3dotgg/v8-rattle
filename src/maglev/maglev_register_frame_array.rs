// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-register-frame-array.h

use crate::lib::memory::uninitialized_fill_n;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_ir::ValueNode;
use rt::{Place as _, Ptr, Text as _};

/// Vector of values associated with a bytecode's register frame. Indexable by
/// interpreter register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFrameArray<T> {
    /// Butterfly pointer for registers, pointing into the middle of a
    /// Zone-allocated Node array.
    ///                                        |
    ///                                        v
    /// [Parameters] [Unoptimized Frame Header] [Locals]
    pub frame_start: Ptr<T>,
}

impl RegisterFrameArray<ContextScopeInfo> {
    #[inline]
    pub unsafe fn new(info: Ptr<MaglevCompilationUnit>) -> Self {
        let mut this = Self { frame_start: Ptr::null() };
        // The first local is at index zero, parameters are behind it with
        // negative indices, and the unoptimized frame header is between the two,
        // so the entire frame state including parameters is the number of locals
        // and parameters, plus the number of slots between them.
        let frame_size_between_params_and_locals: i32 = 9;
        let size =
            (info.parameter_count() as i32 + frame_size_between_params_and_locals).wrapping_add(info.register_count());
        let frame = info.zone().allocate_array::<ContextScopeInfo>(size as usize);
        uninitialized_fill_n(frame, size, Ptr::to(&mut ContextScopeInfo::new()));
        // Set frame_start to a "butterfly" pointer into the middle of the above
        // Zone-allocated array, so that locals start at zero.
        this.frame_start =
            frame.offset(info.parameter_count() as isize).offset(frame_size_between_params_and_locals as isize);
        this
    }
}

impl RegisterFrameArray<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn new(info: Ptr<MaglevCompilationUnit>) -> Self {
        let mut this = Self { frame_start: Ptr::null() };
        // The first local is at index zero, parameters are behind it with
        // negative indices, and the unoptimized frame header is between the two,
        // so the entire frame state including parameters is the number of locals
        // and parameters, plus the number of slots between them.
        let frame_size_between_params_and_locals: i32 = 9;
        let size =
            (info.parameter_count() as i32 + frame_size_between_params_and_locals).wrapping_add(info.register_count());
        let frame = info.zone().allocate_array::<Ptr<ValueNode>>(size as usize);
        uninitialized_fill_n(frame, size, Ptr::to(&mut Ptr::null()));
        // Set frame_start to a "butterfly" pointer into the middle of the above
        // Zone-allocated array, so that locals start at zero.
        this.frame_start =
            frame.offset(info.parameter_count() as isize).offset(frame_size_between_params_and_locals as isize);
        this
    }
}

impl<T: Copy> RegisterFrameArray<T> {
    #[inline]
    pub unsafe fn index_mut(&self, reg: Register) -> Ptr<T> { self.frame_start.offset(reg.index() as isize) }

    #[inline]
    pub unsafe fn index(self, reg: Register) -> Ptr<T> { self.frame_start.offset(reg.index() as isize) }
}
