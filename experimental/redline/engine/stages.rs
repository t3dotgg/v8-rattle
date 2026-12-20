// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/stages.cc, experimental/redline/engine/stages.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_pair_string_JsonValue_ptr, op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    get_0_string_JsonValue, get_1_string_JsonValue, pair_string_JsonValue,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_CaptureTrigger, vector_JsonValue, vector_pair_string_JsonValue,
};
use crate::imports::strtol;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};

pub static kStageNames: rt::Const<[string_view; 6]> = rt::Const::new([
    string_view { __data_: c"pick".as_ptr(), __size_: 4 },
    string_view { __data_: c"prefix".as_ptr(), __size_: 6 },
    string_view { __data_: c"mutate".as_ptr(), __size_: 6 },
    string_view { __data_: c"check".as_ptr(), __size_: 5 },
    string_view { __data_: c"minimize".as_ptr(), __size_: 8 },
    string_view { __data_: c"publish".as_ptr(), __size_: 7 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerInfo {
    pub trigger: CaptureTrigger,
    pub name: string_view,
    pub stages: [bool; 6],
}

pub static kTriggers: rt::Const<[TriggerInfo; 8]> = rt::Const::new([
    TriggerInfo {
        trigger: capture_trigger::kTimeout,
        name: string_view { __data_: c"timeout".as_ptr(), __size_: 7 },
        stages: [false, false, true, true, true, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kCrash,
        name: string_view { __data_: c"crash".as_ptr(), __size_: 5 },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kFailed,
        name: string_view { __data_: c"failed".as_ptr(), __size_: 6 },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kInvalid,
        name: string_view { __data_: c"invalid".as_ptr(), __size_: 7 },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kNoop,
        name: string_view { __data_: c"noop".as_ptr(), __size_: 4 },
        stages: [false, true, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kInteresting,
        name: string_view { __data_: c"interesting".as_ptr(), __size_: 11 },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kFlaky,
        name: string_view { __data_: c"flaky".as_ptr(), __size_: 5 },
        stages: [false, false, false, true, false, false],
    },
    TriggerInfo {
        trigger: capture_trigger::kRejected,
        name: string_view { __data_: c"rejected".as_ptr(), __size_: 8 },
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

pub unsafe fn SplitList(ret: *mut vector_string, text: string_view) {
    *ret = vector_string::__Cr_new_5aa64();
    let _out = rt::guard(ret);
    let mut start: usize = 0;
    while start <= text.__Cr_size_const_ed89c() {
        let mut comma: usize = text.find(b',' as i8, start);
        if comma == usize::MAX {
            comma = text.__Cr_size_const_ed89c();
        }
        if comma > start {
            vector_string::__Cr_emplace_back_string_view_string_view_ref_1084_3ee9c(
                ret,
                &mut text.__Cr_substr_usize_usize_const_620df(start, comma.wrapping_sub(start)),
            );
        }
        start = comma.wrapping_add(1);
    }
    _out.forget();
}

pub unsafe fn TriggerList(ret: *mut string) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    for t in rt::each_in(kTriggers.p()) {
        if !string::empty(ret) {
            string::op_add_assign_i8_ptr(ret, c", ".as_ptr());
        }
        string::op_add_assign_string_view_0(ret, (*t).name);
    }
    _out.forget();
}

pub unsafe fn StageName(stage: Stage) -> string_view { *(kStageNames.p() as *const string_view).offset(stage as isize) }

pub unsafe fn ParseStage(name: string_view, out: *mut Stage) -> bool {
    for i in 0..kNumStages {
        if op_eq_i8_char_traits_i8_1(*(kStageNames.p() as *const string_view).offset(i as isize), name) {
            *out = i;
            return true;
        }
    }
    false
}

pub unsafe fn CaptureTriggerName(trigger: CaptureTrigger) -> string_view { (*Info(trigger)).name }

pub unsafe fn ParseCaptureTrigger(name: string_view, out: *mut CaptureTrigger) -> bool {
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
    pub unsafe fn Matches(this: *const Self, trigger: CaptureTrigger, mutator: string_view) -> bool {
        let mut wanted: bool = false;
        for t in rt::values(
            vector_CaptureTrigger::begin(&raw const (*this).on).__i_,
            vector_CaptureTrigger::end_const(&raw const (*this).on).__i_,
        ) {
            if t == trigger {
                wanted = true;
                break;
            }
        }
        if !wanted {
            return false;
        }
        if vector_string::__Cr_empty_const_18faa(&raw const (*this).mutators) {
            return true;
        }
        for m in rt::each(
            vector_string::__Cr_begin_const_912fb(&raw const (*this).mutators).__i_,
            vector_string::__Cr_end_const_a4519(&raw const (*this).mutators).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(mutator, string::to_string_view(m)) {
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
    error: *mut string,
) -> bool {
    for name in
        rt::each(vector_string::__Cr_begin_const_912fb(names).__i_, vector_string::__Cr_end_const_a4519(names).__i_)
    {
        let mut trigger: CaptureTrigger = 0;
        if !ParseCaptureTrigger(string::to_string_view(name), &raw mut trigger) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_5, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
            };
            return false;
        }
        if !CaptureTriggerApplies(stage, trigger) {
            {
                rt::temp!(t_9, string);
                rt::temp!(t_8, string);
                rt::temp!(t_10, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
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
                                string::ctor_string_view_0(t_10.p(), StageName(stage), rt::zeroed!(allocator_i8));
                                t_10.live()
                            },
                        );
                        t_7.live()
                    },
                    c" stage".as_ptr(),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_6.live())
            };
            return false;
        }
        vector_CaptureTrigger::push_back(&raw mut (*out).on, &raw const trigger);
    }
    true
}

impl CaptureRule {
    // static
    pub unsafe fn FromJson(stage: Stage, value: *const JsonValue, out: *mut Self, error: *mut string) -> bool {
        Self::redline_op_assign_CaptureRule_ref_df57e(out, &mut rt::scoped(Self::new()).0);
        if JsonValue::is_null(value) {
            return true;
        }
        if !JsonValue::is_object(value) {
            string::op_assign_i8_ptr(
                error,
                c"\"capture\" must be {\"on\": [trigger, ...], \"mutators\": [name, ...], \"max\": N}".as_ptr(),
            );
            return false;
        }
        let range_1: *const vector_pair_string_JsonValue = JsonValue::as_object(value);
        let mut begin_1 = vector_pair_string_JsonValue::begin(range_1);
        let end_1 = vector_pair_string_JsonValue::end_const(range_1);
        while !op_eq___wrap_iter_const_pair_string_JsonValue_ptr_ref(begin_1, end_1) {
            let parts: *const pair_string_JsonValue = begin_1.op_deref();
            let key: *const string = get_0_string_JsonValue(parts);
            let member: *const JsonValue = get_1_string_JsonValue(parts);
            if op_eq_i8_char_traits_i8_allocator_i8(key, c"on".as_ptr()) {
                let mut names = vector_string::__Cr_new_5aa64();
                let _names = rt::guard(&raw mut names);
                if JsonValue::is_string(member) {
                    {
                        rt::temp!(t_1, vector_string);
                        SplitList(t_1.p(), string::to_string_view(JsonValue::as_string(member)));
                        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut names, t_1.live())
                    };
                } else if JsonValue::is_array(member) {
                    let range_2: *const vector_JsonValue = JsonValue::as_array(member);
                    for v in rt::each(vector_JsonValue::begin(range_2).__i_, vector_JsonValue::end_const(range_2).__i_)
                    {
                        if !JsonValue::is_string(v) {
                            string::op_assign_i8_ptr(error, c"\"capture.on\" must be a list of trigger names".as_ptr());
                            return false;
                        }
                        vector_string::__Cr_push_back_string_ref_ccded(&raw mut names, JsonValue::as_string(v));
                    }
                } else {
                    string::op_assign_i8_ptr(error, c"\"capture.on\" must be a list of trigger names".as_ptr());
                    return false;
                }
                if !AddTriggers(stage, &raw const names, out, error) {
                    return false;
                }
            } else if op_eq_i8_char_traits_i8_allocator_i8(key, c"mutators".as_ptr()) {
                if !JsonValue::is_array(member) {
                    string::op_assign_i8_ptr(error, c"\"capture.mutators\" must be a list of mutator names".as_ptr());
                    return false;
                }
                let range_3: *const vector_JsonValue = JsonValue::as_array(member);
                for v in rt::each(vector_JsonValue::begin(range_3).__i_, vector_JsonValue::end_const(range_3).__i_) {
                    if !JsonValue::is_string(v) {
                        string::op_assign_i8_ptr(
                            error,
                            c"\"capture.mutators\" must be a list of mutator names".as_ptr(),
                        );
                        return false;
                    }
                    vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*out).mutators, JsonValue::as_string(v));
                }
                // An empty list (no filter) is what the recorded configuration says
                // for every stage; a real filter only makes sense where mutators run.
                if stage != stage::kMutate && !vector_string::__Cr_empty_const_18faa(&raw const (*out).mutators) {
                    string::op_assign_i8_ptr(error, c"\"capture.mutators\" only applies to the mutate stage".as_ptr());
                    return false;
                }
            } else if op_eq_i8_char_traits_i8_allocator_i8(key, c"max".as_ptr()) {
                if !JsonValue::is_number(member) || JsonValue::as_number(member) < 0.0 {
                    string::op_assign_i8_ptr(error, c"\"capture.max\" must be a non-negative number".as_ptr());
                    return false;
                }
                (*out).max = JsonValue::as_int(member) as i32;
            } else {
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"unknown key \"".as_ptr(), key);
                            t_3.live()
                        },
                        c"\" in \"capture\" (known: on, mutators, max)".as_ptr(),
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_2.live())
                };
                return false;
            }
            __wrap_iter_const_pair_string_JsonValue_ptr::op_inc(&raw mut begin_1);
        }
        true
    }

    // static
    pub unsafe fn FromFlag(text: string_view, stage: *mut Stage, out: *mut Self, error: *mut string) -> bool {
        // STAGE:TRIGGERS[:MUTATORS][:MAX]
        let mut parts = vector_string::__Cr_new_5aa64();
        let _parts = rt::guard(&raw mut parts);
        let mut start: usize = 0;
        loop {
            let colon: usize = text.find(b':' as i8, start);
            vector_string::__Cr_emplace_back_string_view_string_view_ref_1084_3ee9c(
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
        if vector_string::__Cr_size_const_b1cb9(&raw const parts) < 2
            || vector_string::__Cr_size_const_b1cb9(&raw const parts) > 4
        {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(
                            t_2.p(),
                            c"--capture expects STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX], got '".as_ptr(),
                            {
                                string::ctor_string_view_0(t_3.p(), text, rt::zeroed!(allocator_i8));
                                t_3.live()
                            },
                        );
                        t_2.live()
                    },
                    c"'".as_ptr(),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
            };
            return false;
        }
        if !ParseStage(string::to_string_view(vector_string::__Cr_op_index_usize_63c67(&raw mut parts, 0)), stage) {
            {
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_4.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_5.p(),
                            c"--capture: unknown stage '".as_ptr(),
                            vector_string::__Cr_op_index_usize_63c67(&raw mut parts, 0),
                        );
                        t_5.live()
                    },
                    c"' (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_4.live())
            };
            return false;
        }
        Self::redline_op_assign_CaptureRule_ref_df57e(out, &mut rt::scoped(Self::new()).0);
        if {
            rt::temp!(t_6, vector_string);
            !AddTriggers(
                *stage,
                {
                    SplitList(
                        t_6.p(),
                        string::to_string_view(vector_string::__Cr_op_index_usize_63c67(&raw mut parts, 1)),
                    );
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
        while i < vector_string::__Cr_size_const_b1cb9(&raw const parts) {
            let part: *const string = vector_string::__Cr_op_index_usize_63c67(&raw mut parts, i);
            let number: bool =
                !string::empty(part) && string::find_first_not_of(part, c"0123456789".as_ptr(), 0) == usize::MAX;
            if number {
                (*out).max = strtol(string::c_str(part), std::ptr::null_mut::<*mut i8>(), 10) as i32;
            } else if *stage == stage::kMutate {
                {
                    rt::temp!(t_7, vector_string);
                    SplitList(t_7.p(), string::to_string_view(part));
                    vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*out).mutators, t_7.live())
                };
            } else {
                {
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, string);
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
                    string::__Cr_op_assign_string_ref_7549b(error, t_8.live())
                };
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    pub unsafe fn ToJson(ret: *mut string, this: *const Self) {
        let mut o = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut o);
        let _o = rt::guard(&raw mut o);
        let mut names = vector_string::__Cr_new_5aa64();
        let _names = rt::guard(&raw mut names);
        vector_string::__Cr_reserve_usize_5c159(&raw mut names, vector_CaptureTrigger::size(&raw const (*this).on));
        for t in rt::values(
            vector_CaptureTrigger::begin(&raw const (*this).on).__i_,
            vector_CaptureTrigger::end_const(&raw const (*this).on).__i_,
        ) {
            vector_string::__Cr_emplace_back_string_view_string_view_ref_1084_3ee9c(
                &raw mut names,
                &mut CaptureTriggerName(t),
            );
        }
        JsonObject::AddArray_vector_string_ref(
            &raw mut o,
            string_view { __data_: c"on".as_ptr(), __size_: 2 },
            &raw const names,
        );
        JsonObject::AddArray_vector_string_ref(
            &raw mut o,
            string_view { __data_: c"mutators".as_ptr(), __size_: 8 },
            &raw const (*this).mutators,
        );
        JsonObject::Add_i32(&raw mut o, string_view { __data_: c"max".as_ptr(), __size_: 3 }, (*this).max);
        JsonObject::ToString(ret, &raw const o);
    }
}

