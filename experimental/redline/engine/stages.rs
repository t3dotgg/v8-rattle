// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/stages.cc, experimental/redline/engine/stages.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::StringPrintf;
use crate::imports::strtol;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_string_JsonValue};
use crate::lib::__vector::vector::{__Cr_vector_pair_string_JsonValue_da383, vector_JsonValue, vector_i32, vector_string};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

pub static kStageNames: rt::Const<[basic_string_view<i8, char_traits_i8>; 6]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"pick".as_ptr(), __size_: 4, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"prefix".as_ptr(), __size_: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"mutate".as_ptr(), __size_: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"check".as_ptr(), __size_: 5, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> {
        __data_: c"minimize".as_ptr(),
        __size_: 8,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, char_traits_i8> { __data_: c"publish".as_ptr(), __size_: 7, _of: std::marker::PhantomData },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerInfo {
    pub trigger: CaptureTrigger,
    pub name: basic_string_view<i8, char_traits_i8>,
    /// pick, prefix, mutate, check, minimize, publish
    pub stages: [bool; kNumStages as usize],
}

pub static kTriggers: rt::Const<[TriggerInfo; 8]> = rt::Const::new([
    TriggerInfo {
        trigger: capture_trigger::kTimeout,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"timeout".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, true, true, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kCrash,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"crash".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kFailed,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"failed".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kInvalid,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"invalid".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kNoop,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"noop".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        stages: [false, true, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kInteresting,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"interesting".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kFlaky,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"flaky".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, false, true, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kRejected,
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"rejected".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, false, false, true, false],
    },
]);

pub unsafe fn Info(trigger: CaptureTrigger) -> *const TriggerInfo {
    for t in rt::each_in(kTriggers.p()) {
        if (*t).trigger == trigger {
            return t;
        }
    }
    &raw const (*kTriggers.p())[0]
}

pub unsafe fn SplitList(ret: *mut vector_string, text: basic_string_view<i8, char_traits_i8>) {
    *ret = vector_string::new();
    let _out = rt::guard(ret);
    let mut start: usize = 0;
    while start <= text.size() {
        let mut comma = text.find(b',' as i8, start);
        if comma == usize::MAX {
            comma = text.size();
        }
        if comma > start {
            vector_string::emplace_back_string_view_ref_1091(
                ret,
                &mut text.__Cr_substr_usize_usize_const_620df(start, comma.wrapping_sub(start)),
            );
        }
        start = comma.wrapping_add(1);
    }
    core::mem::forget(_out);
}

pub unsafe fn TriggerList(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    for t in rt::each_in(kTriggers.p()) {
        if !<basic_string<i8>>::__Cr_empty_const_672c8(ret) {
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c", ".as_ptr());
        }
        <basic_string<i8>>::op_add_assign_string_view_0(ret, (*t).name);
    }
    core::mem::forget(_out);
}

pub unsafe fn StageName(stage: Stage) -> basic_string_view<i8, char_traits_i8> {
    *(kStageNames.p() as *const basic_string_view<i8, char_traits_i8>).offset(stage as isize)
}

/// Returns false for an unknown name.
pub unsafe fn ParseStage(name: basic_string_view<i8, char_traits_i8>, out: *mut Stage) -> bool {
    for i in 0..kNumStages {
        if op_eq_i8_char_traits_i8_1(
            *(kStageNames.p() as *const basic_string_view<i8, char_traits_i8>).offset(i as isize),
            name,
        ) {
            *out = i;
            return true;
        }
    }
    false
}

pub unsafe fn CaptureTriggerName(trigger: CaptureTrigger) -> basic_string_view<i8, char_traits_i8> {
    (*Info(trigger)).name
}

pub unsafe fn ParseCaptureTrigger(name: basic_string_view<i8, char_traits_i8>, out: *mut CaptureTrigger) -> bool {
    for t in rt::each_in(kTriggers.p()) {
        if op_eq_i8_char_traits_i8_1((*t).name, name) {
            *out = (*t).trigger;
            return true;
        }
    }
    false
}

pub unsafe fn CaptureTriggerApplies(stage: Stage, trigger: CaptureTrigger) -> bool {
    *(&raw const (*Info(trigger)).stages as *const bool).offset(stage as isize)
}

impl CaptureRule {
    // --- CaptureRule
    // --------------------------------------------------------------

