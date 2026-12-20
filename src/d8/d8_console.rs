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
use crate::include::v8_primitive::{String_, String__Utf8Value, Symbol};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfiler, CpuProfilingOptions, OutputStream, cpu_profile_source, kDebugNaming, kLazyLogging,
    kLeafNodeLineNumbers,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_DiscardedSamplesDelegate;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0, __optional_storage_base_string};
use crate::lib::__tree::{__tree_iterator_a414, __tree_node_60e9};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_string_TimeTicks};
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::AllowAllocationTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::d8::d8::{SafeUtf8Value, Shell};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::flags::flags::v8_flags;
use crate::src::utils::output_stream::{FileOutputStream, StringOutputStream};

pub unsafe fn WriteToFile(
    prefix: *const i8,
    file: *mut _IO_FILE,
    isolate: *mut Isolate,
    args: *const ConsoleCallArguments,
) -> bool {
    if !prefix.is_null() {
        rt::fprintf(file, c"%s: ".as_ptr(), rt::va!(prefix));
    }
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let mut i: i32 = 0;
    while i < ConsoleCallArguments::Length(args) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            if i > 0 {
                rt::fprintf(file, c" ".as_ptr(), rt::va!());
            }
            let mut arg = ConsoleCallArguments::op_index(args, i);
            let mut str_obj = Local::<String_>::new();
            if Value::IsSymbol(Local::<Value>::op_arrow(&raw const arg)) {
                arg = Symbol::Description(
                    Local::<Symbol>::op_arrow(&Local::<Symbol>::v8_Cast_T_416_d5435::<Value>(arg)),
                    isolate,
                );
            }
            if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
                &Value::ToString(Local::<Value>::op_arrow(&raw const arg), Isolate::GetCurrentContext(isolate)),
                &raw mut str_obj,
            ) {
                if TryCatch::HasCaught(try_catch) {
                    TryCatch::ReThrow(try_catch);
                }
                return false;
            }
            rt::local!(str_, String__Utf8Value);
            String__Utf8Value::ctor(str_, isolate, Local::<Value>::new_T_373::<String_>(str_obj));
            let _str = rt::guard(str_);
            let n = fwrite(
                String__Utf8Value::op_deref(str_) as *const rt::c_void,
                size_of::<i8>(),
                String__Utf8Value::length(str_),
                file,
            );
            if n != String__Utf8Value::length(str_) {
                rt::printf(c"Error in fwrite\n".as_ptr(), rt::va!());
                OS::ExitProcess(1);
            }
        }
        i = i.wrapping_add(1);
    }
    rt::fprintf(file, c"\n".as_ptr(), rt::va!());
    // Flush the file to avoid output to pile up in a buffer. Console output is
    // often used for timing, so it should appear as soon as the code is executed.
    fflush(file);
    true
}

pub static kCpuProfileOutputFilename: rt::Const<*const i8> = rt::Const::new(c"v8.prof".as_ptr());

