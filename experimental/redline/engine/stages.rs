// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/stages.cc, experimental/redline/engine/stages.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::string_printf;
use crate::imports::strtol;
use crate::lib::atomic::{AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_SEQ_CST};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str, add_str_move, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringBasicStringJsonValue;
use crate::lib::vector::{VectorCaptureTrigger, VectorJsonValue, VectorStringAllocator, VectorStringPairAllocatorJsonValue};

impl Stage {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn stage(number: i32) -> Self {
        if !matches!(number, 0..=5) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Pick,
    Prefix,
    Mutate,
    Check,
    Minimize,
    Publish,
}

pub const NUM_STAGES: i32 = 6;

/// What can trigger a capture. Not every trigger applies to every stage:
///   mutate    timeout, crash, failed, invalid, noop, interesting
///   check     flaky (edges lost), timeout
///   minimize  rejected (result failed verification), timeout
///   prefix    noop
/// An inapplicable trigger is a configuration error.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CaptureTrigger {
    Timeout,
    Crash,
    Failed,
    Invalid,
    Noop,
    Interesting,
    Flaky,
    Rejected,
}

/// "Save the programs of this stage when one of `on` happens" (for the
/// mutate stage optionally only for the listed mutators), at most `max`
/// times per session. Written to OUT/captures/<stage>/.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureRule {
    pub on: VectorCaptureTrigger,
    /// empty: any
    pub mutators: VectorStringAllocator,
    pub max: i32,
}

impl CaptureRule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { on: VectorCaptureTrigger::new(), mutators: VectorStringAllocator::new(), max: 50 }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            on: VectorCaptureTrigger::new_move(&raw mut (*p1).on),
            mutators: VectorStringAllocator::new_move(&raw mut (*p1).mutators),
            max: (*p1).max,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorCaptureTrigger::construct_copy(&raw mut (*this).on, &raw const (*p1).on);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).mutators, &raw const (*p1).mutators);
        (*this).max = (*p1).max;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        VectorCaptureTrigger::assign_x(&raw mut (*this).on, &raw const (*p1).on);
        VectorStringAllocator::assign_x_string_basic_string(&raw mut (*this).mutators, &raw const (*p1).mutators);
        (*this).max = (*p1).max;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorCaptureTrigger::assign_move(&raw mut (*this).on, &raw mut (*p1).on);
        VectorStringAllocator::assign_move_move(&raw mut (*this).mutators, &raw mut (*p1).mutators);
        (*this).max = (*p1).max;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringAllocator::destroy_2(&raw mut (*this).mutators);
        VectorCaptureTrigger::destroy(&raw mut (*this).on);
    }

    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { !VectorCaptureTrigger::empty(&raw const (*this).on) }
}

impl rt::Destroy for CaptureRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureRule) { CaptureRule::destroy(this) }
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

impl StageOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { events: false, capture: CaptureRule::new(), stats: true } }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { events: (*p1).events, capture: CaptureRule::new_move(&raw mut (*p1).capture), stats: (*p1).stats }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).events = (*p1).events;
        CaptureRule::construct_copy(&raw mut (*this).capture, &raw const (*p1).capture);
        (*this).stats = (*p1).stats;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CaptureRule::destroy(&raw mut (*this).capture); }
}

impl rt::Destroy for StageOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut StageOptions) { StageOptions::destroy(this) }
}

/// Per-stage counters. `successes` means: pick/prefix/publish - completed;
/// mutate - executed results with new edges; check - candidates whose edges
/// survived; minimize - accepted reductions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageStats {
    /// times the stage ran
    pub invocations: AtomicUsize,
    /// target executions it caused
    pub executions: AtomicUsize,
    /// wall time inside the stage (all workers)
    pub time_us: AtomicUsize,
    /// ... of which target execution time
    pub exec_time_us: AtomicUsize,
    /// executions that timed out
    pub timeouts: AtomicUsize,
    pub successes: AtomicUsize,
}

