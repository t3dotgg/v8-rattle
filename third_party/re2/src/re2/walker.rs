// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/walker-inl.h

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::test_::unittests::copies::lib::stack::{
    stack_WalkState_Frag, stack_WalkState_Info_ptr, stack_WalkState_Regexp_ptr, stack_WalkState_bool,
    stack_WalkState_i32,
};
use crate::third_party::re2::src::re2::compile::{Compiler, Frag};
use crate::third_party::re2::src::re2::prefilter::{Prefilter_Info, Prefilter_Info_Walker};
use crate::third_party::re2::src::re2::regexp::Regexp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_bool_vtable {
    pub destroy: unsafe fn(*mut Regexp_Walker_bool),
    pub delete: unsafe fn(*mut Regexp_Walker_bool),
    pub PreVisit: unsafe fn(*mut Regexp_Walker_bool, *mut Regexp, bool, *mut bool) -> bool,
    pub PostVisit: unsafe fn(*mut Regexp_Walker_bool, *mut Regexp, bool, bool, *mut bool, i32) -> bool,
    pub Copy_: unsafe fn(*mut Regexp_Walker_bool, bool) -> bool,
    pub ShortVisit: unsafe fn(*mut Regexp_Walker_bool, *mut Regexp, bool) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_bool {
    pub vptr: *const rt::Table,
    // Walk state for the entire traversal.
    pub stack_: stack_WalkState_bool,
    pub stopped_early_: bool,
    pub max_visits_: i32,
}

pub static Regexp_Walker_bool_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_bool_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_bool_vtable {
            destroy: Regexp_Walker_bool::dtor,
            delete: |p0| unsafe {
                Regexp_Walker_bool::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker_bool::PreVisit,
            PostVisit: Regexp_Walker_bool::PostVisit,
            Copy_: Regexp_Walker_bool::Copy_,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_i32_vtable {
    pub destroy: unsafe fn(*mut Regexp_Walker_i32),
    pub delete: unsafe fn(*mut Regexp_Walker_i32),
    pub PreVisit: unsafe fn(*mut Regexp_Walker_i32, *mut Regexp, i32, *mut bool) -> i32,
    pub PostVisit: unsafe fn(*mut Regexp_Walker_i32, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub Copy_: unsafe fn(*mut Regexp_Walker_i32, i32) -> i32,
    pub ShortVisit: unsafe fn(*mut Regexp_Walker_i32, *mut Regexp, i32) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_i32 {
    pub vptr: *const rt::Table,
    // Walk state for the entire traversal.
    pub stack_: stack_WalkState_i32,
    pub stopped_early_: bool,
    pub max_visits_: i32,
}

pub static Regexp_Walker_i32_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_i32_vtable {
            destroy: Regexp_Walker_i32::dtor,
            delete: |p0| unsafe {
                Regexp_Walker_i32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker_i32::PreVisit,
            PostVisit: Regexp_Walker_i32::PostVisit,
            Copy_: Regexp_Walker_i32::Copy_,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_Frag_vtable {
    pub destroy: unsafe fn(*mut Regexp_Walker_Frag),
    pub delete: unsafe fn(*mut Regexp_Walker_Frag),
    pub PreVisit: unsafe fn(*mut Regexp_Walker_Frag, *mut Regexp, Frag, *mut bool) -> Frag,
    pub PostVisit: unsafe fn(*mut Regexp_Walker_Frag, *mut Regexp, Frag, Frag, *mut Frag, i32) -> Frag,
    pub Copy_: unsafe fn(*mut Regexp_Walker_Frag, Frag) -> Frag,
    pub ShortVisit: unsafe fn(*mut Regexp_Walker_Frag, *mut Regexp, Frag) -> Frag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_Frag {
    pub vptr: *const rt::Table,
    // Walk state for the entire traversal.
    pub stack_: stack_WalkState_Frag,
    pub stopped_early_: bool,
    pub max_visits_: i32,
}

pub static Regexp_Walker_Frag_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_Frag_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_Frag_vtable {
            destroy: Regexp_Walker_Frag::dtor,
            delete: |p0| unsafe {
                Regexp_Walker_Frag::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker_Frag::PreVisit,
            PostVisit: Regexp_Walker_Frag::PostVisit,
            Copy_: Regexp_Walker_Frag::Copy_,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_Info_ptr_vtable {
    pub destroy: unsafe fn(*mut Regexp_Walker_Info_ptr),
    pub delete: unsafe fn(*mut Regexp_Walker_Info_ptr),
    pub PreVisit:
        unsafe fn(*mut Regexp_Walker_Info_ptr, *mut Regexp, *mut Prefilter_Info, *mut bool) -> *mut Prefilter_Info,
    pub PostVisit: unsafe fn(
        *mut Regexp_Walker_Info_ptr,
        *mut Regexp,
        *mut Prefilter_Info,
        *mut Prefilter_Info,
        *mut *mut Prefilter_Info,
        i32,
    ) -> *mut Prefilter_Info,
    pub Copy_: unsafe fn(*mut Regexp_Walker_Info_ptr, *mut Prefilter_Info) -> *mut Prefilter_Info,
    pub ShortVisit: unsafe fn(*mut Regexp_Walker_Info_ptr, *mut Regexp, *mut Prefilter_Info) -> *mut Prefilter_Info,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_Info_ptr {
    pub vptr: *const rt::Table,
    // Walk state for the entire traversal.
    pub stack_: stack_WalkState_Info_ptr,
    pub stopped_early_: bool,
    pub max_visits_: i32,
}

pub static Regexp_Walker_Info_ptr_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_Info_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_Info_ptr_vtable {
            destroy: Regexp_Walker_Info_ptr::dtor,
            delete: |p0| unsafe {
                Regexp_Walker_Info_ptr::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker_Info_ptr::PreVisit,
            PostVisit: Regexp_Walker_Info_ptr::PostVisit,
            Copy_: Regexp_Walker_Info_ptr::Copy_,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_Regexp_ptr_vtable {
    pub destroy: unsafe fn(*mut Regexp_Walker_Regexp_ptr),
    pub delete: unsafe fn(*mut Regexp_Walker_Regexp_ptr),
    pub PreVisit: unsafe fn(*mut Regexp_Walker_Regexp_ptr, *mut Regexp, *mut Regexp, *mut bool) -> *mut Regexp,
    pub PostVisit: unsafe fn(
        *mut Regexp_Walker_Regexp_ptr,
        *mut Regexp,
        *mut Regexp,
        *mut Regexp,
        *mut *mut Regexp,
        i32,
    ) -> *mut Regexp,
    pub Copy_: unsafe fn(*mut Regexp_Walker_Regexp_ptr, *mut Regexp) -> *mut Regexp,
    pub ShortVisit: unsafe fn(*mut Regexp_Walker_Regexp_ptr, *mut Regexp, *mut Regexp) -> *mut Regexp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_Regexp_ptr {
    pub vptr: *const rt::Table,
    // Walk state for the entire traversal.
    pub stack_: stack_WalkState_Regexp_ptr,
    pub stopped_early_: bool,
    pub max_visits_: i32,
}

pub static Regexp_Walker_Regexp_ptr_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_Regexp_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_Regexp_ptr_vtable {
            destroy: Regexp_Walker_Regexp_ptr::dtor,
            delete: |p0| unsafe {
                Regexp_Walker_Regexp_ptr::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker_Regexp_ptr::PreVisit,
            PostVisit: Regexp_Walker_Regexp_ptr::PostVisit,
            Copy_: Regexp_Walker_Regexp_ptr::Copy_,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl Regexp_Walker_i32 {
    // Returns whether walk was cut off.
    #[inline]
    pub unsafe fn stopped_early(this: *mut Self) -> bool { (*this).stopped_early_ }
}

impl Regexp_Walker_Info_ptr {
    #[inline]
    pub unsafe fn stopped_early(this: *mut Self) -> bool { (*this).stopped_early_ }
}

impl Regexp_Walker_Regexp_ptr {
    #[inline]
    pub unsafe fn stopped_early(this: *mut Self) -> bool { (*this).stopped_early_ }
}

impl Regexp_Walker_bool {
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: bool, stop: *mut bool) -> bool { parent_arg }
}

impl Regexp_Walker_i32 {
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: i32, stop: *mut bool) -> i32 { parent_arg }
}

impl Regexp_Walker_Frag {
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: Frag, stop: *mut bool) -> Frag { parent_arg }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn PreVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Prefilter_Info,
        stop: *mut bool,
    ) -> *mut Prefilter_Info {
        parent_arg
    }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Regexp, stop: *mut bool) -> *mut Regexp {
        parent_arg
    }
}

impl Regexp_Walker_bool {
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: bool,
        pre_arg: bool,
        child_args: *mut bool,
        nchild_args: i32,
    ) -> bool {
        pre_arg
    }
}

impl Regexp_Walker_i32 {
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: i32,
        pre_arg: i32,
        child_args: *mut i32,
        nchild_args: i32,
    ) -> i32 {
        pre_arg
    }
}

impl Regexp_Walker_Frag {
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: Frag,
        pre_arg: Frag,
        child_args: *mut Frag,
        nchild_args: i32,
    ) -> Frag {
        pre_arg
    }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Prefilter_Info,
        pre_arg: *mut Prefilter_Info,
        child_args: *mut *mut Prefilter_Info,
        nchild_args: i32,
    ) -> *mut Prefilter_Info {
        pre_arg
    }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Regexp,
        pre_arg: *mut Regexp,
        child_args: *mut *mut Regexp,
        nchild_args: i32,
    ) -> *mut Regexp {
        pre_arg
    }
}

impl Regexp_Walker_bool {
    pub unsafe fn Copy_(this: *mut Self, arg: bool) -> bool { arg }
}

impl Regexp_Walker_i32 {
    pub unsafe fn Copy_(this: *mut Self, arg: i32) -> i32 { arg }
}

impl Regexp_Walker_Frag {
    pub unsafe fn Copy_(this: *mut Self, arg: Frag) -> Frag { arg }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn Copy_(this: *mut Self, arg: *mut Prefilter_Info) -> *mut Prefilter_Info { arg }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn Copy_(this: *mut Self, arg: *mut Regexp) -> *mut Regexp { arg }
}

// State about a single level in the traversal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkState_bool {
    pub re: *mut Regexp,
    pub n: i32,
    pub parent_arg: bool,
    pub pre_arg: bool,
    pub child_arg: bool,
    pub child_args: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkState_i32 {
    pub re: *mut Regexp,
    pub n: i32,
    pub parent_arg: i32,
    pub pre_arg: i32,
    pub child_arg: i32,
    pub child_args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkState_Frag {
    pub re: *mut Regexp,
    pub n: i32,
    pub parent_arg: Frag,
    pub pre_arg: Frag,
    pub child_arg: Frag,
    pub child_args: *mut Frag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkState_Info_ptr {
    pub re: *mut Regexp,
    pub n: i32,
    pub parent_arg: *mut Prefilter_Info,
    pub pre_arg: *mut Prefilter_Info,
    pub child_arg: *mut Prefilter_Info,
    pub child_args: *mut *mut Prefilter_Info,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkState_Regexp_ptr {
    pub re: *mut Regexp,
    pub n: i32,
    pub parent_arg: *mut Regexp,
    pub pre_arg: *mut Regexp,
    pub child_arg: *mut Regexp,
    pub child_args: *mut *mut Regexp,
}

impl WalkState_bool {
    #[inline]
    pub unsafe fn new(re: *mut Regexp, parent: bool) -> Self {
        Self {
            re,
            n: -1,
            parent_arg: parent,
            pre_arg: false,
            child_arg: false,
            child_args: std::ptr::null_mut::<bool>(),
        }
    }
}

impl WalkState_i32 {
    #[inline]
    pub unsafe fn new(re: *mut Regexp, parent: i32) -> Self {
        Self { re, n: -1, parent_arg: parent, pre_arg: 0, child_arg: 0, child_args: std::ptr::null_mut::<i32>() }
    }
}

impl WalkState_Frag {
    #[inline]
    pub unsafe fn new(re: *mut Regexp, parent: Frag) -> Self {
        Self {
            re,
            n: -1,
            parent_arg: parent,
            pre_arg: Frag::new(),
            child_arg: Frag::new(),
            child_args: std::ptr::null_mut::<Frag>(),
        }
    }
}

impl WalkState_Info_ptr {
    #[inline]
    pub unsafe fn new(re: *mut Regexp, parent: *mut Prefilter_Info) -> Self {
        Self {
            re,
            n: -1,
            parent_arg: parent,
            pre_arg: std::ptr::null_mut::<Prefilter_Info>(),
            child_arg: std::ptr::null_mut::<Prefilter_Info>(),
            child_args: std::ptr::null_mut::<*mut Prefilter_Info>(),
        }
    }
}

impl WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn new(re: *mut Regexp, parent: *mut Regexp) -> Self {
        Self {
            re,
            n: -1,
            parent_arg: parent,
            pre_arg: std::ptr::null_mut::<Regexp>(),
            child_arg: std::ptr::null_mut::<Regexp>(),
            child_args: std::ptr::null_mut::<*mut Regexp>(),
        }
    }
}

impl Regexp_Walker_bool {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_bool::new();
        (*this).stopped_early_ = false;
    }
}

impl Regexp_Walker_i32 {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_i32::new();
        (*this).stopped_early_ = false;
    }
}

impl Regexp_Walker_Frag {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Frag_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_Frag::new();
        (*this).stopped_early_ = false;
    }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Info_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_Info_ptr::new();
        (*this).stopped_early_ = false;
    }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Regexp_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_Regexp_ptr::new();
        (*this).stopped_early_ = false;
    }
}

impl Regexp_Walker_bool {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_bool_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset(this);
        stack_WalkState_bool::dtor(&raw mut (*this).stack_);
    }
}

impl Regexp_Walker_i32 {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_i32_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset(this);
        stack_WalkState_i32::dtor(&raw mut (*this).stack_);
    }
}

impl Regexp_Walker_Frag {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Frag_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset(this);
        stack_WalkState_Frag::dtor(&raw mut (*this).stack_);
    }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Info_ptr_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset(this);
        stack_WalkState_Info_ptr::dtor(&raw mut (*this).stack_);
    }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Regexp_ptr_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset(this);
        stack_WalkState_Regexp_ptr::dtor(&raw mut (*this).stack_);
    }
}