    pub unsafe fn Matches(
        this: *const Self,
        trigger: CaptureTrigger,
        mutator: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        let mut wanted = false;
        for t in rt::values(
            vector_i32::begin_const(&raw const (*this).on).__i_,
            vector_i32::end_const(&raw const (*this).on).__i_,
        ) {
            if t == trigger {
                wanted = true;
                break;
            }
        }
        if !wanted {
            return false;
        }
        if vector_string::empty(&raw const (*this).mutators) {
            return true;
        }
        for m in rt::each(
            vector_string::begin_const(&raw const (*this).mutators).__i_,
            vector_string::end_const(&raw const (*this).mutators).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(mutator, <basic_string<i8>>::to_string_view(m)) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn AddTriggers(
    stage: Stage,
    names: *const vector_string,
    out: *mut CaptureRule,
    error: *mut basic_string<i8>,
) -> bool {
    for name in rt::each(vector_string::begin_const(names).__i_, vector_string::end_const(names).__i_) {
        let mut trigger: CaptureTrigger = 0;
        if !ParseCaptureTrigger(<basic_string<i8>>::to_string_view(name), &raw mut trigger) {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_3.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_4.p(),
                                            c"unknown capture trigger '".as_ptr(),
                                            name,
                                        );
                                        t_4.live()
                                    },
                                    c"' (known: ".as_ptr(),
                                );
                                t_3.live()
                            },
                            {
                                TriggerList(t_5.p());
                                t_5.live()
                            },
                        );
                        t_2.live()
                    },
                    c")".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        if !CaptureTriggerApplies(stage, trigger) {
            {
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_10, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_6.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_7.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_8.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_9.p(),
                                            c"capture trigger '".as_ptr(),
                                            name,
                                        );
                                        t_9.live()
                                    },
                                    c"' does not apply to the ".as_ptr(),
                                );
                                t_8.live()
                            },
                            {
                                <basic_string<i8>>::ctor_string_view_0(
                                    t_10.p(),
                                    StageName(stage),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_10.live()
                            },
                        );
                        t_7.live()
                    },
                    c" stage".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_6.live());
            }
            return false;
        }
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*out).on, trigger);
    }
    true
}