impl StageStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: AtomicUsize::from_d(0),
            executions: AtomicUsize::from_d(0),
            time_us: AtomicUsize::from_d(0),
            exec_time_us: AtomicUsize::from_d(0),
            timeouts: AtomicUsize::from_d(0),
            successes: AtomicUsize::from_d(0),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageStatsSnapshot {
    pub invocations: usize,
    pub executions: usize,
    pub time_us: usize,
    pub exec_time_us: usize,
    pub timeouts: usize,
    pub successes: usize,
}

impl StageStats {
    #[inline]
    pub unsafe fn snapshot(this: *const Self) -> StageStatsSnapshot {
        StageStatsSnapshot {
            invocations: AtomicBaseUsize::load(&raw const (*this).invocations.base.base, MEMORY_ORDER_SEQ_CST),
            executions: AtomicBaseUsize::load(&raw const (*this).executions.base.base, MEMORY_ORDER_SEQ_CST),
            time_us: AtomicBaseUsize::load(&raw const (*this).time_us.base.base, MEMORY_ORDER_SEQ_CST),
            exec_time_us: AtomicBaseUsize::load(&raw const (*this).exec_time_us.base.base, MEMORY_ORDER_SEQ_CST),
            timeouts: AtomicBaseUsize::load(&raw const (*this).timeouts.base.base, MEMORY_ORDER_SEQ_CST),
            successes: AtomicBaseUsize::load(&raw const (*this).successes.base.base, MEMORY_ORDER_SEQ_CST),
        }
    }
}

/// All stages of one session.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageTable {
    pub stats: [StageStats; NUM_STAGES as usize],
}

impl StageTable {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(&raw mut (*this).stats as *mut StageStats, rt::len(&raw const (*this).stats), |e_1| {
            *e_1 = StageStats::new()
        });
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, stage: Stage) -> *mut StageStats {
        (&raw mut (*this).stats as *mut StageStats).offset(stage as isize)
    }
}

pub static STAGE_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 6]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"pick".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"prefix".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"mutate".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"check".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"minimize".as_ptr(), __size: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"publish".as_ptr(), __size: 7, _of: std::marker::PhantomData },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerInfo {
    pub trigger: CaptureTrigger,
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// pick, prefix, mutate, check, minimize, publish
    pub stages: [bool; NUM_STAGES as usize],
}