impl Regexp_Walker_bool {
    // Clears the stack.  Should never be necessary, since
    // Walk always enters and exits with an empty stack.
    // Logs DFATAL if stack is not already clear.
    pub unsafe fn Reset(this: *mut Self) {
        if !stack_WalkState_bool::empty(&raw const (*this).stack_) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    151,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_17(
                    LogMessage::InternalStream(t_1.live()),
                    c"Stack not empty.".as_ptr() as *const [i8; 17],
                ));
            }
            while !stack_WalkState_bool::empty(&raw const (*this).stack_) {
                if (*(*stack_WalkState_bool::top(&raw mut (*this).stack_)).re).nsub_ > 1 {
                    let p_2 = (*stack_WalkState_bool::top(&raw mut (*this).stack_)).child_args;
                    if !p_2.is_null() {
                        rt::operator_delete(p_2 as *mut rt::c_void);
                    }
                }
                stack_WalkState_bool::pop(&raw mut (*this).stack_);
            }
        }
    }
}

impl Regexp_Walker_i32 {
    pub unsafe fn Reset(this: *mut Self) {
        if !stack_WalkState_i32::empty(&raw const (*this).stack_) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    151,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_17(
                    LogMessage::InternalStream(t_1.live()),
                    c"Stack not empty.".as_ptr() as *const [i8; 17],
                ));
            }
            while !stack_WalkState_i32::empty(&raw const (*this).stack_) {
                if (*(*stack_WalkState_i32::top(&raw mut (*this).stack_)).re).nsub_ > 1 {
                    let p_2 = (*stack_WalkState_i32::top(&raw mut (*this).stack_)).child_args;
                    if !p_2.is_null() {
                        rt::operator_delete(p_2 as *mut rt::c_void);
                    }
                }
                stack_WalkState_i32::pop(&raw mut (*this).stack_);
            }
        }
    }
}