impl CaptureRule {
    /// {"on": [...], "mutators": [...], "max": N}; `stage` is used to check
    /// that the triggers apply. Flag form:
    /// "STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX]".
    pub unsafe fn FromJson(
        stage: Stage,
        value: *const JsonValue,
        out: *mut Self,
        error: *mut basic_string<i8>,
    ) -> bool {
        Self::redline_op_assign_CaptureRule_ref_df57e(out, &mut rt::scoped(Self::new()).0);
        if JsonValue::is_null(value) {
            return true;
        }
        if !JsonValue::is_object(value) {
            <basic_string<i8>>::op_assign_i8_ptr(
                error,
                c"\"capture\" must be {\"on\": [trigger, ...], \"mutators\": [name, ...], \"max\": N}".as_ptr(),
            );
            return false;
        }
        let range_1 = JsonValue::as_object(value);
        let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(range_1);
        let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(range_1);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let key = __Cr_get_T_604_b0417::<basic_string<i8>, JsonValue>(parts);
            let member = __Cr_get_T_604_94f2d::<basic_string<i8>, JsonValue>(parts);
            if op_eq_i8_char_traits_i8_allocator_i8(key, c"on".as_ptr()) {
                let mut names = vector_string::new();
                let _names = rt::guard(&raw mut names);
                if JsonValue::is_string(member) {
                    {
                        rt::temp!(t_1, vector_string);
                        SplitList(t_1.p(), <basic_string<i8>>::to_string_view(JsonValue::as_string(member)));
                        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut names, t_1.live());
                    }
                } else if JsonValue::is_array(member) {
                    let range_2 = JsonValue::as_array(member);
                    for v in
                        rt::each(vector_JsonValue::begin_const(range_2).__i_, vector_JsonValue::end_const(range_2).__i_)
                    {
                        if !JsonValue::is_string(v) {
                            <basic_string<i8>>::op_assign_i8_ptr(
                                error,
                                c"\"capture.on\" must be a list of trigger names".as_ptr(),
                            );
                            return false;
                        }
                        vector_string::__Cr_push_back_string_ref_ccded(&raw mut names, JsonValue::as_string(v));
                    }
                } else {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"\"capture.on\" must be a list of trigger names".as_ptr(),
                    );
                    return false;
                }
                if !AddTriggers(stage, &raw const names, out, error) {
                    return false;
                }
            } else if op_eq_i8_char_traits_i8_allocator_i8(key, c"mutators".as_ptr()) {
                if !JsonValue::is_array(member) {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"\"capture.mutators\" must be a list of mutator names".as_ptr(),
                    );
                    return false;
                }
                let range_3 = JsonValue::as_array(member);
                for v in
                    rt::each(vector_JsonValue::begin_const(range_3).__i_, vector_JsonValue::end_const(range_3).__i_)
                {
                    if !JsonValue::is_string(v) {
                        <basic_string<i8>>::op_assign_i8_ptr(
                            error,
                            c"\"capture.mutators\" must be a list of mutator names".as_ptr(),
                        );
                        return false;
                    }
                    vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*out).mutators, JsonValue::as_string(v));
                }
                // An empty list (no filter) is what the recorded configuration says
                // for every stage; a real filter only makes sense where mutators run.
                if stage != stage::kMutate && !vector_string::empty(&raw const (*out).mutators) {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"\"capture.mutators\" only applies to the mutate stage".as_ptr(),
                    );
                    return false;
                }
            } else if op_eq_i8_char_traits_i8_allocator_i8(key, c"max".as_ptr()) {
                if !JsonValue::is_number(member) || JsonValue::as_number(member) < 0.0 {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"\"capture.max\" must be a non-negative number".as_ptr(),
                    );
                    return false;
                }
                (*out).max = JsonValue::as_int(member) as i32;
            } else {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"unknown key \"".as_ptr(), key);
                            t_3.live()
                        },
                        c"\" in \"capture\" (known: on, mutators, max)".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
                }
                return false;
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn FromFlag(
        text: basic_string_view<i8, char_traits_i8>,
        stage: *mut Stage,
        out: *mut Self,
        error: *mut basic_string<i8>,
    ) -> bool {
        // STAGE:TRIGGERS[:MUTATORS][:MAX]
        let mut parts = vector_string::new();
        let _parts = rt::guard(&raw mut parts);
        let mut start: usize = 0;
        loop {
            let colon = text.find(b':' as i8, start);
            vector_string::emplace_back_string_view_ref_1091(
                &raw mut parts,
                &mut text.__Cr_substr_usize_usize_const_620df(
                    start,
                    if colon == usize::MAX { usize::MAX } else { colon.wrapping_sub(start) },
                ),
            );
            if colon == usize::MAX {
                break;
            }
            start = colon.wrapping_add(1);
        }
        if vector_string::size(&raw const parts) < 2 || vector_string::size(&raw const parts) > 4 {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(
                            t_2.p(),
                            c"--capture expects STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX], got '".as_ptr(),
                            {
                                <basic_string<i8>>::ctor_string_view_0(t_3.p(), text, rt::zeroed!(allocator<i8>));
                                t_3.live()
                            },
                        );
                        t_2.live()
                    },
                    c"'".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        if !ParseStage(<basic_string<i8>>::to_string_view(vector_string::op_index(&raw mut parts, 0)), stage) {
            {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_4.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_5.p(),
                            c"--capture: unknown stage '".as_ptr(),
                            vector_string::op_index(&raw mut parts, 0),
                        );
                        t_5.live()
                    },
                    c"' (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
            }
            return false;
        }
        Self::redline_op_assign_CaptureRule_ref_df57e(out, &mut rt::scoped(Self::new()).0);
        if {
            rt::temp!(t_6, vector_string);
            !AddTriggers(
                *stage,
                {
                    SplitList(t_6.p(), <basic_string<i8>>::to_string_view(vector_string::op_index(&raw mut parts, 1)));
                    t_6.live()
                },
                out,
                error,
            )
        } {
            return false;
        }
        // The optional parts: a mutator list and/or a number, in that order; a
        // part that is all digits is the number.
        let mut i: usize = 2;
        while i < vector_string::size(&raw const parts) {
            let part = vector_string::op_index(&raw mut parts, i) as *const basic_string<i8>;
            let number = !<basic_string<i8>>::__Cr_empty_const_672c8(part)
                && <basic_string<i8>>::find_first_not_of(part, c"0123456789".as_ptr(), 0) == usize::MAX;
            if number {
                (*out).max =
                    strtol(<basic_string<i8>>::__Cr_c_str_const_e0295(part), std::ptr::null_mut::<*mut i8>(), 10)
                        as i32;
            } else if *stage == stage::kMutate {
                {
                    rt::temp!(t_7, vector_string);
                    SplitList(t_7.p(), <basic_string<i8>>::to_string_view(part));
                    vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*out).mutators, t_7.live());
                }
            } else {
                {
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_9.p(),
                                c"--capture: mutator names only apply to the mutate stage ('".as_ptr(),
                                part,
                            );
                            t_9.live()
                        },
                        c"')".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_8.live());
                }
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    pub unsafe fn ToJson(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o = rt::guard(o);
        let mut names = vector_string::new();
        let _names = rt::guard(&raw mut names);
        vector_string::__Cr_reserve_usize_4df19(&raw mut names, vector_i32::size(&raw const (*this).on));
        for t in rt::values(
            vector_i32::begin_const(&raw const (*this).on).__i_,
            vector_i32::end_const(&raw const (*this).on).__i_,
        ) {
            vector_string::emplace_back_string_view_ref_1091(&raw mut names, &mut CaptureTriggerName(t));
        }
        JsonObject::AddArray_vector_string_ref(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"on".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            &raw const names,
        );
        JsonObject::AddArray_vector_string_ref(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"mutators".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).mutators,
        );
        JsonObject::Add_i32(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"max".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            (*this).max,
        );
        JsonObject::ToString(ret, o);
    }
}