pub static TRIGGERS: rt::Const<[TriggerInfo; 8]> = rt::Const::new([
    TriggerInfo {
        trigger: CaptureTrigger::Timeout,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"timeout".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, true, true, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Crash,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"crash".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Failed,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"failed".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Invalid,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"invalid".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Noop,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"noop".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        stages: [false, true, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Interesting,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"interesting".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Flaky,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"flaky".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, false, true, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Rejected,
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"rejected".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        stages: [false, false, false, false, true, false],
    },
]);

pub unsafe fn info(trigger: CaptureTrigger) -> *const TriggerInfo {
    for t in rt::each_in(TRIGGERS.p()) {
        if (*t).trigger == trigger {
            return t;
        }
    }
    &raw const (*TRIGGERS.p())[0]
}

pub unsafe fn split_list(ret: *mut VectorStringAllocator, text: basic_string_view<i8, CharTraitsI8>) {
    *ret = VectorStringAllocator::new();
    let _out = rt::guard(ret);
    let mut start: usize = 0;
    while start <= text.size() {
        let mut comma = text.find_i8(b',' as i8, start);
        if comma == usize::MAX {
            comma = text.size();
        }
        if comma > start {
            VectorStringAllocator::emplace_back_18::<basic_string_view<i8, CharTraitsI8>>(
                ret,
                &mut text.substr_i8(start, comma.wrapping_sub(start)),
            );
        }
        start = comma.wrapping_add(1);
    }
    core::mem::forget(_out);
}

pub unsafe fn trigger_list(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    for t in rt::each_in(TRIGGERS.p()) {
        if !<basic_string<i8>>::empty(ret) {
            <basic_string<i8>>::add_assign_2(ret, c", ".as_ptr());
        }
        <basic_string<i8>>::add_assign_string_view(ret, (*t).name);
    }
    core::mem::forget(_out);
}

pub unsafe fn stage_name(stage: Stage) -> basic_string_view<i8, CharTraitsI8> {
    *(STAGE_NAMES.p() as *const basic_string_view<i8, CharTraitsI8>).offset(stage as isize)
}

/// Returns false for an unknown name.
pub unsafe fn parse_stage(name: basic_string_view<i8, CharTraitsI8>, out: *mut Stage) -> bool {
    for i in 0..NUM_STAGES {
        if eq(*(STAGE_NAMES.p() as *const basic_string_view<i8, CharTraitsI8>).offset(i as isize), name) {
            *out = Stage::stage(i);
            return true;
        }
    }
    false
}

pub unsafe fn capture_trigger_name(trigger: CaptureTrigger) -> basic_string_view<i8, CharTraitsI8> {
    (*info(trigger)).name
}

pub unsafe fn parse_capture_trigger(name: basic_string_view<i8, CharTraitsI8>, out: *mut CaptureTrigger) -> bool {
    for t in rt::each_in(TRIGGERS.p()) {
        if eq((*t).name, name) {
            *out = (*t).trigger;
            return true;
        }
    }
    false
}

pub unsafe fn capture_trigger_applies(stage: Stage, trigger: CaptureTrigger) -> bool {
    *(&raw const (*info(trigger)).stages as *const bool).offset(stage as isize)
}

impl CaptureRule {
    // --- CaptureRule
    // --------------------------------------------------------------

    pub unsafe fn matches(
        this: *const Self,
        trigger: CaptureTrigger,
        mutator: basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        let mut wanted = false;
        for t in rt::values(
            VectorCaptureTrigger::begin_const(&raw const (*this).on).__i,
            VectorCaptureTrigger::end_const(&raw const (*this).on).__i,
        ) {
            if t == trigger {
                wanted = true;
                break;
            }
        }
        if !wanted {
            return false;
        }
        if VectorStringAllocator::empty(&raw const (*this).mutators) {
            return true;
        }
        for m in rt::each(
            VectorStringAllocator::begin_const(&raw const (*this).mutators).__i,
            VectorStringAllocator::end_const(&raw const (*this).mutators).__i,
        ) {
            if eq(mutator, <basic_string<i8>>::to_string_view(m)) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn add_triggers(
    stage: Stage,
    names: *const VectorStringAllocator,
    out: *mut CaptureRule,
    error: *mut basic_string<i8>,
) -> bool {
    for name in rt::each(VectorStringAllocator::begin_const(names).__i, VectorStringAllocator::end_const(names).__i) {
        let mut trigger = CaptureTrigger::Timeout;
        if !parse_capture_trigger(<basic_string<i8>>::to_string_view(name), &raw mut trigger) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                add_move_str(
                    t_5.p(),
                    {
                        add_move_move(
                            t_2.p(),
                            {
                                add_move_str(
                                    t_3.p(),
                                    {
                                        add_str(t.p(), c"unknown capture trigger '".as_ptr(), name);
                                        t.live()
                                    },
                                    c"' (known: ".as_ptr(),
                                );
                                t_3.live()
                            },
                            {
                                trigger_list(t_4.p());
                                t_4.live()
                            },
                        );
                        t_2.live()
                    },
                    c")".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_5.live());
            }
            return false;
        }
        if !capture_trigger_applies(stage, trigger) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                add_move_str(
                    t_5.p(),
                    {
                        add_move_move(
                            t_4.p(),
                            {
                                add_move_str(
                                    t_2.p(),
                                    {
                                        add_str(t.p(), c"capture trigger '".as_ptr(), name);
                                        t.live()
                                    },
                                    c"' does not apply to the ".as_ptr(),
                                );
                                t_2.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_t(
                                    t_3.p(),
                                    stage_name(stage),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                        );
                        t_4.live()
                    },
                    c" stage".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_5.live());
            }
            return false;
        }
        VectorCaptureTrigger::push_back(&raw mut (*out).on, trigger);
    }
    true
}

impl CaptureRule {
    /// {"on": [...], "mutators": [...], "max": N}; `stage` is used to check
    /// that the triggers apply. Flag form:
    /// "STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX]".
    pub unsafe fn from_json(
        stage: Stage,
        value: *const JsonValue,
        out: *mut Self,
        error: *mut basic_string<i8>,
    ) -> bool {
        Self::assign_move(out, &mut rt::scoped(Self::new()).0);
        if JsonValue::is_null(value) {
            return true;
        }
        if !JsonValue::is_object(value) {
            <basic_string<i8>>::assign_str_2(
                error,
                c"\"capture\" must be {\"on\": [trigger, ...], \"mutators\": [name, ...], \"max\": N}".as_ptr(),
            );
            return false;
        }
        let range = JsonValue::as_object(value);
        let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
        let end = VectorStringPairAllocatorJsonValue::end_const(range);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
            let parts = begin.deref();
            let key = &raw const (*parts).first;
            let member = &raw const (*parts).second;
            if eq_str(key, c"on".as_ptr()) {
                rt::scoped!(VectorStringAllocator, names = VectorStringAllocator::new());
                if JsonValue::is_string(member) {
                    {
                        rt::temp!(t, VectorStringAllocator);
                        split_list(t.p(), <basic_string<i8>>::to_string_view(JsonValue::as_string(member)));
                        VectorStringAllocator::assign_move_move(&raw mut names, t.live());
                    }
                } else if JsonValue::is_array(member) {
                    let range_2 = JsonValue::as_array(member);
                    for v in
                        rt::each(VectorJsonValue::begin_const(range_2).__i, VectorJsonValue::end_const(range_2).__i)
                    {
                        if !JsonValue::is_string(v) {
                            <basic_string<i8>>::assign_str_2(
                                error,
                                c"\"capture.on\" must be a list of trigger names".as_ptr(),
                            );
                            return false;
                        }
                        VectorStringAllocator::push_back_string_basic_string_2(&raw mut names, JsonValue::as_string(v));
                    }
                } else {
                    <basic_string<i8>>::assign_str_2(error, c"\"capture.on\" must be a list of trigger names".as_ptr());
                    return false;
                }
                if !add_triggers(stage, &raw const names, out, error) {
                    return false;
                }
            } else if eq_str(key, c"mutators".as_ptr()) {
                if !JsonValue::is_array(member) {
                    <basic_string<i8>>::assign_str_2(
                        error,
                        c"\"capture.mutators\" must be a list of mutator names".as_ptr(),
                    );
                    return false;
                }
                let range_2 = JsonValue::as_array(member);
                for v in rt::each(VectorJsonValue::begin_const(range_2).__i, VectorJsonValue::end_const(range_2).__i) {
                    if !JsonValue::is_string(v) {
                        <basic_string<i8>>::assign_str_2(
                            error,
                            c"\"capture.mutators\" must be a list of mutator names".as_ptr(),
                        );
                        return false;
                    }
                    VectorStringAllocator::push_back_string_basic_string_2(
                        &raw mut (*out).mutators,
                        JsonValue::as_string(v),
                    );
                }
                // An empty list (no filter) is what the recorded configuration says
                // for every stage; a real filter only makes sense where mutators run.
                if !matches!(stage, Stage::Mutate) && !VectorStringAllocator::empty(&raw const (*out).mutators) {
                    <basic_string<i8>>::assign_str_2(
                        error,
                        c"\"capture.mutators\" only applies to the mutate stage".as_ptr(),
                    );
                    return false;
                }
            } else if eq_str(key, c"max".as_ptr()) {
                if !JsonValue::is_number(member) || JsonValue::as_number(member) < 0.0 {
                    <basic_string<i8>>::assign_str_2(error, c"\"capture.max\" must be a non-negative number".as_ptr());
                    return false;
                }
                (*out).max = JsonValue::as_int(member) as i32;
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"unknown key \"".as_ptr(), key);
                            t.live()
                        },
                        c"\" in \"capture\" (known: on, mutators, max)".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(error, t_2.live());
                }
                return false;
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
        }
        true
    }

    pub unsafe fn from_flag(
        text: basic_string_view<i8, CharTraitsI8>,
        stage: *mut Stage,
        out: *mut Self,
        error: *mut basic_string<i8>,
    ) -> bool {
        // STAGE:TRIGGERS[:MUTATORS][:MAX]
        rt::scoped!(VectorStringAllocator, parts = VectorStringAllocator::new());
        let mut start: usize = 0;
        loop {
            let colon = text.find_i8(b':' as i8, start);
            VectorStringAllocator::emplace_back_18::<basic_string_view<i8, CharTraitsI8>>(
                &raw mut parts,
                &mut text.substr_i8(start, if colon == usize::MAX { usize::MAX } else { colon.wrapping_sub(start) }),
            );
            if colon == usize::MAX {
                break;
            }
            start = colon + 1;
        }
        if VectorStringAllocator::size(&raw const parts) < 2 || VectorStringAllocator::size(&raw const parts) > 4 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(
                            t_2.p(),
                            c"--capture expects STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX], got '".as_ptr(),
                            {
                                <basic_string<i8>>::construct_with_t(t.p(), text, rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                        );
                        t_2.live()
                    },
                    c"'".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_3.live());
            }
            return false;
        }
        if !parse_stage(<basic_string<i8>>::to_string_view(VectorStringAllocator::index(&raw mut parts, 0)), stage) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(
                            t.p(),
                            c"--capture: unknown stage '".as_ptr(),
                            VectorStringAllocator::index(&raw mut parts, 0),
                        );
                        t.live()
                    },
                    c"' (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        Self::assign_move(out, &mut rt::scoped(Self::new()).0);
        if {
            rt::temp!(t, VectorStringAllocator);
            !add_triggers(
                *stage,
                {
                    split_list(
                        t.p(),
                        <basic_string<i8>>::to_string_view(VectorStringAllocator::index(&raw mut parts, 1)),
                    );
                    t.live()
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
        while i < VectorStringAllocator::size(&raw const parts) {
            let part = VectorStringAllocator::index(&raw mut parts, i) as *const basic_string<i8>;
            let number = !<basic_string<i8>>::empty(part)
                && <basic_string<i8>>::find_first_not_of(part, c"0123456789".as_ptr(), 0) == usize::MAX;
            if number {
                (*out).max = strtol(<basic_string<i8>>::c_str(part), std::ptr::null_mut::<*mut i8>(), 10) as i32;
            } else if matches!(*stage, Stage::Mutate) {
                {
                    rt::temp!(t, VectorStringAllocator);
                    split_list(t.p(), <basic_string<i8>>::to_string_view(part));
                    VectorStringAllocator::assign_move_move(&raw mut (*out).mutators, t.live());
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(
                                t.p(),
                                c"--capture: mutator names only apply to the mutate stage ('".as_ptr(),
                                part,
                            );
                            t.live()
                        },
                        c"')".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(error, t_2.live());
                }
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn to_json(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(o = JsonObject::construct());
        rt::scoped!(VectorStringAllocator, names = VectorStringAllocator::new());
        VectorStringAllocator::reserve(&raw mut names, VectorCaptureTrigger::size(&raw const (*this).on));
        for t in rt::values(
            VectorCaptureTrigger::begin_const(&raw const (*this).on).__i,
            VectorCaptureTrigger::end_const(&raw const (*this).on).__i,
        ) {
            VectorStringAllocator::emplace_back_18::<basic_string_view<i8, CharTraitsI8>>(
                &raw mut names,
                &mut capture_trigger_name(t),
            );
        }
        JsonObject::add_array_string(
            o,
            basic_string_view::<i8, CharTraitsI8> { __data: c"on".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            &raw const names,
        );
        JsonObject::add_array_string(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"mutators".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).mutators,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> { __data: c"max".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            (*this).max,
        );
        JsonObject::to_string(ret, o);
    }
}

impl StageTable {
    // --- StageTable
    // ---------------------------------------------------------------

    /// {"pick": {"invocations": ..., ...}, ...} for the stats event.
    pub unsafe fn to_json(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(o = JsonObject::construct());
        for i in 0..NUM_STAGES {
            let s = StageStats::snapshot((&raw const (*this).stats as *const StageStats).offset(i as isize));
            rt::object!(row = JsonObject::construct());
            JsonObject::add_usize(
                JsonObject::add_usize(
                    JsonObject::add_usize(
                        JsonObject::add_usize(
                            JsonObject::add_usize(
                                JsonObject::add_usize(
                                    row,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"invocations".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    s.invocations,
                                ),
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"executions".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                s.executions,
                            ),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"time_us".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData,
                            },
                            s.time_us,
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"exec_time_us".as_ptr(),
                            __size: 12,
                            _of: std::marker::PhantomData,
                        },
                        s.exec_time_us,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"timeouts".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    s.timeouts,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"successes".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                s.successes,
            );
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    o,
                    *(STAGE_NAMES.p() as *const basic_string_view<i8, CharTraitsI8>).offset(i as isize),
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), row);
                        t.live()
                    }),
                );
            }
        }
        JsonObject::to_string(ret, o);
    }

    /// A table with shares: % of executions, % of time, % of timeouts,
    /// success rate. `enabled` selects the rows (StageOptions::stats).
    pub unsafe fn format(ret: *mut basic_string<i8>, this: *const Self, enabled: *const bool) {
        rt::local!(rows, [StageStatsSnapshot; NUM_STAGES as usize]);
        let mut total_execs: usize = 0;
        let mut total_time: usize = 0;
        let mut total_timeouts: usize = 0;
        for i in 0..NUM_STAGES {
            *(rows as *mut StageStatsSnapshot).offset(i as isize) =
                StageStats::snapshot((&raw const (*this).stats as *const StageStats).offset(i as isize));
            total_execs = total_execs.wrapping_add((*(rows as *mut StageStatsSnapshot).offset(i as isize)).executions);
            total_time = total_time.wrapping_add((*(rows as *mut StageStatsSnapshot).offset(i as isize)).time_us);
            total_timeouts =
                total_timeouts.wrapping_add((*(rows as *mut StageStatsSnapshot).offset(i as isize)).timeouts);
        }
        let share = FormatClosure { _empty: 0 };
        <basic_string<i8>>::construct_with_s(ret, c"stages\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _out = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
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
            <basic_string<i8>>::add_assign(ret, t.live());
        }
        for i in 0..NUM_STAGES {
            if !*enabled.offset(i as isize) {
                continue;
            }
            let s = (rows as *mut StageStatsSnapshot).offset(i as isize) as *const StageStatsSnapshot;
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"  %-9.*s %12llu %12llu %6.1f%% %10.1f %6.1f%% %9llu %6.1f%% %8.1f%%\n".as_ptr(),
                    rt::va!(
                        (*(STAGE_NAMES.p() as *const basic_string_view<i8, CharTraitsI8>).offset(i as isize)).size()
                            as i32,
                        (*(STAGE_NAMES.p() as *const basic_string_view<i8, CharTraitsI8>).offset(i as isize)).data(),
                        (*s).invocations as u64,
                        (*s).executions as u64,
                        FormatClosure::call(&raw const share, (*s).executions, total_execs),
                        (*s).time_us as f64 / 1e6,
                        FormatClosure::call(&raw const share, (*s).time_us, total_time),
                        (*s).timeouts as u64,
                        FormatClosure::call(&raw const share, (*s).timeouts, total_timeouts),
                        FormatClosure::call(&raw const share, (*s).successes, (*s).invocations)
                    ),
                );
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatClosure {
    pub _empty: u8,
}

impl FormatClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, part: usize, total: usize) -> f64 {
        if total == 0 { 0.0 } else { 100.0 * part as f64 / total as f64 }
    }
}