impl Regexp_Walker_Frag {
    pub unsafe fn Reset(this: *mut Self) {
        if !stack_WalkState_Frag::empty(&raw const (*this).stack_) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    151,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_17(
                    LogMessage::InternalStream(t_1.live()),
                    c"Stack not empty.".as_ptr() as *const [i8; 17],
                ));
            }
            while !stack_WalkState_Frag::empty(&raw const (*this).stack_) {
                if (*(*stack_WalkState_Frag::top(&raw mut (*this).stack_)).re).nsub_ > 1 {
                    let p_2 = (*stack_WalkState_Frag::top(&raw mut (*this).stack_)).child_args;
                    if !p_2.is_null() {
                        rt::operator_delete(p_2 as *mut rt::c_void);
                    }
                }
                stack_WalkState_Frag::pop(&raw mut (*this).stack_);
            }
        }
    }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn Reset(this: *mut Self) {
        if !stack_WalkState_Info_ptr::empty(&raw const (*this).stack_) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    151,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_17(
                    LogMessage::InternalStream(t_1.live()),
                    c"Stack not empty.".as_ptr() as *const [i8; 17],
                ));
            }
            while !stack_WalkState_Info_ptr::empty(&raw const (*this).stack_) {
                if (*(*stack_WalkState_Info_ptr::top(&raw mut (*this).stack_)).re).nsub_ > 1 {
                    let p_2 = (*stack_WalkState_Info_ptr::top(&raw mut (*this).stack_)).child_args;
                    if !p_2.is_null() {
                        rt::operator_delete(p_2 as *mut rt::c_void);
                    }
                }
                stack_WalkState_Info_ptr::pop(&raw mut (*this).stack_);
            }
        }
    }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn Reset(this: *mut Self) {
        if !stack_WalkState_Regexp_ptr::empty(&raw const (*this).stack_) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    151,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_17(
                    LogMessage::InternalStream(t_1.live()),
                    c"Stack not empty.".as_ptr() as *const [i8; 17],
                ));
            }
            while !stack_WalkState_Regexp_ptr::empty(&raw const (*this).stack_) {
                if (*(*stack_WalkState_Regexp_ptr::top(&raw mut (*this).stack_)).re).nsub_ > 1 {
                    let p_2 = (*stack_WalkState_Regexp_ptr::top(&raw mut (*this).stack_)).child_args;
                    if !p_2.is_null() {
                        rt::operator_delete(p_2 as *mut rt::c_void);
                    }
                }
                stack_WalkState_Regexp_ptr::pop(&raw mut (*this).stack_);
            }
        }
    }
}