impl StageTable {
    // --- StageTable
    // ---------------------------------------------------------------

    /// {"pick": {"invocations": ..., ...}, ...} for the stats event.
    pub unsafe fn ToJson(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o = rt::guard(o);
        for i in 0..kNumStages {
            let s = StageStats::snapshot((&raw const (*this).stats as *const StageStats).offset(i as isize));
            rt::local!(row, JsonObject);
            JsonObject::ctor(row);
            let _row = rt::guard(row);
            JsonObject::Add_usize(
                JsonObject::Add_usize(
                    JsonObject::Add_usize(
                        JsonObject::Add_usize(
                            JsonObject::Add_usize(
                                JsonObject::Add_usize(
                                    row,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"invocations".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    s.invocations,
                                ),
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"executions".as_ptr(),
                                    __size_: 10,
                                    _of: std::marker::PhantomData,
                                },
                                s.executions,
                            ),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"time_us".as_ptr(),
                                __size_: 7,
                                _of: std::marker::PhantomData,
                            },
                            s.time_us,
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"exec_time_us".as_ptr(),
                            __size_: 12,
                            _of: std::marker::PhantomData,
                        },
                        s.exec_time_us,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"timeouts".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    s.timeouts,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"successes".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                s.successes,
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                JsonObject::AddRaw(
                    o,
                    *(kStageNames.p() as *const basic_string_view<i8, char_traits_i8>).offset(i as isize),
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_1.p(), row);
                        t_1.live()
                    }),
                );
            }
        }
        JsonObject::ToString(ret, o);
    }

    /// A table with shares: % of executions, % of time, % of timeouts,
    /// success rate. `enabled` selects the rows (StageOptions::stats).
    pub unsafe fn Format(ret: *mut basic_string<i8>, this: *const Self, enabled: *const bool) {
        rt::local!(rows, [StageStats_Snapshot; kNumStages as usize]);
        let mut total_execs: usize = 0;
        let mut total_time: usize = 0;
        let mut total_timeouts: usize = 0;
        for i in 0..kNumStages {
            *(rows as *mut StageStats_Snapshot).offset(i as isize) =
                StageStats::snapshot((&raw const (*this).stats as *const StageStats).offset(i as isize));
            total_execs = total_execs.wrapping_add((*(rows as *mut StageStats_Snapshot).offset(i as isize)).executions);
            total_time = total_time.wrapping_add((*(rows as *mut StageStats_Snapshot).offset(i as isize)).time_us);
            total_timeouts =
                total_timeouts.wrapping_add((*(rows as *mut StageStats_Snapshot).offset(i as isize)).timeouts);
        }
        let share = StageTable_Format_Lambda { _empty: 0 };
        <basic_string<i8>>::ctor_0(ret, c"stages\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _out = rt::guard(ret);
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(
                t_1.p(),
                c"  %-9s %12s %12s %7s %10s %7s %9s %7s %9s\n".as_ptr(),
                rt::va!(
                    c"stage".as_ptr(),
                    c"invoked".as_ptr(),
                    c"execs".as_ptr(),
                    c"execs%".as_ptr(),
                    c"time s".as_ptr(),
                    c"time%".as_ptr(),
                    c"timeouts".as_ptr(),
                    c"tmo%".as_ptr(),
                    c"success%".as_ptr()
                ),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
        }
        for i in 0..kNumStages {
            if !*enabled.offset(i as isize) {
                continue;
            }
            let s = (rows as *mut StageStats_Snapshot).offset(i as isize) as *const StageStats_Snapshot;
            {
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(
                    t_2.p(),
                    c"  %-9.*s %12llu %12llu %6.1f%% %10.1f %6.1f%% %9llu %6.1f%% %8.1f%%\n".as_ptr(),
                    rt::va!(
                        (*(kStageNames.p() as *const basic_string_view<i8, char_traits_i8>).offset(i as isize)).size()
                            as i32,
                        (*(kStageNames.p() as *const basic_string_view<i8, char_traits_i8>).offset(i as isize)).data(),
                        (*s).invocations as u64,
                        (*s).executions as u64,
                        StageTable_Format_Lambda::call(&raw const share, (*s).executions, total_execs),
                        (*s).time_us as f64 / 1e6,
                        StageTable_Format_Lambda::call(&raw const share, (*s).time_us, total_time),
                        (*s).timeouts as u64,
                        StageTable_Format_Lambda::call(&raw const share, (*s).timeouts, total_timeouts),
                        StageTable_Format_Lambda::call(&raw const share, (*s).successes, (*s).invocations)
                    ),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_2.live());
            }
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageTable_Format_Lambda {
    pub _empty: u8,
}

impl StageTable_Format_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, part: usize, total: usize) -> f64 {
        if total == 0 { 0.0 } else { 100.0 * part as f64 / total as f64 }
    }
}

// The stages of a worker's loop, as an assembly line:
//
//   pick -> prefix -> mutate -> check -> minimize -> publish
//
//   pick      a corpus program is chosen (selection.seeds)
//   prefix    fresh value declarations are put in front of it
//   mutate    a mutator is chosen (selection.mutators) and applied, the
//             result is syntax-checked and executed; repeated along a chain
//   check     a result with new edges is re-executed until its edges are
//             known to be deterministic
//   minimize  the surviving program is reduced against those edges
//   publish   it is added to the corpus and saved
//
// Every stage has the same three knobs next to its own parameters
// (StageOptions): `log` (one JSONL event per occurrence), `capture` (save
// the programs that went through the stage when a trigger fires) and
// `stats` (a row in the stages table). The parameters themselves live in
// FuzzConfig; the "stages" block of the configuration groups them by stage.
//
// StageStats are the per-stage counters a session keeps, reported in the
// `stats` event and in the periodic tables as shares of executions, time
// and timeouts.

pub type Stage = i32;
pub mod stage {
    pub const kPick: i32 = 0;
    pub const kPrefix: i32 = 1;
    pub const kMutate: i32 = 2;
    pub const kCheck: i32 = 3;
    pub const kMinimize: i32 = 4;
    pub const kPublish: i32 = 5;
}

pub const kNumStages: i32 = 6;

/// What can trigger a capture. Not every trigger applies to every stage:
///   mutate    timeout, crash, failed, invalid, noop, interesting
///   check     flaky (edges lost), timeout
///   minimize  rejected (result failed verification), timeout
///   prefix    noop
/// An inapplicable trigger is a configuration error.
pub type CaptureTrigger = i32;
pub mod capture_trigger {
    pub const kTimeout: i32 = 0;
    pub const kCrash: i32 = 1;
    pub const kFailed: i32 = 2;
    pub const kInvalid: i32 = 3;
    pub const kNoop: i32 = 4;
    pub const kInteresting: i32 = 5;
    pub const kFlaky: i32 = 6;
    pub const kRejected: i32 = 7;
}

/// "Save the programs of this stage when one of `on` happens" (for the
/// mutate stage optionally only for the listed mutators), at most `max`
/// times per session. Written to OUT/captures/<stage>/.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureRule {
    pub on: vector_i32,
    /// empty: any
    pub mutators: vector_string,
    pub max: i32,
}