impl StageTable {
    pub unsafe fn ToJson(ret: *mut string, this: *const Self) {
        let mut o = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut o);
        let _o = rt::guard(&raw mut o);
        for i in 0..kNumStages {
            let s = StageStats::snapshot((&raw const (*this).stats as *const StageStats).offset(i as isize));
            let mut row = rt::room!(JsonObject);
            JsonObject::ctor(&raw mut row);
            let _row = rt::guard(&raw mut row);
            JsonObject::Add_usize(
                JsonObject::Add_usize(
                    JsonObject::Add_usize(
                        JsonObject::Add_usize(
                            JsonObject::Add_usize(
                                JsonObject::Add_usize(
                                    &raw mut row,
                                    string_view { __data_: c"invocations".as_ptr(), __size_: 11 },
                                    s.invocations,
                                ),
                                string_view { __data_: c"executions".as_ptr(), __size_: 10 },
                                s.executions,
                            ),
                            string_view { __data_: c"time_us".as_ptr(), __size_: 7 },
                            s.time_us,
                        ),
                        string_view { __data_: c"exec_time_us".as_ptr(), __size_: 12 },
                        s.exec_time_us,
                    ),
                    string_view { __data_: c"timeouts".as_ptr(), __size_: 8 },
                    s.timeouts,
                ),
                string_view { __data_: c"successes".as_ptr(), __size_: 9 },
                s.successes,
            );
            {
                rt::temp!(t_1, string);
                JsonObject::AddRaw(
                    &raw mut o,
                    *(kStageNames.p() as *const string_view).offset(i as isize),
                    string::to_string_view({
                        JsonObject::ToString(t_1.p(), &raw const row);
                        t_1.live()
                    }),
                )
            };
        }
        JsonObject::ToString(ret, &raw const o);
    }

    pub unsafe fn Format(ret: *mut string, this: *const Self, enabled: *const bool) {
        rt::large!(rows, [StageStats_Snapshot; 6]);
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
        string::ctor_0(ret, c"stages\n".as_ptr(), rt::zeroed!(allocator_i8));
        let _out = rt::guard(ret);
        {
            rt::temp!(t_1, string);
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
            string::op_add_assign_string_ref(ret, t_1.live())
        };
        for i in 0..kNumStages {
            if !*enabled.offset(i as isize) {
                continue;
            }
            let s: *const StageStats_Snapshot = (rows as *mut StageStats_Snapshot).offset(i as isize);
            {
                rt::temp!(t_2, string);
                StringPrintf(
                    t_2.p(),
                    c"  %-9.*s %12llu %12llu %6.1f%% %10.1f %6.1f%% %9llu %6.1f%% %8.1f%%\n".as_ptr(),
                    rt::va!(
                        (*(kStageNames.p() as *const string_view).offset(i as isize)).__Cr_size_const_ed89c() as i32,
                        (*(kStageNames.p() as *const string_view).offset(i as isize)).__Cr_data_const_6cc5d(),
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
                string::op_add_assign_string_ref(ret, t_2.live())
            };
        }
        _out.forget();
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

// What can trigger a capture. Not every trigger applies to every stage:
//   mutate    timeout, crash, failed, invalid, noop, interesting
//   check     flaky (edges lost), timeout
//   minimize  rejected (result failed verification), timeout
//   prefix    noop
// An inapplicable trigger is a configuration error.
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

// "Save the programs of this stage when one of `on` happens" (for the
// mutate stage optionally only for the listed mutators), at most `max`
// times per session. Written to OUT/captures/<stage>/.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureRule {
    pub on: vector_CaptureTrigger,
    pub mutators: vector_string,
    pub max: i32,
}

impl rt::Destroy for CaptureRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureRule) { CaptureRule::dtor(this) }
}