pub unsafe fn GetTimerLabel(
    ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    args: *const ConsoleCallArguments,
) {
    if ConsoleCallArguments::Length(args) == 0 {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<8>(
            ret,
            c"default".as_ptr() as *const [i8; 8],
        );
        return;
    }
    rt::local!(label, SafeUtf8Value);
    SafeUtf8Value::ctor(label, ConsoleCallArguments::GetIsolate(args), ConsoleCallArguments::op_index(args, 0));
    let _label = rt::guard(label);
    if !SafeUtf8Value::to_bool(label) {
        *ret = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    {
        rt::temp!(t_1, string);
        string::ctor_i8_ptr(
            t_1.p(),
            SafeUtf8Value::op_deref(label),
            SafeUtf8Value::length(label),
            rt::zeroed!(allocator<i8>),
        );
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(ret, t_1.live());
    }
}

impl D8Console {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut ConsoleDelegate) = ConsoleDelegate::new();
        (*this).base.base.vptr = &raw const D8Console_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::ctor(
            this as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
        (*this).isolate_ = isolate;
        map_string_TimeTicks::ctor(&raw mut (*this).timers_);
        (*this).origin_ = TimeTicks::Now();
        (*this).profiler_ = std::ptr::null_mut::<CpuProfiler>();
        (*this).profiler_active_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const D8Console_VTABLE.0.0.slots as *const rt::Table;
        rt::check!((*this).profiler_.is_null(), V8_Fatal, c"!profiler_");
        map_string_TimeTicks::__Cr_dtor_10063(&raw mut (*this).timers_);
        ConsoleDelegate::dtor(this as *mut ConsoleDelegate);
    }

    pub unsafe fn DisposeProfiler(this: *mut Self) {
        if !(*this).profiler_.is_null() {
            if (*this).profiler_active_ {
                CpuProfiler::StopProfiling((*this).profiler_, String_::Empty((*this).isolate_));
                (*this).profiler_active_ = false;
            }
            CpuProfiler::Dispose((*this).profiler_);
            (*this).profiler_ = std::ptr::null_mut::<CpuProfiler>();
        }
    }

    pub unsafe fn Assert(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        // If no arguments given, the "first" argument is undefined which is
        // false-ish.
        if ConsoleCallArguments::Length(args) > 0
            && Value::BooleanValue(Local::<Value>::op_arrow(&ConsoleCallArguments::op_index(args, 0)), (*this).isolate_)
        {
            return;
        }
        if !WriteToFile(c"console.assert".as_ptr(), *stdout.p(), (*this).isolate_, args) {
            return;
        }
        Isolate::ThrowError_i8_array_ref::<22, 22>(
            (*this).isolate_,
            c"console.assert failed".as_ptr() as *const [i8; 22],
        );
    }

    pub unsafe fn Log(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<bool>(&mut WriteToFile(std::ptr::null::<i8>(), *stdout.p(), (*this).isolate_, args))];
    }

    pub unsafe fn Error(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<bool>(&mut WriteToFile(c"console.error".as_ptr(), *stderr.p(), (*this).isolate_, args))];
    }

    pub unsafe fn Warn(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<bool>(&mut WriteToFile(c"console.warn".as_ptr(), *stdout.p(), (*this).isolate_, args))];
    }

    pub unsafe fn Info(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<bool>(&mut WriteToFile(c"console.info".as_ptr(), *stdout.p(), (*this).isolate_, args))];
    }

    pub unsafe fn Debug(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<bool>(&mut WriteToFile(c"console.debug".as_ptr(), *stdout.p(), (*this).isolate_, args))];
    }

    pub unsafe fn Profile(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*this).profiler_.is_null() {
            (*this).profiler_ = CpuProfiler::New((*this).isolate_, kDebugNaming, kLazyLogging);
        }
        (*this).profiler_active_ = true;
        {
            rt::temp!(t_1, CpuProfilingOptions);
            CpuProfiler::StartProfiling_CpuProfilingOptions(
                (*this).profiler_,
                String_::Empty((*this).isolate_),
                {
                    CpuProfilingOptions::ctor_CpuProfilingMode(
                        t_1.p(),
                        kLeafNodeLineNumbers,
                        CpuProfilingOptions::kNoSampleLimit,
                        0,
                        MaybeLocal::<Context>::new(),
                        cpu_profile_source::kUnspecified,
                    );
                    t_1.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn ProfileEnd(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*this).profiler_.is_null() {
            return;
        }
        let profile = CpuProfiler::StopProfiling((*this).profiler_, String_::Empty((*this).isolate_));
        (*this).profiler_active_ = false;
        if profile.is_null() {
            return;
        }
        if Shell::HasOnProfileEndListener((*this).isolate_) {
            rt::local!(out, StringOutputStream);
            StringOutputStream::ctor(out);
            let _out = rt::guard(out);
            CpuProfile::Serialize(profile, out as *mut OutputStream, CpuProfile::kJSON);
            rt::local!(profile_str, string);
            StringOutputStream::str_(profile_str, out);
            let _profile_str = rt::guard(profile_str);
            // Triggering the listener may cause recursion into `ProfileEnd`. To avoid
            // use-after-free of `profile`, we delete it before triggering the
            // listener. To avoid use-after-free of `profiler_`, we also dispose it
            // before triggering the listener.
            CpuProfile::Delete(profile);
            Self::DisposeProfiler(this);
            {
                rt::temp!(t_1, string);
                Shell::TriggerOnProfileEndListener((*this).isolate_, {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), profile_str);
                    t_1.live()
                });
            }
        } else {
            rt::local!(out, FileOutputStream);
            FileOutputStream::ctor(out, *kCpuProfileOutputFilename.p());
            let _out_2 = rt::guard(out);
            CpuProfile::Serialize(profile, out as *mut OutputStream, CpuProfile::kJSON);
            CpuProfile::Delete(profile);
            // Currently the profiler does not work correctly if it is started and
            // stopped multiple times. One problem is that logged code gets cleared in
            // `StopProfiling`, but builtins only get logged in the constructor and are
            // therefore only available in the first profiling session.
            // TODO(ahaas): Either fix the profiler to support multiple sessions, or
            // introduce a CHECK that the profiler is only used once.
            Self::DisposeProfiler(this);
        }
    }

    pub unsafe fn Time(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::local!(label, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        GetTimerLabel(label, args);
        let _label = rt::guard(label);
        if !__optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*label).base.base.base.base.base) {
            return;
        }
        if !map_string_TimeTicks::try_emplace_TimeTicks(
            &raw mut (*this).timers_,
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label),
            &mut TimeTicks::Now(),
        )
        .second
        {
            rt::printf(
                c"console.time: Timer '%s' already exists\n".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label)
                )),
            );
        }
    }

    pub unsafe fn TimeLog(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::local!(label, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        GetTimerLabel(label, args);
        let _label = rt::guard(label);
        if !__optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*label).base.base.base.base.base) {
            return;
        }
        let it = map_string_TimeTicks::__Cr_find_string_ref_ad113(
            &raw mut (*this).timers_,
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label),
        );
        if __Cr_op_eq_T_T_414b9::<string, TimeTicks, __tree_node_60e9>(
            it,
            map_string_TimeTicks::end::<__tree_node_60e9>(&raw mut (*this).timers_),
        ) {
            rt::printf(
                c"console.timeLog: Timer '%s' does not exist\n".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label)
                )),
            );
            return;
        }
        let delta = TimeTicks::Now().base.op_sub_TimeTicks(
            (*__map_iterator::<__tree_iterator_a414>::__Cr_op_arrow_const_f7497(&raw const it)).second,
        );
        rt::printf(
            c"console.timeLog: %s, %f\n".as_ptr(),
            rt::va!(
                string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label)
                ),
                TimeDelta::InMillisecondsF(&raw const delta)
            ),
        );
    }

    pub unsafe fn TimeEnd(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::local!(label, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        GetTimerLabel(label, args);
        let _label = rt::guard(label);
        if !__optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*label).base.base.base.base.base) {
            return;
        }
        let it = map_string_TimeTicks::__Cr_find_string_ref_ad113(
            &raw mut (*this).timers_,
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label),
        );
        if __Cr_op_eq_T_T_414b9::<string, TimeTicks, __tree_node_60e9>(
            it,
            map_string_TimeTicks::end::<__tree_node_60e9>(&raw mut (*this).timers_),
        ) {
            rt::printf(
                c"console.timeEnd: Timer '%s' does not exist\n".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label)
                )),
            );
            return;
        }
        let delta = TimeTicks::Now().base.op_sub_TimeTicks(
            (*__map_iterator::<__tree_iterator_a414>::__Cr_op_arrow_const_f7497(&raw const it)).second,
        );
        rt::printf(
            c"console.timeEnd: %s, %f\n".as_ptr(),
            rt::va!(
                string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label)
                ),
                TimeDelta::InMillisecondsF(&raw const delta)
            ),
        );
        map_string_TimeTicks::__Cr_erase_T_91645(&raw mut (*this).timers_, it);
    }

    pub unsafe fn TimeStamp(this: *mut Self, args: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        rt::local!(label, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        GetTimerLabel(label, args);
        let _label = rt::guard(label);
        if !__optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*label).base.base.base.base.base) {
            return;
        }
        let delta = TimeTicks::Now().base.op_sub_TimeTicks((*this).origin_);
        rt::printf(
            c"console.timeStamp: %s, %f\n".as_ptr(),
            rt::va!(
                string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(label)
                ),
                TimeDelta::InMillisecondsF(&raw const delta)
            ),
        );
    }

    pub unsafe fn Trace_ConsoleCallArguments_ref(
        this: *mut Self,
        args: *const ConsoleCallArguments,
        p2: *const ConsoleContext,
    ) {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return;
        }
        let i_isolate = (*this).isolate_ as *mut crate::src::execution::isolate::Isolate;
        crate::src::execution::isolate::Isolate::PrintStack(
            i_isolate,
            *stderr.p(),
            crate::src::execution::isolate::Isolate::kPrintStackConcise,
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8Console_vtable {
    pub Trace: unsafe fn(*const D8Console, *mut Visitor),
    pub Debug: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Error: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Info: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Log: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Warn: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Dir: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub DirXml: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Table: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Trace_2: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Group: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupCollapsed: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupEnd: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Clear: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Count: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub CountReset: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Assert: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Profile: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub ProfileEnd: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Time: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeLog: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeEnd: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeStamp: unsafe fn(*mut D8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut D8Console),
    pub delete: unsafe fn(*mut D8Console),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct D8Console {
    pub base: ConsoleDelegate,
    pub isolate_: *mut Isolate,
    /// Start times for the named timers created with console.time('foo') calls.
    /// Calling console.time() and console.timeEnd() without an explicit timer
    /// name will use the 'default' timer (similar to what the browser does).
    /// See https://console.spec.whatwg.org/#timer-table for the specification.
    pub timers_: map_string_TimeTicks,
    /// Origin for the timer used by console.timeStamp() calls.
    pub origin_: TimeTicks,
    pub profiler_: *mut CpuProfiler,
    pub profiler_active_: bool,
}

pub static D8Console_VTABLE: rt::Const<(rt::VTable<D8Console_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: D8Console_vtable {
        Trace: D8Console::Trace,
        Debug: D8Console::Debug,
        Error: D8Console::Error,
        Info: D8Console::Info,
        Log: D8Console::Log,
        Warn: D8Console::Warn,
        Dir: |p0, p1, p2| unsafe { ConsoleDelegate::Dir(p0 as *mut ConsoleDelegate, p1, p2) },
        DirXml: |p0, p1, p2| unsafe { ConsoleDelegate::DirXml(p0 as *mut ConsoleDelegate, p1, p2) },
        Table: |p0, p1, p2| unsafe { ConsoleDelegate::Table(p0 as *mut ConsoleDelegate, p1, p2) },
        Trace_2: D8Console::Trace_ConsoleCallArguments_ref,
        Group: |p0, p1, p2| unsafe { ConsoleDelegate::Group(p0 as *mut ConsoleDelegate, p1, p2) },
        GroupCollapsed: |p0, p1, p2| unsafe { ConsoleDelegate::GroupCollapsed(p0 as *mut ConsoleDelegate, p1, p2) },
        GroupEnd: |p0, p1, p2| unsafe { ConsoleDelegate::GroupEnd(p0 as *mut ConsoleDelegate, p1, p2) },
        Clear: |p0, p1, p2| unsafe { ConsoleDelegate::Clear(p0 as *mut ConsoleDelegate, p1, p2) },
        Count: |p0, p1, p2| unsafe { ConsoleDelegate::Count(p0 as *mut ConsoleDelegate, p1, p2) },
        CountReset: |p0, p1, p2| unsafe { ConsoleDelegate::CountReset(p0 as *mut ConsoleDelegate, p1, p2) },
        Assert: D8Console::Assert,
        Profile: D8Console::Profile,
        ProfileEnd: D8Console::ProfileEnd,
        Time: D8Console::Time,
        TimeLog: D8Console::TimeLog,
        TimeEnd: D8Console::TimeEnd,
        TimeStamp: D8Console::TimeStamp,
        destroy: D8Console::dtor,
        delete: |p0| unsafe {
            D8Console::dtor(p0);
            GarbageCollected::<D8Console>::op_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl D8Console {
    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_D8Console(liveness_broker, self_) {
            return false;
        }
        Self::DisposeProfiler(self_);
        true
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn profiler(this: *const Self) -> *mut CpuProfiler { (*this).profiler_ }
}
