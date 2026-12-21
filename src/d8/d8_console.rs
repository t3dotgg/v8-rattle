// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-console.cc, src/d8/d8-console.h

use std::ptr;
use crate::imports::{fflush, fwrite, stderr, stdout};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_primitive::{String, Symbol, Utf8Value};
use crate::include::v8_profiler::{
    CpuProfileSerializationFormat, CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode,
    CpuProfilingNamingMode, CpuProfilingOptions,
};
use crate::lib::map::{MapTimeTicks, eq};
use crate::lib::memory::{allocator, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base};
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::d8::d8::{SafeUtf8Value, Shell};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::isolate;
use crate::src::execution::isolate::PrintStackMode;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::output_stream::{FileOutputStream, StringOutputStream};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8Console {
    pub base: ConsoleDelegate,
    pub isolate: Ptr<Isolate>,
    /// Start times for the named timers created with console.time('foo') calls.
    /// Calling console.time() and console.timeEnd() without an explicit timer
    /// name will use the 'default' timer (similar to what the browser does).
    /// See https://console.spec.whatwg.org/#timer-table for the specification.
    pub timers: MapTimeTicks,
    /// Origin for the timer used by console.timeStamp() calls.
    pub origin: TimeTicks,
    pub profiler: Ptr<CpuProfiler>,
    pub profiler_active: bool,
}

rt::derives!(D8Console, base: ConsoleDelegate);

