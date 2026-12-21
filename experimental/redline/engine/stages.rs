// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/stages.cc, experimental/redline/engine/stages.h

use std::ptr;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::string_printf;
use crate::imports::strtol;
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

impl Stage {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Pick as i32 || number > Self::Publish as i32 {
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
    pub on: vector<CaptureTrigger, allocator<CaptureTrigger>>,
    /// empty: any
    pub mutators: vector<string, allocator<string>>,
    pub max: i32,
}

impl CaptureRule {
    #[inline]
    pub unsafe fn new() -> Self { Self { on: vector::new(), mutators: vector::new(), max: 50 } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            on: vector::new_copy(other.on.p()),
            mutators: vector::new_copy_vector(other.mutators.p()),
            max: other.max,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { on: vector::new_move(other.on.p()), mutators: vector::new_move(other.mutators.p()), max: other.max }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.on.assign_move(other.on.p());
        self.mutators.assign_move_move(other.mutators.p());
        self.m().max = other.max;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.on.assign_value(other.on.p());
        self.mutators.assign_value_vector(other.mutators.p());
        self.m().max = other.max;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutators.destroy_2();
        self.on.destroy();
    }

    #[inline]
    pub unsafe fn enabled(&self) -> bool { !self.on.empty() }
}

impl rt::Destroy for CaptureRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureRule) { CaptureRule::destroy(&*this) }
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { events: other.events, capture: CaptureRule::new_copy(other.capture.p()), stats: other.stats }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { events: other.events, capture: CaptureRule::new_move(other.capture.p()), stats: other.stats }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.capture.destroy(); }
}

impl rt::Destroy for StageOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut StageOptions) { StageOptions::destroy(&*this) }
}

/// Per-stage counters. `successes` means: pick/prefix/publish - completed;
/// mutate - executed results with new edges; check - candidates whose edges
/// survived; minimize - accepted reductions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageStats {
    /// times the stage ran
    pub invocations: atomic<usize, __atomic_base<usize>>,
    /// target executions it caused
    pub executions: atomic<usize, __atomic_base<usize>>,
    /// wall time inside the stage (all workers)
    pub time_us: atomic<usize, __atomic_base<usize>>,
    /// ... of which target execution time
    pub exec_time_us: atomic<usize, __atomic_base<usize>>,
    /// executions that timed out
    pub timeouts: atomic<usize, __atomic_base<usize>>,
    pub successes: atomic<usize, __atomic_base<usize>>,
}