impl CaptureRule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { on: vector_CaptureTrigger::new(), mutators: vector_string::__Cr_new_5aa64(), max: 50 }
    }

    #[inline]
    pub unsafe fn new_CaptureRule_ref(p1: *mut Self) -> Self {
        Self {
            on: vector_CaptureTrigger::new_vector_CaptureTrigger_ref(&raw mut (*p1).on),
            mutators: vector_string::__Cr_new_vector_string_ref_d24a5(&raw mut (*p1).mutators),
            max: (*p1).max,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_CaptureTrigger::ctor(&raw mut (*this).on, &raw const (*p1).on);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).mutators, &raw const (*p1).mutators);
        (*this).max = (*p1).max;
    }

    #[inline]
    pub unsafe fn redline_op_assign_CaptureRule_ref_bc8e1(this: *mut Self, p1: *const Self) -> *mut Self {
        vector_CaptureTrigger::__Cr_op_assign_vector_CaptureTrigger_ref_f8307(&raw mut (*this).on, &raw const (*p1).on);
        vector_string::__Cr_op_assign_vector_string_ref_aa8bf(&raw mut (*this).mutators, &raw const (*p1).mutators);
        (*this).max = (*p1).max;
        this
    }

    #[inline]
    pub unsafe fn redline_op_assign_CaptureRule_ref_df57e(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_CaptureTrigger::__Cr_op_assign_vector_CaptureTrigger_ref_caa15(&raw mut (*this).on, &raw mut (*p1).on);
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).mutators, &raw mut (*p1).mutators);
        (*this).max = (*p1).max;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).mutators);
        vector_CaptureTrigger::dtor(&raw mut (*this).on);
    }

    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { !vector_CaptureTrigger::empty(&raw const (*this).on) }
}