impl D8Console {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive(self_) {
            return false;
        }
        self_.dispose_profiler();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<D8ConsoleVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn profiler(&self) -> Ptr<CpuProfiler> { self.profiler }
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

pub static D8_CONSOLE_VTABLE: rt::Const<(rt::VTable<D8ConsoleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: D8ConsoleVtable {
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        debug: |p0, p1, p2| unsafe { (*p0).debug(Ptr::new(p1), Ptr::new(p2)) },
        error: |p0, p1, p2| unsafe { (*p0).error(Ptr::new(p1), Ptr::new(p2)) },
        info: |p0, p1, p2| unsafe { (*p0).info(Ptr::new(p1), Ptr::new(p2)) },
        log: |p0, p1, p2| unsafe { (*p0).log(Ptr::new(p1), Ptr::new(p2)) },
        warn: |p0, p1, p2| unsafe { (*p0).warn(Ptr::new(p1), Ptr::new(p2)) },
        dir: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).dir(Ptr::new(p1), Ptr::new(p2)) },
        dir_xml: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).dir_xml(Ptr::new(p1), Ptr::new(p2)) },
        table: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).table(Ptr::new(p1), Ptr::new(p2)) },
        trace_2: |p0, p1, p2| unsafe { (*p0).trace_console_call_arguments(Ptr::new(p1), Ptr::new(p2)) },
        group: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).group(Ptr::new(p1), Ptr::new(p2)) },
        group_collapsed: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ConsoleDelegate).group_collapsed(Ptr::new(p1), Ptr::new(p2))
        },
        group_end: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).group_end(Ptr::new(p1), Ptr::new(p2)) },
        clear: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).clear(Ptr::new(p1), Ptr::new(p2)) },
        count: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).count(Ptr::new(p1), Ptr::new(p2)) },
        count_reset: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ConsoleDelegate).count_reset(Ptr::new(p1), Ptr::new(p2))
        },
        assert_: |p0, p1, p2| unsafe { (*p0).assert(Ptr::new(p1), Ptr::new(p2)) },
        profile: |p0, p1, p2| unsafe { (*p0).profile(Ptr::new(p1), Ptr::new(p2)) },
        profile_end: |p0, p1, p2| unsafe { (*p0).profile_end(Ptr::new(p1), Ptr::new(p2)) },
        time: |p0, p1, p2| unsafe { (*p0).time(Ptr::new(p1), Ptr::new(p2)) },
        time_log: |p0, p1, p2| unsafe { (*p0).time_log(Ptr::new(p1), Ptr::new(p2)) },
        time_end: |p0, p1, p2| unsafe { (*p0).time_end(Ptr::new(p1), Ptr::new(p2)) },
        time_stamp: |p0, p1, p2| unsafe { (*p0).time_stamp(Ptr::new(p1), Ptr::new(p2)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<D8Console>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(D8Console as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

pub unsafe fn write_to_file(
    prefix: Ptr<i8>,
    file: Ptr<IOFILE>,
    isolate: Ptr<Isolate>,
    args: Ptr<ConsoleCallArguments>,
) -> bool {
    if !prefix.is_null() {
        rt::fprintf(file, c"%s: ".p(), rt::va!(prefix));
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let mut i: i32 = 0;
    while i < args.length() {
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            if i > 0 {
                rt::fprintf(file, c" ".p(), rt::va!());
            }
            let mut arg = args.index(i);
            let mut str_obj = Local::<String>::new();
            if arg.is_symbol() {
                arg = Local::<Symbol>::cast(arg).description(isolate);
            }
            if !arg.to_string(isolate.get_current_context()).to_local(str_obj.p()) {
                if try_catch.has_caught() {
                    try_catch.re_throw();
                }
                return false;
            }
            rt::object!(str_ = Utf8Value::construct(isolate, Local::from_local(str_obj)));
            let n = fwrite((*str_).deref_mut().raw() as *const rt::c_void, size_of::<i8>(), str_.length(), file.raw());
            if n != str_.length() {
                rt::printf(c"Error in fwrite\n".p(), rt::va!());
                OS::exit_process(1);
            }
        }
        i += 1;
    }
    rt::fprintf(file, c"\n".p(), rt::va!());
    // Flush the file to avoid output to pile up in a buffer. Console output is
    // often used for timing, so it should appear as soon as the code is executed.
    fflush(file.raw());
    true
}

pub static CPU_PROFILE_OUTPUT_FILENAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"v8.prof".as_ptr()));

pub unsafe fn get_timer_label(ret: Ptr<OptionalStringBasicString>, args: Ptr<ConsoleCallArguments>) {
    if args.length() == 0 {
        *ret.m() = OptionalStringBasicString::from_value_i8::<8>(Ptr::new(rt::literal(b"default\0")));
        return;
    }
    rt::object!(label = SafeUtf8Value::construct(args.get_isolate(), args.index(0)));
    if !label.to_bool() {
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    *ret.m() = {
        OptionalStringBasicString::from_value(Ptr::to(
            &mut rt::scoped(string::with_value_and_n((*label).deref(), label.length(), rt::zeroed!(allocator<i8>))).0,
        ))
    };
}

impl D8Console {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<ConsoleDelegate>().m() = ConsoleDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(D8_CONSOLE_VTABLE));
        self.base
            .p()
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
        self.m().isolate = isolate;
        self.timers.construct();
        self.m().origin = TimeTicks::now();
        self.m().profiler = Ptr::null();
        self.m().profiler_active = false;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(D8_CONSOLE_VTABLE));
        check!(self.profiler.is_null(), c"!profiler_");
        self.timers.destroy();
        ConsoleDelegate::destroy(self);
    }

    pub unsafe fn dispose_profiler(&self) {
        if !self.profiler.is_null() {
            if self.profiler_active {
                self.profiler.stop_profiling(String::empty(self.isolate));
                self.m().profiler_active = false;
            }
            self.profiler.dispose();
            self.m().profiler = Ptr::null();
        }
    }

    pub unsafe fn assert(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        // If no arguments given, the "first" argument is undefined which is
        // false-ish.
        if args.length() > 0 && args.index(0).boolean_value(self.isolate) {
            return;
        }
        if !write_to_file(c"console.assert".p(), *stdout.p(), self.isolate, args) {
            return;
        }
        self.isolate.throw_error::<22, 22>(Ptr::new(rt::literal(b"console.assert failed\0")));
    }

    pub unsafe fn log(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        use_!(Use::new(Ptr::to(&mut write_to_file(Ptr::null(), *stdout.p(), self.isolate, args))));
    }

    pub unsafe fn error(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        use_!(Use::new(Ptr::to(&mut write_to_file(c"console.error".p(), *stderr.p(), self.isolate, args))));
    }

    pub unsafe fn warn(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        use_!(Use::new(Ptr::to(&mut write_to_file(c"console.warn".p(), *stdout.p(), self.isolate, args))));
    }

    pub unsafe fn info(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        use_!(Use::new(Ptr::to(&mut write_to_file(c"console.info".p(), *stdout.p(), self.isolate, args))));
    }

    pub unsafe fn debug(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        use_!(Use::new(Ptr::to(&mut write_to_file(c"console.debug".p(), *stdout.p(), self.isolate, args))));
    }

    pub unsafe fn profile(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        if self.profiler.is_null() {
            self.m().profiler = CpuProfiler::make(
                self.isolate,
                CpuProfilingNamingMode::DebugNaming,
                CpuProfilingLoggingMode::LazyLogging,
            );
        }
        self.m().profiler_active = true;
        rt::temp!(t, CpuProfilingOptions);
        self.profiler.start_profiling_cpu_profiling_options(
            String::empty(self.isolate),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }

    pub unsafe fn profile_end(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        if self.profiler.is_null() {
            return;
        }
        let profile = self.profiler.stop_profiling(String::empty(self.isolate));
        self.m().profiler_active = false;
        if profile.is_null() {
            return;
        }
        if Shell::has_on_profile_end_listener(self.isolate) {
            rt::object!(out = StringOutputStream::construct());
            profile.serialize(out.cast(), CpuProfileSerializationFormat::JSON);
            rt::object!(string, profile_str = out.str());
            // Triggering the listener may cause recursion into `profile_end`. To avoid
            // use-after-free of `profile`, we delete it before triggering the
            // listener. To avoid use-after-free of `profiler`, we also dispose it
            // before triggering the listener.
            profile.delete();
            self.dispose_profiler();
            Shell::trigger_on_profile_end_listener(
                self.isolate,
                Ptr::to(&mut rt::scoped(string::new_move(profile_str)).0),
            );
        } else {
            rt::object!(out = FileOutputStream::construct(*CPU_PROFILE_OUTPUT_FILENAME.p()));
            profile.serialize(out.cast(), CpuProfileSerializationFormat::JSON);
            profile.delete();
            // Currently the profiler does not work correctly if it is started and
            // stopped multiple times. One problem is that logged code gets cleared in
            // `stop_profiling`, but builtins only get logged in the constructor and are
            // therefore only available in the first profiling session.
            // TODO(ahaas): Either fix the profiler to support multiple sessions, or
            // introduce a CHECK that the profiler is only used once.
            self.dispose_profiler();
        }
    }

    pub unsafe fn time(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&label.base) {
            return;
        }
        if !self.timers.try_emplace_copy::<TimeTicks>(label.value_mut(), Ptr::to(&mut TimeTicks::now())).second {
            rt::printf(c"console.time: Timer '%s' already exists\n".p(), rt::va!(label.value_mut().c_str()));
        }
    }

    pub unsafe fn time_log(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&label.base) {
            return;
        }
        let it = self.timers.find_mut(label.value_mut());
        if eq(it, self.timers.end_mut()) {
            rt::printf(c"console.timeLog: Timer '%s' does not exist\n".p(), rt::va!(label.value_mut().c_str()));
            return;
        }
        let delta = TimeTicks::now().sub(it.arrow().second);
        rt::printf(c"console.timeLog: %s, %f\n".p(), rt::va!(label.value_mut().c_str(), delta.in_milliseconds_f()));
    }

    pub unsafe fn time_end(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&label.base) {
            return;
        }
        let it = self.timers.find_mut(label.value_mut());
        if eq(it, self.timers.end_mut()) {
            rt::printf(c"console.timeEnd: Timer '%s' does not exist\n".p(), rt::va!(label.value_mut().c_str()));
            return;
        }
        let delta = TimeTicks::now().sub(it.arrow().second);
        rt::printf(c"console.timeEnd: %s, %f\n".p(), rt::va!(label.value_mut().c_str(), delta.in_milliseconds_f()));
        self.timers.erase_tree_iterator(it);
    }

    pub unsafe fn time_stamp(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return;
        }
        rt::object!(OptionalStringBasicString, label = get_timer_label(args));
        if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&label.base) {
            return;
        }
        let delta = TimeTicks::now().sub(self.origin);
        rt::printf(c"console.timeStamp: %s, %f\n".p(), rt::va!(label.value_mut().c_str(), delta.in_milliseconds_f()));
    }

    pub unsafe fn trace_console_call_arguments(&self, args: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return;
        }
        let i_isolate = self.isolate.cast::<isolate::Isolate>();
        i_isolate.print_stack(*stderr.p(), PrintStackMode::PrintStackConcise, AllowAllocation::new(true));
    }
}