impl StageStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: atomic::from_value(0),
            executions: atomic::from_value(0),
            time_us: atomic::from_value(0),
            exec_time_us: atomic::from_value(0),
            timeouts: atomic::from_value(0),
            successes: atomic::from_value(0),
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
    pub unsafe fn snapshot(&self) -> StageStatsSnapshot {
        StageStatsSnapshot {
            invocations: self.invocations.load(MEMORY_ORDER_SEQ_CST),
            executions: self.executions.load(MEMORY_ORDER_SEQ_CST),
            time_us: self.time_us.load(MEMORY_ORDER_SEQ_CST),
            exec_time_us: self.exec_time_us.load(MEMORY_ORDER_SEQ_CST),
            timeouts: self.timeouts.load(MEMORY_ORDER_SEQ_CST),
            successes: self.successes.load(MEMORY_ORDER_SEQ_CST),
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
    pub unsafe fn construct(&self) {
        rt::construct_array(self.stats.p().cast::<StageStats>(), rt::len(self.stats.p()), |e_1| {
            *e_1.m() = StageStats::new()
        });
    }

    #[inline]
    pub unsafe fn index(&self, stage: Stage) -> Ptr<StageStats> {
        self.stats.p().cast::<StageStats>().offset(stage as isize)
    }
}

pub static STAGE_NAMES: rt::Const<[string_view; 6]> = rt::Const::new([
    string_view::of(c"pick"),
    string_view::of(c"prefix"),
    string_view::of(c"mutate"),
    string_view::of(c"check"),
    string_view::of(c"minimize"),
    string_view::of(c"publish"),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerInfo {
    pub trigger: CaptureTrigger,
    pub name: string_view,
    /// pick, prefix, mutate, check, minimize, publish
    pub stages: [bool; NUM_STAGES as usize],
}

pub static TRIGGERS: rt::Const<[TriggerInfo; 8]> = rt::Const::new([
    TriggerInfo {
        trigger: CaptureTrigger::Timeout,
        name: string_view::of(c"timeout"),
        stages: [false, false, true, true, true, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Crash,
        name: string_view::of(c"crash"),
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Failed,
        name: string_view::of(c"failed"),
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Invalid,
        name: string_view::of(c"invalid"),
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Noop,
        name: string_view::of(c"noop"),
        stages: [false, true, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Interesting,
        name: string_view::of(c"interesting"),
        stages: [false, false, true, false, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Flaky,
        name: string_view::of(c"flaky"),
        stages: [false, false, false, true, false, false],
    },
    TriggerInfo {
        trigger: CaptureTrigger::Rejected,
        name: string_view::of(c"rejected"),
        stages: [false, false, false, false, true, false],
    },
]);

pub unsafe fn info(trigger: CaptureTrigger) -> Ptr<TriggerInfo> {
    for t in rt::each_in(TRIGGERS.p()) {
        if t.trigger == trigger {
            return t;
        }
    }
    TRIGGERS.p()[0].p()
}

pub unsafe fn split_list(ret: Ptr<vector<string, allocator<string>>>, text: string_view) {
    *ret.m() = vector::new();
    let _out = rt::guard(ret);
    let mut start: usize = 0;
    while start <= text.size() {
        let mut comma = text.find_i8(b',' as i8, start);
        if comma == usize::MAX {
            comma = text.size();
        }
        if comma > start {
            ret.emplace_back_with_arg_3::<string_view, _>(Ptr::to(
                &mut text.substr_i8(start, comma.wrapping_sub(start)),
            ));
        }
        start = comma.wrapping_add(1);
    }
    core::mem::forget(_out);
}

pub unsafe fn trigger_list(ret: Ptr<string>) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    for t in rt::each_in(TRIGGERS.p()) {
        if !ret.empty() {
            ret.add_assign_2(c", ".p());
        }
        ret.add_assign_string_view(t.name);
    }
    core::mem::forget(_out);
}

pub unsafe fn stage_name(stage: Stage) -> string_view { *STAGE_NAMES.p().cast::<string_view>().offset(stage as isize) }

/// Returns false for an unknown name.
pub unsafe fn parse_stage(name: string_view, out: Ptr<Stage>) -> bool {
    for i in 0..NUM_STAGES {
        if eq(*STAGE_NAMES.p().cast::<string_view>().offset(i as isize), name) {
            *out.m() = Stage::from_raw(i);
            return true;
        }
    }
    false
}

pub unsafe fn capture_trigger_name(trigger: CaptureTrigger) -> string_view { info(trigger).name }

pub unsafe fn parse_capture_trigger(name: string_view, out: Ptr<CaptureTrigger>) -> bool {
    for t in rt::each_in(TRIGGERS.p()) {
        if eq(t.name, name) {
            *out.m() = t.trigger;
            return true;
        }
    }
    false
}

pub unsafe fn capture_trigger_applies(stage: Stage, trigger: CaptureTrigger) -> bool {
    *info(trigger).stages.p().cast::<bool>().offset(stage as isize)
}

impl CaptureRule {
    // --- CaptureRule
    // --------------------------------------------------------------

    pub unsafe fn matches(&self, trigger: CaptureTrigger, mutator: string_view) -> bool {
        let mut wanted = false;
        for t in rt::values(self.on.begin().__i, self.on.end().__i) {
            if t == trigger {
                wanted = true;
                break;
            }
        }
        if !wanted {
            return false;
        }
        if self.mutators.empty() {
            return true;
        }
        for m in rt::each(self.mutators.begin().__i, self.mutators.end().__i) {
            if eq(mutator, m.to_basic_string_view()) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn add_triggers(
    stage: Stage,
    names: Ptr<vector<string, allocator<string>>>,
    out: Ptr<CaptureRule>,
    error: Ptr<string>,
) -> bool {
    for name in rt::each(names.begin().__i, names.end().__i) {
        let mut trigger = CaptureTrigger::Timeout;
        if !parse_capture_trigger(name.to_basic_string_view(), trigger.p()) {
            {
                rt::object!(string, t = add_str_copy(c"unknown capture trigger '".p(), name));
                rt::object!(string, t_3 = add_string(t, c"' (known: ".p()));
                rt::object!(string, t_4 = trigger_list());
                rt::object!(string, t_2 = add_string_string(t_3, t_4));
                rt::object!(string, t_5 = add_string(t_2, c")".p()));
                error.assign_move(t_5);
            }
            return false;
        }
        if !capture_trigger_applies(stage, trigger) {
            {
                rt::object!(string, t = add_str_copy(c"capture trigger '".p(), name));
                rt::object!(string, t_2 = add_string(t, c"' does not apply to the ".p()));
                rt::scoped!(string, t_3 = string::with_string_view(stage_name(stage), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_4 = add_string_string(t_2, t_3.p()));
                rt::object!(string, t_5 = add_string(t_4, c" stage".p()));
                error.assign_move(t_5);
            }
            return false;
        }
        out.on.push_back_copy(trigger);
    }
    true
}

impl CaptureRule {
    /// {"on": [...], "mutators": [...], "max": N}; `stage` is used to check
    /// that the triggers apply. Flag form:
    /// "STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX]".
    pub unsafe fn from_json(stage: Stage, value: Ptr<JsonValue>, out: Ptr<Self>, error: Ptr<string>) -> bool {
        out.assign_move(Ptr::to(&mut rt::scoped(Self::new()).0));
        if (*value).is_null() {
            return true;
        }
        if !value.is_object() {
            error.assign_str_2(
                c"\"capture\" must be {\"on\": [trigger, ...], \"mutators\": [name, ...], \"max\": N}".p(),
            );
            return false;
        }
        let range = value.as_object();
        let begin = range.begin();
        let end = range.end();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let member = parts.second.p();
            if eq_str(key, c"on".p()) {
                rt::scoped!(vector<string, allocator<string>>, names = vector::<string, allocator<string>>::new());
                if member.is_string() {
                    rt::object!(vector<string, allocator<string>>, t = split_list(member.as_string().to_basic_string_view()));
                    names.assign_move_move(t);
                } else if member.is_array() {
                    let range_2 = member.as_array();
                    for v in rt::each(range_2.begin().__i, range_2.end().__i) {
                        if !v.is_string() {
                            error.assign_str_2(c"\"capture.on\" must be a list of trigger names".p());
                            return false;
                        }
                        names.push_back_copy_3(v.as_string());
                    }
                } else {
                    error.assign_str_2(c"\"capture.on\" must be a list of trigger names".p());
                    return false;
                }
                if !add_triggers(stage, names.p(), out, error) {
                    return false;
                }
            } else if eq_str(key, c"mutators".p()) {
                if !member.is_array() {
                    error.assign_str_2(c"\"capture.mutators\" must be a list of mutator names".p());
                    return false;
                }
                let range_2 = member.as_array();
                for v in rt::each(range_2.begin().__i, range_2.end().__i) {
                    if !v.is_string() {
                        error.assign_str_2(c"\"capture.mutators\" must be a list of mutator names".p());
                        return false;
                    }
                    out.mutators.push_back_copy_3(v.as_string());
                }
                // An empty list (no filter) is what the recorded configuration says
                // for every stage; a real filter only makes sense where mutators run.
                if !matches!(stage, Stage::Mutate) && !out.mutators.empty() {
                    error.assign_str_2(c"\"capture.mutators\" only applies to the mutate stage".p());
                    return false;
                }
            } else if eq_str(key, c"max".p()) {
                if !member.is_number() || member.as_number() < 0.0 {
                    error.assign_str_2(c"\"capture.max\" must be a non-negative number".p());
                    return false;
                }
                out.m().max = member.as_int() as i32;
            } else {
                {
                    rt::object!(string, t = add_str_copy(c"unknown key \"".p(), key));
                    rt::object!(string, t_2 = add_string(t, c"\" in \"capture\" (known: on, mutators, max)".p()));
                    error.assign_move(t_2);
                }
                return false;
            }
            begin.inc();
        }
        true
    }

    pub unsafe fn from_flag(text: string_view, stage: Ptr<Stage>, out: Ptr<Self>, error: Ptr<string>) -> bool {
        // STAGE:TRIGGERS[:MUTATORS][:MAX]
        rt::scoped!(vector<string, allocator<string>>, parts = vector::<string, allocator<string>>::new());
        let mut start: usize = 0;
        loop {
            let colon = text.find_i8(b':' as i8, start);
            parts.emplace_back_with_arg_3::<string_view, _>(Ptr::to(
                &mut text.substr_i8(start, if colon == usize::MAX { usize::MAX } else { colon.wrapping_sub(start) }),
            ));
            if colon == usize::MAX {
                break;
            }
            start = colon.wrapping_add(1);
        }
        if parts.size() < 2 || parts.size() > 4 {
            {
                rt::scoped!(string, t = string::with_string_view(text, rt::zeroed!(allocator<i8>)));
                rt::object!(
                    string,
                    t_2 = add_str(
                        c"--capture expects STAGE:TRIGGER[,TRIGGER..][:MUTATOR[,MUTATOR..]][:MAX], got '".p(),
                        t.p()
                    )
                );
                rt::object!(string, t_3 = add_string(t_2, c"'".p()));
                error.assign_move(t_3);
            }
            return false;
        }
        if !parse_stage(parts.index_mut(0).to_basic_string_view(), stage) {
            {
                rt::object!(string, t = add_str_copy(c"--capture: unknown stage '".p(), parts.index_mut(0)));
                rt::object!(
                    string,
                    t_2 = add_string(t, c"' (known: pick, prefix, mutate, check, minimize, publish)".p())
                );
                error.assign_move(t_2);
            }
            return false;
        }
        out.assign_move(Ptr::to(&mut rt::scoped(Self::new()).0));
        if {
            let a = *stage;
            rt::object!(vector<string, allocator<string>>, t = split_list(parts.index_mut(1).to_basic_string_view()));
            !add_triggers(a, t, out, error)
        } {
            return false;
        }
        // The optional parts: a mutator list and/or a number, in that order; a
        // part that is all digits is the number.
        let mut i: usize = 2;
        while i < parts.size() {
            let part = parts.index_mut(i);
            let number = !part.empty() && part.find_first_not_of(c"0123456789".p(), 0) == usize::MAX;
            if number {
                out.m().max = strtol(part.c_str().raw(), ptr::null_mut(), 10) as i32;
            } else if matches!(*stage, Stage::Mutate) {
                rt::object!(vector<string, allocator<string>>, t = split_list(part.to_basic_string_view()));
                out.mutators.assign_move_move(t);
            } else {
                {
                    rt::object!(
                        string,
                        t = add_str_copy(c"--capture: mutator names only apply to the mutate stage ('".p(), part)
                    );
                    rt::object!(string, t_2 = add_string(t, c"')".p()));
                    error.assign_move(t_2);
                }
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn to_json(&self, ret: Ptr<string>) {
        rt::scoped!(JsonObject, o = JsonObject::new());
        rt::scoped!(vector<string, allocator<string>>, names = vector::<string, allocator<string>>::new());
        names.reserve(self.on.size());
        for t in rt::values(self.on.begin().__i, self.on.end().__i) {
            names.emplace_back_with_arg_3::<string_view, _>(Ptr::to(&mut capture_trigger_name(t)));
        }
        o.add_array_string(string_view::of(c"on"), names.p());
        o.add_array_string(string_view::of(c"mutators"), self.mutators.p());
        o.add_i32(string_view::of(c"max"), self.max);
        o.to_string(ret);
    }
}

impl StageTable {
    // --- StageTable
    // ---------------------------------------------------------------

    /// {"pick": {"invocations": ..., ...}, ...} for the stats event.
    pub unsafe fn to_json(&self, ret: Ptr<string>) {
        rt::scoped!(JsonObject, o = JsonObject::new());
        for i in 0..NUM_STAGES {
            let s = self.stats.p().cast::<StageStats>().offset(i as isize).snapshot();
            rt::scoped!(JsonObject, row = JsonObject::new());
            (*(*(*(*(*row.add_usize(string_view::of(c"invocations"), s.invocations))
                .add_usize(string_view::of(c"executions"), s.executions))
            .add_usize(string_view::of(c"time_us"), s.time_us))
            .add_usize(string_view::of(c"exec_time_us"), s.exec_time_us))
            .add_usize(string_view::of(c"timeouts"), s.timeouts))
            .add_usize(string_view::of(c"successes"), s.successes);
            let a = *STAGE_NAMES.p().cast::<string_view>().offset(i as isize);
            rt::object!(string, t = row.to_string());
            o.add_raw(a, t.to_basic_string_view());
        }
        o.to_string(ret);
    }

    /// A table with shares: % of executions, % of time, % of timeouts,
    /// success rate. `enabled` selects the rows (StageOptions::stats).
    pub unsafe fn format(&self, ret: Ptr<string>, enabled: Ptr<bool>) {
        rt::local!(rows, [StageStatsSnapshot; NUM_STAGES as usize]);
        let mut total_execs: usize = 0;
        let mut total_time: usize = 0;
        let mut total_timeouts: usize = 0;
        for i in 0..NUM_STAGES {
            *rows.cast::<StageStatsSnapshot>().offset(i as isize).m() =
                self.stats.p().cast::<StageStats>().offset(i as isize).snapshot();
            total_execs = total_execs.wrapping_add(rows.cast::<StageStatsSnapshot>().offset(i as isize).executions);
            total_time = total_time.wrapping_add(rows.cast::<StageStatsSnapshot>().offset(i as isize).time_us);
            total_timeouts = total_timeouts.wrapping_add(rows.cast::<StageStatsSnapshot>().offset(i as isize).timeouts);
        }
        let share = |part: usize, total: usize| if total == 0 { 0.0f64 } else { 100.0 * part as f64 / total as f64 };
        *ret.m() = string::with_value(c"stages\n".p(), rt::zeroed!(allocator<i8>));
        let _out = rt::guard(ret);
        {
            rt::object!(
                string,
                t = string_printf(
                    c"  %-9s %12s %12s %7s %10s %7s %9s %7s %9s\n".p(),
                    rt::va!(
                        c"stage".p(),
                        c"invoked".p(),
                        c"execs".p(),
                        c"execs%".p(),
                        c"time s".p(),
                        c"time%".p(),
                        c"timeouts".p(),
                        c"tmo%".p(),
                        c"success%".p()
                    )
                )
            );
            ret.add_assign(t);
        }
        for i in 0..NUM_STAGES {
            if !*enabled.offset(i as isize) {
                continue;
            }
            let s = rows.cast::<StageStatsSnapshot>().offset(i as isize);
            rt::object!(
                string,
                t = string_printf(
                    c"  %-9.*s %12llu %12llu %6.1f%% %10.1f %6.1f%% %9llu %6.1f%% %8.1f%%\n".p(),
                    rt::va!(
                        STAGE_NAMES.p().cast::<string_view>().offset(i as isize).size() as i32,
                        STAGE_NAMES.p().cast::<string_view>().offset(i as isize).data(),
                        s.invocations as u64,
                        s.executions as u64,
                        share(s.executions, total_execs),
                        s.time_us as f64 / 1e6,
                        share(s.time_us, total_time),
                        s.timeouts as u64,
                        share(s.timeouts, total_timeouts),
                        share(s.successes, s.invocations)
                    )
                )
            );
            ret.add_assign(t);
        }
        core::mem::forget(_out);
    }
}
