// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-console.cc, src/d8/d8-console.h

use crate::imports::{fflush, fwrite, stderr, stdout};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_primitive::{String, Symbol, Utf8Value};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileSerializationFormat, CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode,
    CpuProfilingMode, CpuProfilingNamingMode, CpuProfilingOptions, OutputStream,
};
use crate::include::v8_value::Value;
use crate::lib::map::{MapTimeTicks, __map_iterator, eq};
use crate::lib::memory::{UniquePtrDiscardedSamplesDelegate, allocator};
use crate::lib::optional::{NULLOPT, OptionalStorageBaseStringBasicString, OptionalStringBasicString};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeIteratorTimeTicks, __tree_node};
use crate::lib::utility::PairStringBasicStringConstTimeTicks;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{AllowAllocationTag, ValueTypeTimeTicks};
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::d8::d8::Shell;
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::isolate;
use crate::src::execution::isolate::PrintStackMode;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::output_stream::{FileOutputStream, StringOutputStream};
#[cfg(feature = "shell")]
use crate::src::d8::d8::SafeUtf8Value;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8Console {
    pub base: ConsoleDelegate,
    pub isolate: *mut Isolate,
    /// Start times for the named timers created with console.time('foo') calls.
    /// Calling console.time() and console.timeEnd() without an explicit timer
    /// name will use the 'default' timer (similar to what the browser does).
    /// See https://console.spec.whatwg.org/#timer-table for the specification.
    pub timers: MapTimeTicks,
    /// Origin for the timer used by console.timeStamp() calls.
    pub origin: TimeTicks,
    pub profiler: *mut CpuProfiler,
    pub profiler_active: bool,
}

impl D8Console {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_d8_console(liveness_broker, self_) {
            return false;
        }
        Self::dispose_profiler(self_);
        true
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn profiler(this: *const Self) -> *mut CpuProfiler { (*this).profiler }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8ConsoleVtable {
    pub trace: unsafe fn(*const D8Console, *mut Visitor),
    pub debug: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub error: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub info: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub log: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub warn: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir_xml: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub table: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub trace_2: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub group: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_collapsed: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_end: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub clear: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub count: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub count_reset: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub assert_: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile_end: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_log: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_end: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_stamp: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut D8Console),
    pub delete: unsafe fn(*mut D8Console),
}