impl rt::Destroy for CaptureRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureRule) { CaptureRule::dtor(this) }
}

impl CaptureRule {
    #[inline]
    pub unsafe fn new() -> Self { Self { on: vector_i32::new(), mutators: vector_string::new(), max: 50 } }

    #[inline]
    pub unsafe fn new_CaptureRule_ref(p1: *mut Self) -> Self {
        Self {
            on: vector_i32::__Cr_new_T_8c437(&raw mut (*p1).on),
            mutators: vector_string::__Cr_new_T_8c437(&raw mut (*p1).mutators),
            max: (*p1).max,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).on, &raw const (*p1).on);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).mutators, &raw const (*p1).mutators);
        (*this).max = (*p1).max;
    }

    #[inline]
    pub unsafe fn redline_op_assign_CaptureRule_ref_bc8e1(this: *mut Self, p1: *const Self) -> *mut Self {
        vector_i32::__Cr_op_assign_T_d372b(&raw mut (*this).on, &raw const (*p1).on);
        vector_string::__Cr_op_assign_vector_string_ref_aa8bf(&raw mut (*this).mutators, &raw const (*p1).mutators);
        (*this).max = (*p1).max;
        this
    }

    #[inline]
    pub unsafe fn redline_op_assign_CaptureRule_ref_df57e(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_i32::__Cr_op_assign_T_3184f(&raw mut (*this).on, &raw mut (*p1).on);
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).mutators, &raw mut (*p1).mutators);
        (*this).max = (*p1).max;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).mutators);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).on);
    }

    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { !vector_i32::empty(&raw const (*this).on) }
}

