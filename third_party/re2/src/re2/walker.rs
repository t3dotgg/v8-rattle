// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/walker-inl.h

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::stack::{
    stack, stack_WalkState_Frag, stack_WalkState_Info_ptr, stack_WalkState_Regexp_ptr, stack_WalkState_bool,
    stack_WalkState_i32,
};
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::third_party::re2::src::re2::compile::{Compiler, Frag};
use crate::third_party::re2::src::re2::prefilter::{Prefilter_Info, Prefilter_Info_Walker};
use crate::third_party::re2::src::re2::regexp::Regexp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker_vtable<T> {
    pub destroy: unsafe fn(*mut Regexp_Walker<T>),
    pub delete: unsafe fn(*mut Regexp_Walker<T>),
    pub PreVisit: unsafe fn(*mut Regexp_Walker<T>, *mut Regexp, T, *mut bool) -> T,
    pub PostVisit: unsafe fn(*mut Regexp_Walker<T>, *mut Regexp, T, T, *mut T, i32) -> T,
    pub Copy_: unsafe fn(*mut Regexp_Walker<T>, T) -> T,
    pub ShortVisit: unsafe fn(*mut Regexp_Walker<T>, *mut Regexp, T) -> T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Walker<T> {
    pub vptr: *const rt::Table,
    /// Walk state for the entire traversal.
    pub stack_: stack<WalkState<T>, __Cr_deque_04573<WalkState<T>>>,
    pub stopped_early_: bool,
    pub max_visits_: i32,
}

pub static Regexp_Walker_bool_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_vtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_vtable::<bool> {
            destroy: Regexp_Walker::<bool>::re2_dtor_50122,
            delete: |p0| unsafe {
                Regexp_Walker::<bool>::re2_dtor_50122(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker::<bool>::PreVisit_bool,
            PostVisit: Regexp_Walker::<bool>::PostVisit_bool,
            Copy_: Regexp_Walker::<bool>::Copy__bool,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static Regexp_Walker_i32_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_vtable::<i32> {
            destroy: Regexp_Walker::<i32>::re2_dtor_bd4dd,
            delete: |p0| unsafe {
                Regexp_Walker::<i32>::re2_dtor_bd4dd(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker::<i32>::PreVisit,
            PostVisit: Regexp_Walker::<i32>::PostVisit,
            Copy_: Regexp_Walker::<i32>::Copy_,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static Regexp_Walker_Frag_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_vtable<Frag>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_vtable::<Frag> {
            destroy: Regexp_Walker::<Frag>::re2_dtor_304ca,
            delete: |p0| unsafe {
                Regexp_Walker::<Frag>::re2_dtor_304ca(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker::<Frag>::PreVisit_Frag,
            PostVisit: Regexp_Walker::<Frag>::PostVisit_Frag,
            Copy_: Regexp_Walker::<Frag>::Copy__Frag,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static Regexp_Walker_Info_ptr_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_vtable<*mut Prefilter_Info>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_vtable::<*mut Prefilter_Info> {
            destroy: Regexp_Walker::<*mut Prefilter_Info>::re2_dtor_a7e49,
            delete: |p0| unsafe {
                Regexp_Walker::<*mut Prefilter_Info>::re2_dtor_a7e49(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker::<*mut Prefilter_Info>::PreVisit_Info_ptr,
            PostVisit: Regexp_Walker::<*mut Prefilter_Info>::PostVisit_Info_ptr,
            Copy_: Regexp_Walker::<*mut Prefilter_Info>::Copy__Info_ptr,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static Regexp_Walker_Regexp_ptr_VTABLE: rt::Const<(rt::VTable<Regexp_Walker_vtable<*mut Regexp>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regexp_Walker_vtable::<*mut Regexp> {
            destroy: Regexp_Walker::<*mut Regexp>::re2_dtor_74ae8,
            delete: |p0| unsafe {
                Regexp_Walker::<*mut Regexp>::re2_dtor_74ae8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: Regexp_Walker::<*mut Regexp>::PreVisit_Regexp_ptr,
            PostVisit: Regexp_Walker::<*mut Regexp>::PostVisit_Regexp_ptr,
            Copy_: Regexp_Walker::<*mut Regexp>::Copy__Regexp_ptr,
            ShortVisit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl<T: Copy> Regexp_Walker<T> {
    /// Returns whether walk was cut off.
    #[inline]
    pub unsafe fn stopped_early(this: *mut Self) -> bool { (*this).stopped_early_ }

    /// Clears the stack.  Should never be necessary, since
    /// Walk always enters and exits with an empty stack.
    /// Logs DFATAL if stack is not already clear.
    pub unsafe fn Reset<const N: usize>(this: *mut Self) {
        if !stack::<WalkState<T>, __Cr_deque_04573<WalkState<T>>>::__Cr_empty_const_a3607(&raw const (*this).stack_) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    151,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<17>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Stack not empty.".as_ptr() as *const [i8; 17],
                ));
            }
            while !stack::<WalkState<T>, __Cr_deque_04573<WalkState<T>>>::__Cr_empty_const_a3607(
                &raw const (*this).stack_,
            ) {
                if (*(*stack::<WalkState<T>, __Cr_deque_04573<WalkState<T>>>::__Cr_top_f4e57::<N>(
                    &raw mut (*this).stack_,
                ))
                .re)
                    .nsub_
                    > 1
                {
                    let p_2 = (*stack::<WalkState<T>, __Cr_deque_04573<WalkState<T>>>::__Cr_top_f4e57::<N>(
                        &raw mut (*this).stack_,
                    ))
                    .child_args;
                    if !p_2.is_null() {
                        rt::operator_delete(p_2 as *mut rt::c_void);
                    }
                }
                stack::<WalkState<T>, __Cr_deque_04573<WalkState<T>>>::__Cr_pop_60571::<N>(&raw mut (*this).stack_);
            }
        }
    }
}

impl Regexp_Walker<bool> {
    /// Virtual method called before visiting re's children.
    /// PreVisit passes ownership of its return value to its caller.
    /// The Arg* that PreVisit returns will be passed to PostVisit as pre_arg
    /// and passed to the child PreVisits and PostVisits as parent_arg.
    /// At the top-most Regexp, parent_arg is arg passed to walk.
    /// If PreVisit sets *stop to true, the walk does not recurse
    /// into the children.  Instead it behaves as though the return
    /// value from PreVisit is the return value from PostVisit.
    /// The default PreVisit returns parent_arg.
    pub unsafe fn PreVisit_bool(this: *mut Self, re: *mut Regexp, parent_arg: bool, stop: *mut bool) -> bool {
        parent_arg
    }

    /// Virtual method called after visiting re's children.
    /// The pre_arg is the T that PreVisit returned.
    /// The child_args is a vector of the T that the child PostVisits returned.
    /// PostVisit takes ownership of pre_arg.
    /// PostVisit takes ownership of the Ts
    /// in *child_args, but not the vector itself.
    /// PostVisit passes ownership of its return value
    /// to its caller.
    /// The default PostVisit simply returns pre_arg.
    pub unsafe fn PostVisit_bool(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: bool,
        pre_arg: bool,
        child_args: *mut bool,
        nchild_args: i32,
    ) -> bool {
        pre_arg
    }

    /// Virtual method called to copy a T,
    /// when Walk notices that more than one child is the same re.
    pub unsafe fn Copy__bool(this: *mut Self, arg: bool) -> bool { arg }

    pub unsafe fn re2_ctor_aa911(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_bool::new();
        (*this).stopped_early_ = false;
    }

    pub unsafe fn re2_dtor_50122(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_bool_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset::<21>(this);
        stack_WalkState_bool::__Cr_dtor_1f129::<21, 21>(&raw mut (*this).stack_);
    }

    pub unsafe fn WalkInternal_bool(this: *mut Self, mut re: *mut Regexp, top_arg: bool, use_copy: bool) -> bool {
        Self::Reset::<21>(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<10>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_bool::__Cr_push_T_28c6f::<21>(
            &raw mut (*this).stack_,
            &mut WalkState::<bool>::new_bool(re, top_arg),
        );
        let mut s = std::ptr::null_mut::<WalkState<bool>>();
        'outer: loop {
            let mut t = false;
            s = stack_WalkState_bool::__Cr_top_f4e57::<21>(&raw mut (*this).stack_);
            re = (*s).re;
            let on_3 = (*s).n;
            'switch: {
                if on_3 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = ((**(this as *const *const Regexp_Walker_vtable<bool>)).ShortVisit)(
                            this,
                            re,
                            (*s).parent_arg,
                        );
                        break 'switch;
                    }
                    let mut stop = false;
                    (*s).pre_arg = Self::PreVisit_bool(this, re, (*s).parent_arg, &raw mut stop);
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
                                Self::Copy__bool(this, *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize));
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_bool::__Cr_push_T_28c6f::<21>(
                                &raw mut (*this).stack_,
                                &mut WalkState::<bool>::new_bool(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_vtable<bool>)).PostVisit)(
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
            stack_WalkState_bool::__Cr_pop_60571::<21>(&raw mut (*this).stack_);
            if stack_WalkState_bool::__Cr_empty_const_a3607(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_bool::__Cr_top_f4e57::<21>(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }

    /// Walks over a regular expression.
    /// Top_arg is passed as parent_arg to PreVisit and PostVisit of re.
    /// Returns the T returned by PostVisit on re.
    pub unsafe fn Walk_bool(this: *mut Self, re: *mut Regexp, top_arg: bool) -> bool {
        // Without the exponential walking behavior,
        // this budget should be more than enough for any
        // regexp, and yet not enough to get us in trouble
        // as far as CPU time.
        (*this).max_visits_ = 1000000;
        Self::WalkInternal_bool(this, re, top_arg, true)
    }
}

impl Regexp_Walker<i32> {
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: i32, stop: *mut bool) -> i32 { parent_arg }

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

    pub unsafe fn Copy_(this: *mut Self, arg: i32) -> i32 { arg }

    pub unsafe fn re2_ctor_af455(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_i32::new();
        (*this).stopped_early_ = false;
    }

    pub unsafe fn re2_dtor_bd4dd(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_i32_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset::<16>(this);
        stack_WalkState_i32::__Cr_dtor_1f129::<16, 16>(&raw mut (*this).stack_);
    }

    pub unsafe fn WalkInternal(this: *mut Self, mut re: *mut Regexp, top_arg: i32, use_copy: bool) -> i32 {
        Self::Reset::<16>(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<10>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_i32::__Cr_push_T_28c6f::<16>(
            &raw mut (*this).stack_,
            &mut WalkState::<i32>::new_i32(re, top_arg),
        );
        let mut s = std::ptr::null_mut::<WalkState<i32>>();
        'outer: loop {
            let mut t: i32 = 0;
            s = stack_WalkState_i32::__Cr_top_f4e57::<16>(&raw mut (*this).stack_);
            re = (*s).re;
            let on_3 = (*s).n;
            'switch: {
                if on_3 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = ((**(this as *const *const Regexp_Walker_vtable<i32>)).ShortVisit)(
                            this,
                            re,
                            (*s).parent_arg,
                        );
                        break 'switch;
                    }
                    let mut stop = false;
                    (*s).pre_arg = ((**(this as *const *const Regexp_Walker_vtable<i32>)).PreVisit)(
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
                            stack_WalkState_i32::__Cr_push_T_28c6f::<16>(
                                &raw mut (*this).stack_,
                                &mut WalkState::<i32>::new_i32(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_vtable<i32>)).PostVisit)(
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
            stack_WalkState_i32::__Cr_pop_60571::<16>(&raw mut (*this).stack_);
            if stack_WalkState_i32::__Cr_empty_const_a3607(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_i32::__Cr_top_f4e57::<16>(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }

    pub unsafe fn Walk(this: *mut Self, re: *mut Regexp, top_arg: i32) -> i32 {
        // Without the exponential walking behavior,
        // this budget should be more than enough for any
        // regexp, and yet not enough to get us in trouble
        // as far as CPU time.
        (*this).max_visits_ = 1000000;
        Self::WalkInternal(this, re, top_arg, true)
    }

    /// Like Walk, but doesn't use Copy.  This can lead to
    /// exponential runtimes on cross-linked Regexps like the
    /// ones generated by Simplify.  To help limit this,
    /// at most max_visits nodes will be visited and then
    /// the walk will be cut off early.
    /// If the walk *is* cut off early, ShortVisit(re)
    /// will be called on regexps that cannot be fully
    /// visited rather than calling PreVisit/PostVisit.
    pub unsafe fn WalkExponential(this: *mut Self, re: *mut Regexp, top_arg: i32, max_visits: i32) -> i32 {
        (*this).max_visits_ = max_visits;
        Self::WalkInternal(this, re, top_arg, false)
    }
}

impl Regexp_Walker<Frag> {
    pub unsafe fn PreVisit_Frag(this: *mut Self, re: *mut Regexp, parent_arg: Frag, stop: *mut bool) -> Frag {
        parent_arg
    }

    pub unsafe fn PostVisit_Frag(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: Frag,
        pre_arg: Frag,
        child_args: *mut Frag,
        nchild_args: i32,
    ) -> Frag {
        pre_arg
    }

    pub unsafe fn Copy__Frag(this: *mut Self, arg: Frag) -> Frag { arg }

    pub unsafe fn re2_ctor_240c1(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Frag_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_Frag::new();
        (*this).stopped_early_ = false;
    }

    pub unsafe fn re2_dtor_304ca(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Frag_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset::<7>(this);
        stack_WalkState_Frag::__Cr_dtor_1f129::<7, 7>(&raw mut (*this).stack_);
    }

    pub unsafe fn WalkInternal_Frag(this: *mut Self, mut re: *mut Regexp, top_arg: Frag, use_copy: bool) -> Frag {
        Self::Reset::<7>(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<10>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_Frag::__Cr_push_T_28c6f::<7>(
            &raw mut (*this).stack_,
            &mut WalkState::<Frag>::new_Frag(re, top_arg),
        );
        let mut s = std::ptr::null_mut::<WalkState<Frag>>();
        'outer: loop {
            let mut t = Frag::new();
            s = stack_WalkState_Frag::__Cr_top_f4e57::<7>(&raw mut (*this).stack_);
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
                    let mut stop = false;
                    (*s).pre_arg = ((**(this as *const *const Regexp_Walker_vtable<Frag>)).PreVisit)(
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
                            let mut t_5: Frag = ((**(this as *const *const Regexp_Walker_vtable<Frag>)).Copy_)(
                                this,
                                *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize),
                            );
                            Frag::re2_op_assign_Frag_ref_9403a((*s).child_args.offset((*s).n as isize), &raw mut t_5);
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_Frag::__Cr_push_T_28c6f::<7>(
                                &raw mut (*this).stack_,
                                &mut WalkState::<Frag>::new_Frag(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_vtable<Frag>)).PostVisit)(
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
            stack_WalkState_Frag::__Cr_pop_60571::<7>(&raw mut (*this).stack_);
            if stack_WalkState_Frag::__Cr_empty_const_a3607(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_Frag::__Cr_top_f4e57::<7>(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                Frag::re2_op_assign_Frag_ref_af5d4((*s).child_args.offset((*s).n as isize), &raw const t);
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }

    pub unsafe fn WalkExponential_Frag(this: *mut Self, re: *mut Regexp, top_arg: Frag, max_visits: i32) -> Frag {
        (*this).max_visits_ = max_visits;
        Self::WalkInternal_Frag(this, re, top_arg, false)
    }
}

impl Regexp_Walker<*mut Prefilter_Info> {
    pub unsafe fn PreVisit_Info_ptr(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Prefilter_Info,
        stop: *mut bool,
    ) -> *mut Prefilter_Info {
        parent_arg
    }

    pub unsafe fn PostVisit_Info_ptr(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Prefilter_Info,
        pre_arg: *mut Prefilter_Info,
        child_args: *mut *mut Prefilter_Info,
        nchild_args: i32,
    ) -> *mut Prefilter_Info {
        pre_arg
    }

    pub unsafe fn Copy__Info_ptr(this: *mut Self, arg: *mut Prefilter_Info) -> *mut Prefilter_Info { arg }

    pub unsafe fn re2_ctor_75dab(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Info_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_Info_ptr::new();
        (*this).stopped_early_ = false;
    }

    pub unsafe fn re2_dtor_a7e49(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Info_ptr_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset::<10>(this);
        stack_WalkState_Info_ptr::__Cr_dtor_1f129::<10, 10>(&raw mut (*this).stack_);
    }

    pub unsafe fn WalkInternal_Info_ptr(
        this: *mut Self,
        mut re: *mut Regexp,
        top_arg: *mut Prefilter_Info,
        use_copy: bool,
    ) -> *mut Prefilter_Info {
        Self::Reset::<10>(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<10>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_Info_ptr::__Cr_push_T_28c6f::<10>(
            &raw mut (*this).stack_,
            &mut WalkState::<*mut Prefilter_Info>::new(re, top_arg),
        );
        let mut s = std::ptr::null_mut::<WalkState<*mut Prefilter_Info>>();
        'outer: loop {
            let mut t = std::ptr::null_mut::<Prefilter_Info>();
            s = stack_WalkState_Info_ptr::__Cr_top_f4e57::<10>(&raw mut (*this).stack_);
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
                    let mut stop = false;
                    (*s).pre_arg = Self::PreVisit_Info_ptr(this, re, (*s).parent_arg, &raw mut stop);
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
                                Self::Copy__Info_ptr(this, *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize));
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_Info_ptr::__Cr_push_T_28c6f::<10>(
                                &raw mut (*this).stack_,
                                &mut WalkState::<*mut Prefilter_Info>::new(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_vtable<*mut Prefilter_Info>)).PostVisit)(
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
            stack_WalkState_Info_ptr::__Cr_pop_60571::<10>(&raw mut (*this).stack_);
            if stack_WalkState_Info_ptr::__Cr_empty_const_a3607(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_Info_ptr::__Cr_top_f4e57::<10>(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }

    pub unsafe fn WalkExponential_Info_ptr(
        this: *mut Self,
        re: *mut Regexp,
        top_arg: *mut Prefilter_Info,
        max_visits: i32,
    ) -> *mut Prefilter_Info {
        (*this).max_visits_ = max_visits;
        Self::WalkInternal_Info_ptr(this, re, top_arg, false)
    }
}

impl Regexp_Walker<*mut Regexp> {
    pub unsafe fn PreVisit_Regexp_ptr(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Regexp,
        stop: *mut bool,
    ) -> *mut Regexp {
        parent_arg
    }

    pub unsafe fn PostVisit_Regexp_ptr(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Regexp,
        pre_arg: *mut Regexp,
        child_args: *mut *mut Regexp,
        nchild_args: i32,
    ) -> *mut Regexp {
        pre_arg
    }

    pub unsafe fn Copy__Regexp_ptr(this: *mut Self, arg: *mut Regexp) -> *mut Regexp { arg }

    pub unsafe fn re2_ctor_79bff(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Regexp_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = stack_WalkState_Regexp_ptr::new();
        (*this).stopped_early_ = false;
    }

    pub unsafe fn re2_dtor_74ae8(this: *mut Self) {
        (*this).vptr = &raw const Regexp_Walker_Regexp_ptr_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset::<10>(this);
        stack_WalkState_Regexp_ptr::__Cr_dtor_1f129::<10, 10>(&raw mut (*this).stack_);
    }

    pub unsafe fn WalkInternal_Regexp_ptr(
        this: *mut Self,
        mut re: *mut Regexp,
        top_arg: *mut Regexp,
        use_copy: bool,
    ) -> *mut Regexp {
        Self::Reset::<10>(this);
        if re.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<10>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Walk NULL".as_ptr() as *const [i8; 10],
                ));
            }
            return top_arg;
        }
        stack_WalkState_Regexp_ptr::__Cr_push_T_28c6f::<10>(
            &raw mut (*this).stack_,
            &mut WalkState::<*mut Regexp>::new(re, top_arg),
        );
        let mut s = std::ptr::null_mut::<WalkState<*mut Regexp>>();
        'outer: loop {
            let mut t = std::ptr::null_mut::<Regexp>();
            s = stack_WalkState_Regexp_ptr::__Cr_top_f4e57::<10>(&raw mut (*this).stack_);
            re = (*s).re;
            let on_3 = (*s).n;
            'switch: {
                if on_3 == -1 {
                    (*this).max_visits_ = (*this).max_visits_.wrapping_sub(1);
                    if (*this).max_visits_ < 0 {
                        (*this).stopped_early_ = true;
                        t = ((**(this as *const *const Regexp_Walker_vtable<*mut Regexp>)).ShortVisit)(
                            this,
                            re,
                            (*s).parent_arg,
                        );
                        break 'switch;
                    }
                    let mut stop = false;
                    (*s).pre_arg = ((**(this as *const *const Regexp_Walker_vtable<*mut Regexp>)).PreVisit)(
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
                                ((**(this as *const *const Regexp_Walker_vtable<*mut Regexp>)).Copy_)(
                                    this,
                                    *(*s).child_args.offset((*s).n.wrapping_sub(1) as isize),
                                );
                            (*s).n = (*s).n.wrapping_add(1);
                        } else {
                            stack_WalkState_Regexp_ptr::__Cr_push_T_28c6f::<10>(
                                &raw mut (*this).stack_,
                                &mut WalkState::<*mut Regexp>::new(*sub.offset((*s).n as isize), (*s).pre_arg),
                            );
                        }
                        continue 'outer;
                    }
                }
                t = ((**(this as *const *const Regexp_Walker_vtable<*mut Regexp>)).PostVisit)(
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
            stack_WalkState_Regexp_ptr::__Cr_pop_60571::<10>(&raw mut (*this).stack_);
            if stack_WalkState_Regexp_ptr::__Cr_empty_const_a3607(&raw const (*this).stack_) {
                return t;
            }
            s = stack_WalkState_Regexp_ptr::__Cr_top_f4e57::<10>(&raw mut (*this).stack_);
            if !(*s).child_args.is_null() {
                *(*s).child_args.offset((*s).n as isize) = t;
            } else {
                (*s).child_arg = t;
            }
            (*s).n = (*s).n.wrapping_add(1);
        }
    }

    pub unsafe fn Walk_Regexp_ptr(this: *mut Self, re: *mut Regexp, top_arg: *mut Regexp) -> *mut Regexp {
        // Without the exponential walking behavior,
        // this budget should be more than enough for any
        // regexp, and yet not enough to get us in trouble
        // as far as CPU time.
        (*this).max_visits_ = 1000000;
        Self::WalkInternal_Regexp_ptr(this, re, top_arg, true)
    }
}

/// State about a single level in the traversal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkState<T> {
    /// The regexp
    pub re: *mut Regexp,
    /// The index of the next child to process; -1 means need to PreVisit
    pub n: i32,
    /// Accumulated arguments.
    pub parent_arg: T,
    pub pre_arg: T,
    /// One-element buffer for child_args.
    pub child_arg: T,
    pub child_args: *mut T,
}

impl WalkState<bool> {
    #[inline]
    pub unsafe fn new_bool(re: *mut Regexp, parent: bool) -> Self {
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

impl WalkState<i32> {
    #[inline]
    pub unsafe fn new_i32(re: *mut Regexp, parent: i32) -> Self {
        Self { re, n: -1, parent_arg: parent, pre_arg: 0, child_arg: 0, child_args: std::ptr::null_mut::<i32>() }
    }
}

impl WalkState<Frag> {
    #[inline]
    pub unsafe fn new_Frag(re: *mut Regexp, parent: Frag) -> Self {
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

impl<T: Copy> WalkState<*mut T> {
    #[inline]
    pub unsafe fn new(re: *mut Regexp, parent: *mut T) -> Self {
        Self {
            re,
            n: -1,
            parent_arg: parent,
            pre_arg: std::ptr::null_mut::<T>(),
            child_arg: std::ptr::null_mut::<T>(),
            child_args: std::ptr::null_mut::<*mut T>(),
        }
    }
}