#[cfg(feature = "shell")]
pub static D8_CONSOLE_VTABLE: rt::Const<(rt::VTable<D8ConsoleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: D8ConsoleVtable {
        trace: D8Console::trace,
        debug: D8Console::debug,
        error: D8Console::error,
        info: D8Console::info,
        log: D8Console::log,
        warn: D8Console::warn,
        dir: |p0, p1, p2| unsafe { ConsoleDelegate::dir(p0 as *mut ConsoleDelegate, p1, p2) },
        dir_xml: |p0, p1, p2| unsafe { ConsoleDelegate::dir_xml(p0 as *mut ConsoleDelegate, p1, p2) },
        table: |p0, p1, p2| unsafe { ConsoleDelegate::table(p0 as *mut ConsoleDelegate, p1, p2) },
        trace_2: D8Console::trace_console_call_arguments,
        group: |p0, p1, p2| unsafe { ConsoleDelegate::group(p0 as *mut ConsoleDelegate, p1, p2) },
        group_collapsed: |p0, p1, p2| unsafe { ConsoleDelegate::group_collapsed(p0 as *mut ConsoleDelegate, p1, p2) },
        group_end: |p0, p1, p2| unsafe { ConsoleDelegate::group_end(p0 as *mut ConsoleDelegate, p1, p2) },
        clear: |p0, p1, p2| unsafe { ConsoleDelegate::clear(p0 as *mut ConsoleDelegate, p1, p2) },
        count: |p0, p1, p2| unsafe { ConsoleDelegate::count(p0 as *mut ConsoleDelegate, p1, p2) },
        count_reset: |p0, p1, p2| unsafe { ConsoleDelegate::count_reset(p0 as *mut ConsoleDelegate, p1, p2) },
        assert_: D8Console::assert,
        profile: D8Console::profile,
        profile_end: D8Console::profile_end,
        time: D8Console::time,
        time_log: D8Console::time_log,
        time_end: D8Console::time_end,
        time_stamp: D8Console::time_stamp,
        destroy: D8Console::destroy,
        delete: |p0| unsafe {
            D8Console::destroy(p0);
            GarbageCollected::<D8Console>::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub unsafe fn write_to_file(
    prefix: *const i8,
    file: *mut IOFILE,
    isolate: *mut Isolate,
    args: *const ConsoleCallArguments,
) -> bool {
    if !prefix.is_null() {
        rt::fprintf(file, c"%s: ".as_ptr(), rt::va!(prefix));
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let mut i: i32 = 0;
    while i < ConsoleCallArguments::length(args) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            if i > 0 {
                rt::fprintf(file, c" ".as_ptr(), rt::va!());
            }
            let mut arg = ConsoleCallArguments::index(args, i);
            let mut str_obj = Local::<String>::new();
            if Value::is_symbol(Local::<Value>::arrow(&raw const arg)) {
                arg = Symbol::description(Local::<Symbol>::arrow(&Local::<Symbol>::cast(arg)), isolate);
            }
            if !MaybeLocal::<String>::to_local(
                &Value::to_string(Local::<Value>::arrow(&raw const arg), Isolate::get_current_context(isolate)),
                &raw mut str_obj,
            ) {
                if TryCatch::has_caught(try_catch) {
                    TryCatch::re_throw(try_catch);
                }
                return false;
            }
            rt::object!(str_ = Utf8Value::construct(isolate, Local::<Value>::from_local(str_obj)));
            let n = fwrite(Utf8Value::deref(str_) as *const rt::c_void, size_of::<i8>(), Utf8Value::length(str_), file);
            if n != Utf8Value::length(str_) {
                rt::printf(c"Error in fwrite\n".as_ptr(), rt::va!());
                OS::exit_process(1);
            }
        }
        i += 1;
    }
    rt::fprintf(file, c"\n".as_ptr(), rt::va!());
    // Flush the file to avoid output to pile up in a buffer. Console output is
    // often used for timing, so it should appear as soon as the code is executed.
    fflush(file);
    true
}

pub static CPU_PROFILE_OUTPUT_FILENAME: rt::Const<*const i8> = rt::Const::new(c"v8.prof".as_ptr());

#[cfg(feature = "shell")]
pub unsafe fn get_timer_label(ret: *mut OptionalStringBasicString, args: *const ConsoleCallArguments) {
    if ConsoleCallArguments::length(args) == 0 {
        OptionalStringBasicString::construct_from_v_i8_array::<8>(ret, rt::literal(b"default\0"));
        return;
    }
    rt::object!(
        label = SafeUtf8Value::construct(ConsoleCallArguments::get_isolate(args), ConsoleCallArguments::index(args, 0))
    );
    if !SafeUtf8Value::to_bool(label) {
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s_and_n(
            t.p(),
            SafeUtf8Value::deref(label),
            SafeUtf8Value::length(label),
            rt::zeroed!(allocator<i8>),
        );
        OptionalStringBasicString::construct_from_v(ret, t.live());
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, object: T);
}

impl D8Console {
    #[cfg(feature = "shell")]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut ConsoleDelegate) = ConsoleDelegate::new();
        (*this).base.base.vptr = &raw const D8_CONSOLE_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::construct(
            &raw mut (*this).base as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
        (*this).isolate = isolate;
        MapTimeTicks::construct(&raw mut (*this).timers);
        (*this).origin = TimeTicks::now();
        (*this).profiler = std::ptr::null_mut::<CpuProfiler>();
        (*this).profiler_active = false;
    }
}

#[cfg(feature = "shell")]
impl Construct<*mut Isolate> for D8Console {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { D8Console::construct(this, isolate) }
}

impl D8Console {
    #[cfg(feature = "shell")]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const D8_CONSOLE_VTABLE.0.0.slots as *const rt::Table;
        check!((*this).profiler.is_null(), c"!profiler_");
        MapTimeTicks::destroy_7(&raw mut (*this).timers);
        ConsoleDelegate::destroy(this as *mut ConsoleDelegate);
    }

    pub unsafe fn dispose_profiler(this: *mut Self) {
        if !(*this).profiler.is_null() {
            if (*this).profiler_active {
                CpuProfiler::stop_profiling((*this).profiler, String::empty((*this).isolate));
                (*this).profiler_active = false;
            }
            CpuProfiler::dispose((*this).profiler);
            (*this).profiler = std::ptr::null_mut::<CpuProfiler>();
        }
    }

    pub unsafe fn assert(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        // If no arguments given, the "first" argument is undefined which is
        // false-ish.
        if ConsoleCallArguments::length(args) > 0
            && Value::boolean_value(Local::<Value>::arrow(&ConsoleCallArguments::index(args, 0)), (*this).isolate)
        {
            return;
        }
        if !write_to_file(c"console.assert".as_ptr(), *stdout.p(), (*this).isolate, args) {
            return;
        }
        Isolate::throw_error::<22, 22>((*this).isolate, rt::literal(b"console.assert failed\0"));
    }

    pub unsafe fn log(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        use_2!(Use::new::<bool>(&mut write_to_file(std::ptr::null::<i8>(), *stdout.p(), (*this).isolate, args)));
    }

    pub unsafe fn error(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        use_2!(Use::new::<bool>(&mut write_to_file(c"console.error".as_ptr(), *stderr.p(), (*this).isolate, args)));
    }

    pub unsafe fn warn(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        use_2!(Use::new::<bool>(&mut write_to_file(c"console.warn".as_ptr(), *stdout.p(), (*this).isolate, args)));
    }

    pub unsafe fn info(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        use_2!(Use::new::<bool>(&mut write_to_file(c"console.info".as_ptr(), *stdout.p(), (*this).isolate, args)));
    }

    pub unsafe fn debug(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        use_2!(Use::new::<bool>(&mut write_to_file(c"console.debug".as_ptr(), *stdout.p(), (*this).isolate, args)));
    }

    pub unsafe fn profile(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*this).profiler.is_null() {
            (*this).profiler = CpuProfiler::make(
                (*this).isolate,
                CpuProfilingNamingMode::DebugNaming,
                CpuProfilingLoggingMode::LazyLogging,
            );
        }
        (*this).profiler_active = true;
        {
            rt::temp!(t, CpuProfilingOptions);
            CpuProfiler::start_profiling_cpu_profiling_options(
                (*this).profiler,
                String::empty((*this).isolate),
                {
                    CpuProfilingOptions::construct(
                        t.p(),
                        CpuProfilingMode::LeafNodeLineNumbers,
                        CpuProfilingOptions::NO_SAMPLE_LIMIT,
                        0,
                        MaybeLocal::<Context>::new(),
                        CpuProfileSource::Unspecified,
                    );
                    t.live()
                },
                UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn profile_end(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*this).profiler.is_null() {
            return;
        }
        let profile = CpuProfiler::stop_profiling((*this).profiler, String::empty((*this).isolate));
        (*this).profiler_active = false;
        if profile.is_null() {
            return;
        }
        if Shell::has_on_profile_end_listener((*this).isolate) {
            rt::object!(out = StringOutputStream::construct());
            CpuProfile::serialize(profile, out as *mut OutputStream, CpuProfileSerializationFormat::JSON);
            rt::object!(basic_string<i8>, profile_str = StringOutputStream::str(out));
            // Triggering the listener may cause recursion into `profile_end`. To avoid
            // use-after-free of `profile`, we delete it before triggering the
            // listener. To avoid use-after-free of `profiler`, we also dispose it
            // before triggering the listener.
            CpuProfile::delete(profile);
            Self::dispose_profiler(this);
            {
                rt::temp!(t, basic_string<i8>);
                Shell::trigger_on_profile_end_listener((*this).isolate, {
                    <basic_string<i8>>::construct_move(t.p(), profile_str);
                    t.live()
                });
            }
        } else {
            rt::object!(out = FileOutputStream::construct(*CPU_PROFILE_OUTPUT_FILENAME.p()));
            CpuProfile::serialize(profile, out as *mut OutputStream, CpuProfileSerializationFormat::JSON);
            CpuProfile::delete(profile);
            // Currently the profiler does not work correctly if it is started and
            // stopped multiple times. One problem is that logged code gets cleared in
            // `stop_profiling`, but builtins only get logged in the constructor and are
            // therefore only available in the first profiling session.
            // TODO(ahaas): Either fix the profiler to support multiple sessions, or
            // introduce a CHECK that the profiler is only used once.
            Self::dispose_profiler(this);
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn time(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !OptionalStorageBaseStringBasicString::has_value_2(&raw const (*label).base.base.base.base.base) {
            return;
        }
        if !MapTimeTicks::try_emplace::<TimeTicks>(
            &raw mut (*this).timers,
            OptionalStringBasicString::value_mut(label),
            &mut TimeTicks::now(),
        )
        .second
        {
            rt::printf(
                c"console.time: Timer '%s' already exists\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(label))),
            );
        }
    }

    #[cfg(feature = "shell")]
    pub unsafe fn time_log(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !OptionalStorageBaseStringBasicString::has_value_2(&raw const (*label).base.base.base.base.base) {
            return;
        }
        let it = MapTimeTicks::find(&raw mut (*this).timers, OptionalStringBasicString::value_mut(label));
        if eq::<basic_string<i8>, TimeTicks, __tree_node<ValueTypeTimeTicks, PairStringBasicStringConstTimeTicks>>(
            it,
            MapTimeTicks::end(&raw mut (*this).timers),
        ) {
            rt::printf(
                c"console.timeLog: Timer '%s' does not exist\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(label))),
            );
            return;
        }
        let delta = TimeTicks::now().base.sub((*__map_iterator::<TreeIteratorTimeTicks>::arrow(&raw const it)).second);
        rt::printf(
            c"console.timeLog: %s, %f\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(label)),
                TimeDelta::in_milliseconds_f(&raw const delta)
            ),
        );
    }

    #[cfg(feature = "shell")]
    pub unsafe fn time_end(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !OptionalStorageBaseStringBasicString::has_value_2(&raw const (*label).base.base.base.base.base) {
            return;
        }
        let it = MapTimeTicks::find(&raw mut (*this).timers, OptionalStringBasicString::value_mut(label));
        if eq::<basic_string<i8>, TimeTicks, __tree_node<ValueTypeTimeTicks, PairStringBasicStringConstTimeTicks>>(
            it,
            MapTimeTicks::end(&raw mut (*this).timers),
        ) {
            rt::printf(
                c"console.timeEnd: Timer '%s' does not exist\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(label))),
            );
            return;
        }
        let delta = TimeTicks::now().base.sub((*__map_iterator::<TreeIteratorTimeTicks>::arrow(&raw const it)).second);
        rt::printf(
            c"console.timeEnd: %s, %f\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(label)),
                TimeDelta::in_milliseconds_f(&raw const delta)
            ),
        );
        MapTimeTicks::erase_tree_iterator_value_type___tree_iterator___map_iterator_2(&raw mut (*this).timers, it);
    }

    #[cfg(feature = "shell")]
    pub unsafe fn time_stamp(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !OptionalStorageBaseStringBasicString::has_value_2(&raw const (*label).base.base.base.base.base) {
            return;
        }
        let delta = TimeTicks::now().base.sub((*this).origin);
        rt::printf(
            c"console.timeStamp: %s, %f\n".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(label)),
                TimeDelta::in_milliseconds_f(&raw const delta)
            ),
        );
    }

    pub unsafe fn trace_console_call_arguments(
        this: *mut Self,
        args: *const ConsoleCallArguments,
        p2: *const ConsoleContext,
    ) {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        let i_isolate = (*this).isolate as *mut isolate::Isolate;
        isolate::Isolate::print_stack(
            i_isolate,
            *stderr.p(),
            PrintStackMode::PrintStackConcise,
            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
        );
    }
}