/// The three knobs every stage has.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageOptions {
    /// "log": "events" -> one JSONL event per occurrence
    pub events: bool,
    pub capture: CaptureRule,
    /// a row in the stages table
    pub stats: bool,
}

impl rt::Destroy for StageOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut StageOptions) { StageOptions::dtor(this) }
}

impl StageOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { events: false, capture: CaptureRule::new(), stats: true } }

    #[inline]
    pub unsafe fn new_StageOptions_ref(p1: *mut Self) -> Self {
        Self {
            events: (*p1).events,
            capture: CaptureRule::new_CaptureRule_ref(&raw mut (*p1).capture),
            stats: (*p1).stats,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).events = (*p1).events;
        CaptureRule::ctor(&raw mut (*this).capture, &raw const (*p1).capture);
        (*this).stats = (*p1).stats;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CaptureRule::dtor(&raw mut (*this).capture); }
}

/// Per-stage counters. `successes` means: pick/prefix/publish - completed;
/// mutate - executed results with new edges; check - candidates whose edges
/// survived; minimize - accepted reductions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageStats {
    /// times the stage ran
    pub invocations: atomic_usize,
    /// target executions it caused
    pub executions: atomic_usize,
    /// wall time inside the stage (all workers)
    pub time_us: atomic_usize,
    /// ... of which target execution time
    pub exec_time_us: atomic_usize,
    /// executions that timed out
    pub timeouts: atomic_usize,
    pub successes: atomic_usize,
}

impl StageStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: atomic_usize::__Cr_new_T_c444d(0),
            executions: atomic_usize::__Cr_new_T_c444d(0),
            time_us: atomic_usize::__Cr_new_T_c444d(0),
            exec_time_us: atomic_usize::__Cr_new_T_c444d(0),
            timeouts: atomic_usize::__Cr_new_T_c444d(0),
            successes: atomic_usize::__Cr_new_T_c444d(0),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageStats_Snapshot {
    pub invocations: usize,
    pub executions: usize,
    pub time_us: usize,
    pub exec_time_us: usize,
    pub timeouts: usize,
    pub successes: usize,
}

impl StageStats {
    #[inline]
    pub unsafe fn snapshot(this: *const Self) -> StageStats_Snapshot {
        StageStats_Snapshot {
            invocations: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).invocations.base.base,
                memory_order_seq_cst,
            ),
            executions: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).executions.base.base,
                memory_order_seq_cst,
            ),
            time_us: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).time_us.base.base,
                memory_order_seq_cst,
            ),
            exec_time_us: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).exec_time_us.base.base,
                memory_order_seq_cst,
            ),
            timeouts: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).timeouts.base.base,
                memory_order_seq_cst,
            ),
            successes: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).successes.base.base,
                memory_order_seq_cst,
            ),
        }
    }
}

/// All stages of one session.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageTable {
    pub stats: [StageStats; kNumStages as usize],
}

impl StageTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).stats as *mut StageStats, rt::len(&raw const (*this).stats), |e_1| {
            *e_1 = StageStats::new()
        });
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, stage: Stage) -> *mut StageStats {
        (&raw mut (*this).stats as *mut StageStats).offset(stage as isize)
    }
}