impl Regexp_Walker_bool {
    pub unsafe fn WalkInternal(this: *mut Self, mut re: *mut Regexp, top_arg: bool, use_copy: bool) -> bool {
        Self::Reset(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_10(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_bool::push(&raw mut (*this).stack_, &mut WalkState_bool::new(re, top_arg));
        let mut s = std::ptr::null_mut::<WalkState_bool>();
        'outer: loop {
            let mut t = false;
            s = stack_WalkState_bool::top(&raw mut (*this).stack_);
            re = (*s).re;
            let on_3 = (*s).n;
            'switch: {
                if on_3 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = ((**(this as *const *const Regexp_Walker_bool_vtable)).ShortVisit)(
                            this,
                            re,
                            (*s).parent_arg,
                        );
                        break 'switch;
                    }
                    let mut stop: bool = false;
                    (*s).pre_arg = Self::PreVisit(this, re, (*s).parent_arg, &raw mut stop);
                    if stop {
                        t = (*s).pre_arg;
                        break 'switch;
                    }
                    (*s).n = 0;
                    (*s).child_args = std::ptr::null_mut::<bool>();
                    if (*re).nsub_ == 1 {
                        (*s).child_args = &raw mut (*s).child_arg;
                    } else if (*re).nsub_ > 1 {
                        (*s).child_args =
                            rt::operator_new(rt::array_size::<bool>((*re).nsub_ as usize, 0)) as *mut bool;
                    }
                }
                if (*re).nsub_ > 0 {
                    let sub = Regexp::sub(re);
                    if (*s).n < (*re).nsub_ as i32 {
                        if use_copy
                            && (*s).n > 0
                            && *sub.offset((*s).n.wrapping_sub(1) as isize) == *sub.offset((*s).n as isize)
                        {
                            *(*s).child_args.offset((*s).n as isize) =
                                Self::Copy_(this, *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize));
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_bool::push(
                                &raw mut (*this).stack_,
                                &mut WalkState_bool::new(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_bool_vtable)).PostVisit)(
                    this,
                    re,
                    (*s).parent_arg,
                    (*s).pre_arg,
                    (*s).child_args,
                    (*s).n,
                );
                if (*re).nsub_ > 1 {
                    if !(*s).child_args.is_null() {
                        rt::operator_delete((*s).child_args as *mut rt::c_void);
                    }
                }
            }
            // We've finished stack_.top().
            // Update next guy down.
            stack_WalkState_bool::pop(&raw mut (*this).stack_);
            if stack_WalkState_bool::empty(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_bool::top(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }
}

impl Regexp_Walker_i32 {
    pub unsafe fn WalkInternal(this: *mut Self, mut re: *mut Regexp, top_arg: i32, use_copy: bool) -> i32 {
        Self::Reset(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_10(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_i32::push(&raw mut (*this).stack_, &mut WalkState_i32::new(re, top_arg));
        let mut s = std::ptr::null_mut::<WalkState_i32>();
        'outer: loop {
            let mut t: i32 = 0;
            s = stack_WalkState_i32::top(&raw mut (*this).stack_);
            re = (*s).re;
            let on_3 = (*s).n;
            'switch: {
                if on_3 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = ((**(this as *const *const Regexp_Walker_i32_vtable)).ShortVisit)(
                            this,
                            re,
                            (*s).parent_arg,
                        );
                        break 'switch;
                    }
                    let mut stop: bool = false;
                    (*s).pre_arg = ((**(this as *const *const Regexp_Walker_i32_vtable)).PreVisit)(
                        this,
                        re,
                        (*s).parent_arg,
                        &raw mut stop,
                    );
                    if stop {
                        t = (*s).pre_arg;
                        break 'switch;
                    }
                    (*s).n = 0;
                    (*s).child_args = std::ptr::null_mut::<i32>();
                    if (*re).nsub_ == 1 {
                        (*s).child_args = &raw mut (*s).child_arg;
                    } else if (*re).nsub_ > 1 {
                        (*s).child_args = rt::operator_new(rt::array_size::<i32>((*re).nsub_ as usize, 0)) as *mut i32;
                    }
                }
                if (*re).nsub_ > 0 {
                    let sub = Regexp::sub(re);
                    if (*s).n < (*re).nsub_ as i32 {
                        if use_copy
                            && (*s).n > 0
                            && *sub.offset((*s).n.wrapping_sub(1) as isize) == *sub.offset((*s).n as isize)
                        {
                            *(*s).child_args.offset((*s).n as isize) =
                                Self::Copy_(this, *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize));
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_i32::push(
                                &raw mut (*this).stack_,
                                &mut WalkState_i32::new(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_i32_vtable)).PostVisit)(
                    this,
                    re,
                    (*s).parent_arg,
                    (*s).pre_arg,
                    (*s).child_args,
                    (*s).n,
                );
                if (*re).nsub_ > 1 {
                    if !(*s).child_args.is_null() {
                        rt::operator_delete((*s).child_args as *mut rt::c_void);
                    }
                }
            }
            // We've finished stack_.top().
            // Update next guy down.
            stack_WalkState_i32::pop(&raw mut (*this).stack_);
            if stack_WalkState_i32::empty(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_i32::top(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }
}

impl Regexp_Walker_Frag {
    pub unsafe fn WalkInternal(this: *mut Self, mut re: *mut Regexp, top_arg: Frag, use_copy: bool) -> Frag {
        Self::Reset(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_10(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_Frag::push(&raw mut (*this).stack_, &mut WalkState_Frag::new(re, top_arg));
        let mut s = std::ptr::null_mut::<WalkState_Frag>();
        'outer: loop {
            let mut t = Frag::new();
            s = stack_WalkState_Frag::top(&raw mut (*this).stack_);
            re = (*s).re;
            let on_6 = (*s).n;
            'switch: {
                if on_6 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = Compiler::ShortVisit(this as *mut Compiler, re, (*s).parent_arg);
                        break 'switch;
                    }
                    let mut stop: bool = false;
                    (*s).pre_arg = ((**(this as *const *const Regexp_Walker_Frag_vtable)).PreVisit)(
                        this,
                        re,
                        (*s).parent_arg,
                        &raw mut stop,
                    );
                    if stop {
                        t = (*s).pre_arg;
                        break 'switch;
                    }
                    (*s).n = 0;
                    (*s).child_args = std::ptr::null_mut::<Frag>();
                    if (*re).nsub_ == 1 {
                        (*s).child_args = &raw mut (*s).child_arg;
                    } else if (*re).nsub_ > 1 {
                        let p_2 = rt::operator_new(rt::array_size::<Frag>((*re).nsub_ as usize, 0)) as *mut Frag;
                        rt::construct_array(p_2, (*re).nsub_ as usize, |e_3| *e_3 = Frag::new());
                        (*s).child_args = p_2;
                    }
                }
                if (*re).nsub_ > 0 {
                    let sub = Regexp::sub(re);
                    if (*s).n < (*re).nsub_ as i32 {
                        if use_copy
                            && (*s).n > 0
                            && *sub.offset((*s).n.wrapping_sub(1) as isize) == *sub.offset((*s).n as isize)
                        {
                            let mut t_5: Frag = ((**(this as *const *const Regexp_Walker_Frag_vtable)).Copy_)(
                                this,
                                *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize),
                            );
                            Frag::re2_op_assign_Frag_ref_9403a((*s).child_args.offset((*s).n as isize), &raw mut t_5);
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_Frag::push(
                                &raw mut (*this).stack_,
                                &mut WalkState_Frag::new(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_Frag_vtable)).PostVisit)(
                    this,
                    re,
                    (*s).parent_arg,
                    (*s).pre_arg,
                    (*s).child_args,
                    (*s).n,
                );
                if (*re).nsub_ > 1 {
                    if !(*s).child_args.is_null() {
                        rt::operator_delete((*s).child_args as *mut rt::c_void);
                    }
                }
            }
            // We've finished stack_.top().
            // Update next guy down.
            stack_WalkState_Frag::pop(&raw mut (*this).stack_);
            if stack_WalkState_Frag::empty(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_Frag::top(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                Frag::re2_op_assign_Frag_ref_af5d4((*s).child_args.offset((*s).n as isize), &raw const t);
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn WalkInternal(
        this: *mut Self,
        mut re: *mut Regexp,
        top_arg: *mut Prefilter_Info,
        use_copy: bool,
    ) -> *mut Prefilter_Info {
        Self::Reset(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_10(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_Info_ptr::push(&raw mut (*this).stack_, &mut WalkState_Info_ptr::new(re, top_arg));
        let mut s = std::ptr::null_mut::<WalkState_Info_ptr>();
        'outer: loop {
            let mut t = std::ptr::null_mut::<Prefilter_Info>();
            s = stack_WalkState_Info_ptr::top(&raw mut (*this).stack_);
            re = (*s).re;
            let on_3 = (*s).n;
            'switch: {
                if on_3 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = Prefilter_Info_Walker::ShortVisit(this as *mut Prefilter_Info_Walker, re, (*s).parent_arg);
                        break 'switch;
                    }
                    let mut stop: bool = false;
                    (*s).pre_arg = Self::PreVisit(this, re, (*s).parent_arg, &raw mut stop);
                    if stop {
                        t = (*s).pre_arg;
                        break 'switch;
                    }
                    (*s).n = 0;
                    (*s).child_args = std::ptr::null_mut::<*mut Prefilter_Info>();
                    if (*re).nsub_ == 1 {
                        (*s).child_args = &raw mut (*s).child_arg;
                    } else if (*re).nsub_ > 1 {
                        (*s).child_args =
                            rt::operator_new(rt::array_size::<*mut Prefilter_Info>((*re).nsub_ as usize, 0))
                                as *mut *mut Prefilter_Info;
                    }
                }
                if (*re).nsub_ > 0 {
                    let sub = Regexp::sub(re);
                    if (*s).n < (*re).nsub_ as i32 {
                        if use_copy
                            && (*s).n > 0
                            && *sub.offset((*s).n.wrapping_sub(1) as isize) == *sub.offset((*s).n as isize)
                        {
                            *(*s).child_args.offset((*s).n as isize) =
                                Self::Copy_(this, *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize));
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_Info_ptr::push(
                                &raw mut (*this).stack_,
                                &mut WalkState_Info_ptr::new(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_Info_ptr_vtable)).PostVisit)(
                    this,
                    re,
                    (*s).parent_arg,
                    (*s).pre_arg,
                    (*s).child_args,
                    (*s).n,
                );
                if (*re).nsub_ > 1 {
                    if !(*s).child_args.is_null() {
                        rt::operator_delete((*s).child_args as *mut rt::c_void);
                    }
                }
            }
            // We've finished stack_.top().
            // Update next guy down.
            stack_WalkState_Info_ptr::pop(&raw mut (*this).stack_);
            if stack_WalkState_Info_ptr::empty(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_Info_ptr::top(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn WalkInternal(
        this: *mut Self,
        mut re: *mut Regexp,
        top_arg: *mut Regexp,
        use_copy: bool,
    ) -> *mut Regexp {
        Self::Reset(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_10(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_Regexp_ptr::push(&raw mut (*this).stack_, &mut WalkState_Regexp_ptr::new(re, top_arg));
        let mut s = std::ptr::null_mut::<WalkState_Regexp_ptr>();
        'outer: loop {
            let mut t = std::ptr::null_mut::<Regexp>();
            s = stack_WalkState_Regexp_ptr::top(&raw mut (*this).stack_);
            re = (*s).re;
            let on_3 = (*s).n;
            'switch: {
                if on_3 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = ((**(this as *const *const Regexp_Walker_Regexp_ptr_vtable)).ShortVisit)(
                            this,
                            re,
                            (*s).parent_arg,
                        );
                        break 'switch;
                    }
                    let mut stop: bool = false;
                    (*s).pre_arg = ((**(this as *const *const Regexp_Walker_Regexp_ptr_vtable)).PreVisit)(
                        this,
                        re,
                        (*s).parent_arg,
                        &raw mut stop,
                    );
                    if stop {
                        t = (*s).pre_arg;
                        break 'switch;
                    }
                    (*s).n = 0;
                    (*s).child_args = std::ptr::null_mut::<*mut Regexp>();
                    if (*re).nsub_ == 1 {
                        (*s).child_args = &raw mut (*s).child_arg;
                    } else if (*re).nsub_ > 1 {
                        (*s).child_args = rt::operator_new(rt::array_size::<*mut Regexp>((*re).nsub_ as usize, 0))
                            as *mut *mut Regexp;
                    }
                }
                if (*re).nsub_ > 0 {
                    let sub = Regexp::sub(re);
                    if (*s).n < (*re).nsub_ as i32 {
                        if use_copy
                            && (*s).n > 0
                            && *sub.offset((*s).n.wrapping_sub(1) as isize) == *sub.offset((*s).n as isize)
                        {
                            *(*s).child_args.offset((*s).n as isize) =
                                ((**(this as *const *const Regexp_Walker_Regexp_ptr_vtable)).Copy_)(
                                    this,
                                    *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize),
                                );
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_Regexp_ptr::push(
                                &raw mut (*this).stack_,
                                &mut WalkState_Regexp_ptr::new(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_Regexp_ptr_vtable)).PostVisit)(
                    this,
                    re,
                    (*s).parent_arg,
                    (*s).pre_arg,
                    (*s).child_args,
                    (*s).n,
                );
                if (*re).nsub_ > 1 {
                    if !(*s).child_args.is_null() {
                        rt::operator_delete((*s).child_args as *mut rt::c_void);
                    }
                }
            }
            // We've finished stack_.top().
            // Update next guy down.
            stack_WalkState_Regexp_ptr::pop(&raw mut (*this).stack_);
            if stack_WalkState_Regexp_ptr::empty(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_Regexp_ptr::top(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }
}

impl Regexp_Walker_bool {
    pub unsafe fn Walk(this: *mut Self, re: *mut Regexp, top_arg: bool) -> bool {
        // Without the exponential walking behavior,
        // this budget should be more than enough for any
        // regexp, and yet not enough to get us in trouble
        // as far as CPU time.
        (*this).max_visits_ = 1000000;
        Self::WalkInternal(this, re, top_arg, true)
    }
}

impl Regexp_Walker_i32 {
    pub unsafe fn Walk(this: *mut Self, re: *mut Regexp, top_arg: i32) -> i32 {
        // Without the exponential walking behavior,
        // this budget should be more than enough for any
        // regexp, and yet not enough to get us in trouble
        // as far as CPU time.
        (*this).max_visits_ = 1000000;
        Self::WalkInternal(this, re, top_arg, true)
    }
}

impl Regexp_Walker_Regexp_ptr {
    pub unsafe fn Walk(this: *mut Self, re: *mut Regexp, top_arg: *mut Regexp) -> *mut Regexp {
        // Without the exponential walking behavior,
        // this budget should be more than enough for any
        // regexp, and yet not enough to get us in trouble
        // as far as CPU time.
        (*this).max_visits_ = 1000000;
        Self::WalkInternal(this, re, top_arg, true)
    }
}

impl Regexp_Walker_i32 {
    pub unsafe fn WalkExponential(this: *mut Self, re: *mut Regexp, top_arg: i32, max_visits: i32) -> i32 {
        (*this).max_visits_ = max_visits;
        Self::WalkInternal(this, re, top_arg, false)
    }
}

impl Regexp_Walker_Frag {
    pub unsafe fn WalkExponential(this: *mut Self, re: *mut Regexp, top_arg: Frag, max_visits: i32) -> Frag {
        (*this).max_visits_ = max_visits;
        Self::WalkInternal(this, re, top_arg, false)
    }
}

impl Regexp_Walker_Info_ptr {
    pub unsafe fn WalkExponential(
        this: *mut Self,
        re: *mut Regexp,
        top_arg: *mut Prefilter_Info,
        max_visits: i32,
    ) -> *mut Prefilter_Info {
        (*this).max_visits_ = max_visits;
        Self::WalkInternal(this, re, top_arg, false)
    }
}