// The three knobs every stage has.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageOptions {
    pub events: bool,
    pub capture: CaptureRule,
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

// Per-stage counters. `successes` means: pick/prefix/publish - completed;
// mutate - executed results with new edges; check - candidates whose edges
// survived; minimize - accepted reductions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageStats {
    pub invocations: atomic_usize,
    pub executions: atomic_usize,
    pub time_us: atomic_usize,
    pub exec_time_us: atomic_usize,
    pub timeouts: atomic_usize,
    pub successes: atomic_usize,
}

impl StageStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: atomic_usize::new_usize(0),
            executions: atomic_usize::new_usize(0),
            time_us: atomic_usize::new_usize(0),
            exec_time_us: atomic_usize::new_usize(0),
            timeouts: atomic_usize::new_usize(0),
            successes: atomic_usize::new_usize(0),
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
            invocations: __atomic_base_usize_0::load(&raw const (*this).invocations.base.base, memory_order_seq_cst),
            executions: __atomic_base_usize_0::load(&raw const (*this).executions.base.base, memory_order_seq_cst),
            time_us: __atomic_base_usize_0::load(&raw const (*this).time_us.base.base, memory_order_seq_cst),
            exec_time_us: __atomic_base_usize_0::load(&raw const (*this).exec_time_us.base.base, memory_order_seq_cst),
            timeouts: __atomic_base_usize_0::load(&raw const (*this).timeouts.base.base, memory_order_seq_cst),
            successes: __atomic_base_usize_0::load(&raw const (*this).successes.base.base, memory_order_seq_cst),
        }
    }
}

// All stages of one session.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageTable {
    pub stats: [StageStats; 6],
}

impl StageTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).stats as *mut StageStats, 6usize, |e_1| *e_1 = StageStats::new());
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, stage: Stage) -> *mut StageStats {
        (&raw mut (*this).stats as *mut StageStats).offset(stage as isize)
    }
}
