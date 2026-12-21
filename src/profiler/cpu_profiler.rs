// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/cpu-profiler-inl.h, src/profiler/cpu-profiler.cc, src/profiler/cpu-profiler.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_internal::KB;
use crate::include::v8_profiler::{
    CpuProfileDeoptFrame, CpuProfilingLoggingMode, CpuProfilingNamingMode, CpuProfilingOptions, CpuProfilingResult,
    CpuProfilingStatus, DiscardedSamplesDelegate,
};
use crate::include::v8_unwinder::{RegisterState, StateTag};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, lt_strong_ordering_2};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::unordered_map::eq;
use crate::lib::vector::vector;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::copies::lib::memory::make_unique_symbolizer;
use crate::src::copies::lib::unordered_map::unordered_multimap;
use crate::src::execution::frames::StackFrameIterator;
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData, SetCurrentIsolateScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{TaggedArrayBase, WeakArrayList};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::script::Script;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::union::MaybeObject;
use crate::src::profiler::circular_queue::SamplingCircularQueue246;
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryStorage, CpuProfile, CpuProfilesCollection, InstructionStreamMap,
};
use crate::src::profiler::profiler_listener::{CodeEventObserver, CodeEventObserverVtable, ProfilerListener};
use crate::src::profiler::profiler_stats::{ProfilerStats, ProfilerStatsReason};
use crate::src::profiler::symbolizer::{SymbolizedSample, Symbolizer};
use crate::src::profiler::tick_sample::{RecordCEntryFrame, TickSample};
use crate::src::profiler::weak_code_registry::WeakCodeRegistry;
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::allocation::{aligned_alloc_with_retry, aligned_free};
use crate::src::utils::locked_queue::LockedQueue;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventRecord {
    pub type_: CodeEventRecordType,
    pub order: u32,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeEventRecordType {
    NoEvent = 0,
    CodeCreation,
    CodeMove,
    CodeDisableOpt,
    CodeDeopt,
    ReportBuiltin,
    CodeDelete,
    NativeContextMove,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCreateEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub entry: Ptr<CodeEntry>,
    pub instruction_size: u32,
}

rt::derives!(CodeCreateEventRecord, base: CodeEventRecord);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeMoveEventRecord {
    pub base: CodeEventRecord,
    pub from_instruction_start: usize,
    pub to_instruction_start: usize,
}

rt::derives!(CodeMoveEventRecord, base: CodeEventRecord);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDisableOptEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub bailout_reason: Ptr<i8>,
}

rt::derives!(CodeDisableOptEventRecord, base: CodeEventRecord);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDeoptEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub deopt_reason: Ptr<i8>,
    pub deopt_id: i32,
    pub pc: usize,
    pub fp_to_sp_delta: i32,
    pub deopt_frames: Ptr<CpuProfileDeoptFrame>,
    pub deopt_frame_count: i32,
}

rt::derives!(CodeDeoptEventRecord, base: CodeEventRecord);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportBuiltinEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub instruction_size: u32,
    pub builtin: Builtin,
}

rt::derives!(ReportBuiltinEventRecord, base: CodeEventRecord);

/// Signals that a native context's address has changed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextMoveEventRecord {
    pub base: CodeEventRecord,
    pub from_address: usize,
    pub to_address: usize,
}

rt::derives!(NativeContextMoveEventRecord, base: CodeEventRecord);

/// A record type for sending samples from the main thread/signal handler to the
/// profiling thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TickSampleEventRecord {
    pub order: u32,
    pub sample: TickSample,
}

impl TickSampleEventRecord {
    /// The parameterless constructor is used when we dequeue data from
    /// the ticks buffer.
    #[inline]
    pub unsafe fn construct(&self) { self.sample.construct(); }

    #[inline]
    pub unsafe fn construct_with_order(&self, order: u32) {
        self.m().order = order;
        self.sample.construct();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDeleteEventRecord {
    pub base: CodeEventRecord,
    pub entry: Ptr<CodeEntry>,
}

rt::derives!(CodeDeleteEventRecord, base: CodeEventRecord);

/// A record type for sending code events (e.g. create, move, delete) to the
/// profiling thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventsContainer {
    pub code_deopt_event_record: CodeDeoptEventRecord,
}

impl CodeEventsContainer {
    #[inline(always)]
    pub unsafe fn generic(&self) -> Ptr<CodeEventRecord> {
        Ptr::new(&raw const self.code_deopt_event_record as *mut CodeEventRecord)
    }

    #[inline(always)]
    pub unsafe fn code_create_event_record(&self) -> Ptr<CodeCreateEventRecord> {
        Ptr::new(&raw const self.code_deopt_event_record as *mut CodeCreateEventRecord)
    }

    #[inline(always)]
    pub unsafe fn code_move_event_record(&self) -> Ptr<CodeMoveEventRecord> {
        Ptr::new(&raw const self.code_deopt_event_record as *mut CodeMoveEventRecord)
    }

    #[inline(always)]
    pub unsafe fn code_disable_opt_event_record(&self) -> Ptr<CodeDisableOptEventRecord> {
        Ptr::new(&raw const self.code_deopt_event_record as *mut CodeDisableOptEventRecord)
    }

    #[inline(always)]
    pub unsafe fn report_builtin_event_record(&self) -> Ptr<ReportBuiltinEventRecord> {
        Ptr::new(&raw const self.code_deopt_event_record as *mut ReportBuiltinEventRecord)
    }

    #[inline(always)]
    pub unsafe fn code_delete_event_record(&self) -> Ptr<CodeDeleteEventRecord> {
        Ptr::new(&raw const self.code_deopt_event_record as *mut CodeDeleteEventRecord)
    }

    #[inline(always)]
    pub unsafe fn native_context_move_event_record(&self) -> Ptr<NativeContextMoveEventRecord> {
        Ptr::new(&raw const self.code_deopt_event_record as *mut NativeContextMoveEventRecord)
    }
}

impl CodeEventsContainer {
    #[inline]
    pub unsafe fn construct(&self, type_: CodeEventRecordType) { self.generic().m().type_ = type_; }
}

/// Maintains the number of active CPU profilers in an isolate, and routes
/// logging to a given ProfilerListener.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingScope {
    pub isolate: Ptr<Isolate>,
    pub listener: Ptr<ProfilerListener>,
}

#[cfg(not(feature = "libv8.so"))]
/// This class implements both the profile events processor thread and
/// methods called by event producers: VM and stack sampler threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerEventsProcessor {
    pub base_thread: Thread,
    pub base_code_event_observer: CodeEventObserver,
    pub symbolizer: Ptr<Symbolizer>,
    pub code_observer: Ptr<ProfilerCodeObserver>,
    pub profiles: Ptr<CpuProfilesCollection>,
    pub running: AtomicBool,
    pub running_cond: ConditionVariable,
    pub running_mutex: Mutex,
    pub events_buffer: LockedQueue<CodeEventsContainer>,
    pub ticks_from_vm_buffer: LockedQueue<TickSampleEventRecord>,
    pub last_code_event_id: atomic<u32, __atomic_base<u32>>,
    pub last_processed_code_event_id: u32,
    pub isolate: Ptr<Isolate>,
    pub sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
}

rt::derives!(ProfilerEventsProcessor, base_thread: Thread);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SampleProcessingResult {
    OneSampleProcessed,
    FoundSampleForNextCodeEvent,
    NoSamplesInQueue,
}

impl ProfilerEventsProcessor {
    #[inline(always)]
    pub unsafe fn dyn_set_sampling_interval(&self, p1: TimeDelta) {
        ((*self.p().cast::<Ptr<ProfilerEventsProcessorVtable>>()).set_sampling_interval)(
            self.p().raw(),
            rt::same_bytes(p1),
        )
    }

    #[inline]
    pub unsafe fn set_sampling_interval(&self, p1: TimeDelta) {}
}

impl SampleProcessingResult {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NoSamplesInQueue as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerEventsProcessorVtable {
    pub destroy: unsafe fn(*mut ProfilerEventsProcessor),
    pub delete: unsafe fn(*mut ProfilerEventsProcessor),
    pub run: unsafe fn(*mut ProfilerEventsProcessor),
    pub notify_started_and_dispatch: unsafe fn(*mut ProfilerEventsProcessor),
    pub dispatch: unsafe fn(*mut ProfilerEventsProcessor),
    pub code_event_handler: unsafe fn(*mut ProfilerEventsProcessor, *const CodeEventsContainer),
    pub set_sampling_interval: unsafe fn(*mut ProfilerEventsProcessor, usize),
    pub process_one_sample: unsafe fn(*mut ProfilerEventsProcessor) -> u32,
}

pub static PROFILER_EVENTS_PROCESSOR_VTABLE: rt::Const<(
    rt::VTable<ProfilerEventsProcessorVtable>,
    rt::VTable<CodeEventObserverVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProfilerEventsProcessorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| rt::pure_virtual(),
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
            code_event_handler: |p0, p1| unsafe { (*p0).code_event_handler(Ptr::new(p1)) },
            set_sampling_interval: |p0, p1| unsafe { (*p0).set_sampling_interval(rt::same_bytes(p1)) },
            process_one_sample: |p0| rt::pure_virtual(),
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ProfilerEventsProcessor, base_code_event_observer) as isize),
        type_info: ptr::null(),
        slots: CodeEventObserverVtable {
            code_event_handler: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                    .cast::<ProfilerEventsProcessor>()
                    .code_event_handler(Ptr::new(p1))
            },
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                    .cast::<ProfilerEventsProcessor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                    .cast::<ProfilerEventsProcessor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                        .cast::<rt::c_void>(),
                );
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingEventsProcessor {
    pub base: ProfilerEventsProcessor,
    pub ticks_buffer: SamplingCircularQueue246,
    pub sampler: unique_ptr<Sampler, default_delete<Sampler>>,
    /// Samples & code events processing period.
    pub period: TimeDelta,
    /// Whether or not busy-waiting is used for
    /// low sampling intervals on Windows.
    pub use_precise_sampling: bool,
}

rt::derives!(SamplingEventsProcessor, base: ProfilerEventsProcessor);

impl SamplingEventsProcessor {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn sampler(&self) -> Ptr<Sampler> { self.sampler.get() }

    #[inline]
    pub unsafe fn period(&self) -> TimeDelta { self.period }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingEventsProcessorVtable {
    pub destroy: unsafe fn(*mut SamplingEventsProcessor),
    pub delete: unsafe fn(*mut SamplingEventsProcessor),
    pub run: unsafe fn(*mut SamplingEventsProcessor),
    pub notify_started_and_dispatch: unsafe fn(*mut SamplingEventsProcessor),
    pub dispatch: unsafe fn(*mut SamplingEventsProcessor),
    pub code_event_handler: unsafe fn(*mut SamplingEventsProcessor, *const CodeEventsContainer),
    pub set_sampling_interval: unsafe fn(*mut SamplingEventsProcessor, usize),
    pub process_one_sample: unsafe fn(*mut SamplingEventsProcessor) -> u32,
}

pub static SAMPLING_EVENTS_PROCESSOR_VTABLE: rt::Const<(
    rt::VTable<SamplingEventsProcessorVtable>,
    rt::VTable<CodeEventObserverVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SamplingEventsProcessorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                SamplingEventsProcessor::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
            code_event_handler: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ProfilerEventsProcessor).code_event_handler(Ptr::new(p1))
            },
            set_sampling_interval: |p0, p1| unsafe { (*p0).set_sampling_interval(rt::same_bytes(p1)) },
            process_one_sample: |p0| unsafe { (*p0).process_one_sample() as u32 },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SamplingEventsProcessor, base.base_code_event_observer) as isize),
        type_info: ptr::null(),
        slots: CodeEventObserverVtable {
            code_event_handler: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                    .cast::<ProfilerEventsProcessor>()
                    .code_event_handler(Ptr::new(p1))
            },
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SamplingEventsProcessor, base.base_code_event_observer))
                    .cast::<SamplingEventsProcessor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SamplingEventsProcessor, base.base_code_event_observer))
                    .cast::<SamplingEventsProcessor>()
                    .destroy();
                SamplingEventsProcessor::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SamplingEventsProcessor, base.base_code_event_observer))
                        .cast(),
                );
            },
        },
    },
));

/// Builds and maintains an InstructionStreamMap tracking code objects on the VM
/// heap. While alive, logs generated code, callbacks, and builtins from the
/// isolate. Redirects events to the profiler events processor when present.
/// CodeEntry lifetime is associated with the given CodeEntryStorage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerCodeObserver {
    pub base: CodeEventObserver,
    pub isolate: Ptr<Isolate>,
    pub code_entries: Ptr<CodeEntryStorage>,
    pub code_map: InstructionStreamMap,
    pub weak_code_registry: WeakCodeRegistry,
    pub processor: Ptr<ProfilerEventsProcessor>,
}

rt::derives!(ProfilerCodeObserver, base: CodeEventObserver);

impl ProfilerCodeObserver {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProfilerCodeObserverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROFILER_CODE_OBSERVER_VTABLE));
        self.weak_code_registry.destroy();
        self.code_map.destroy();
        CodeEventObserver::destroy(self);
    }

    #[inline]
    pub unsafe fn code_entries(&self) -> Ptr<CodeEntryStorage> { self.code_entries }

    #[inline]
    pub unsafe fn instruction_stream_map(&self) -> Ptr<InstructionStreamMap> { self.code_map.p() }

    #[inline]
    pub unsafe fn weak_code_registry(&self) -> Ptr<WeakCodeRegistry> { self.weak_code_registry.p() }

    /// Redirects code events to be enqueued on the given events processor.
    #[inline]
    pub unsafe fn set_processor(&self, processor: Ptr<ProfilerEventsProcessor>) { self.m().processor = processor; }

    /// Stops redirection of code events onto an events processor.
    #[inline]
    pub unsafe fn clear_processor(&self) { self.m().processor = Ptr::null(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerCodeObserverVtable {
    pub code_event_handler: unsafe fn(*mut ProfilerCodeObserver, *const CodeEventsContainer),
    pub destroy: unsafe fn(*mut ProfilerCodeObserver),
    pub delete: unsafe fn(*mut ProfilerCodeObserver),
}

impl rt::Destroy for ProfilerCodeObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfilerCodeObserver) { ProfilerCodeObserver::destroy(&*this) }
}

pub static PROFILER_CODE_OBSERVER_VTABLE: rt::Const<(rt::VTable<ProfilerCodeObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProfilerCodeObserverVtable {
            code_event_handler: |p0, p1| unsafe { (*p0).code_event_handler(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
/// The CpuProfiler is a sampling CPU profiler for JS frames. It corresponds to
/// v8::CpuProfiler at the API level. It spawns an additional thread which is
/// responsible for triggering samples and then symbolizing the samples with
/// function names. To symbolize on a background thread, the profiler copies
/// metadata about generated code off-heap.
///
/// Sampling is done using posix signals (except on Windows). The profiling
/// thread sends a signal to the main thread, based on a timer. The signal
/// handler can interrupt the main thread between any arbitrary instructions.
/// This means we are very careful about reading stack values during the signal
/// handler as we could be in the middle of an operation that is modifying the
/// stack.
///
/// The story on Windows is similar except we use thread suspend and resume.
///
/// Samples are passed to the profiling thread via a circular buffer. The
/// profiling thread symbolizes the samples by looking up the code pointers
/// against its own list of code objects. The profiling thread also listens for
/// code creation/move/deletion events (from the GC), to maintain its list of
/// code objects accurately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfiler {
    pub isolate: Ptr<Isolate>,
    pub naming_mode: CpuProfilingNamingMode,
    pub logging_mode: CpuProfilingLoggingMode,
    pub use_precise_sampling: bool,
    pub sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    /// Sampling interval to which per-profile sampling intervals will be clamped
    /// to a multiple of, or used as the default if unspecified.
    pub base_sampling_interval: TimeDelta,
    /// Storage for CodeEntry objects allocated by the profiler. May live for
    /// multiple profiling sessions, independent of heap listener state.
    pub code_entries: CodeEntryStorage,
    pub code_observer: unique_ptr<ProfilerCodeObserver, default_delete<ProfilerCodeObserver>>,
    pub profiles: unique_ptr<CpuProfilesCollection, default_delete<CpuProfilesCollection>>,
    pub symbolizer: unique_ptr<Symbolizer, default_delete<Symbolizer>>,
    pub processor: unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>,
    pub profiler_listener: unique_ptr<ProfilerListener, default_delete<ProfilerListener>>,
    pub profiling_scope: unique_ptr<ProfilingScope, default_delete<ProfilingScope>>,
    pub is_profiling: bool,
}

impl CpuProfiler {
    #[inline]
    pub unsafe fn sampling_interval(&self) -> TimeDelta { self.base_sampling_interval }

    #[inline]
    pub unsafe fn symbolizer(&self) -> Ptr<Symbolizer> { self.symbolizer.get() }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn processor(&self) -> Ptr<ProfilerEventsProcessor> { self.processor.get() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn code_entries(&self) -> Ptr<CodeEntryStorage> { self.code_entries.p() }

    #[inline]
    pub unsafe fn profiler_listener_for_test(&self) -> Ptr<ProfilerListener> { self.profiler_listener.get() }

    #[inline]
    pub unsafe fn code_map_for_test(&self) -> Ptr<InstructionStreamMap> { self.code_observer.instruction_stream_map() }
}

impl rt::Destroy for CpuProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfiler) { CpuProfiler::destroy(&*this) }
}

impl CodeCreateEventRecord {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn update_code_map(&self, instruction_stream_map: Ptr<InstructionStreamMap>) {
        instruction_stream_map.add_code(self.instruction_start, self.entry, self.instruction_size);
    }
}

impl CodeMoveEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(&self, instruction_stream_map: Ptr<InstructionStreamMap>) {
        instruction_stream_map.move_code(self.from_instruction_start, self.to_instruction_start);
    }
}

impl CodeDisableOptEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(&self, instruction_stream_map: Ptr<InstructionStreamMap>) {
        let entry = instruction_stream_map.find_entry(self.instruction_start, Ptr::null());
        if !entry.is_null() {
            entry.set_bailout_reason(self.bailout_reason);
        }
    }
}

impl CodeDeoptEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(&self, instruction_stream_map: Ptr<InstructionStreamMap>) {
        let entry = instruction_stream_map.find_entry(self.instruction_start, Ptr::null());
        if !entry.is_null() {
            rt::scoped!(vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>, frames_vector = vector::with_first_first(self.deopt_frames, self.deopt_frames.offset(self.deopt_frame_count as isize)));
            entry.set_deopt_info(
                self.deopt_reason,
                self.deopt_id,
                Ptr::to(&mut rt::scoped(vector::new_move(frames_vector.p())).0),
            );
        }
        if !self.deopt_frames.is_null() {
            rt::operator_delete_array(self.deopt_frames.cast::<rt::c_void>());
        }
    }
}

impl ReportBuiltinEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(&self, instruction_stream_map: Ptr<InstructionStreamMap>) {
        let mut entry = instruction_stream_map.find_entry(self.instruction_start, Ptr::null());
        if !entry.is_null() {
            entry.set_builtin_id(self.builtin);
            return;
        }
        if self.builtin == builtin::JSToWasmWrapper {
            // Make sure to add the generic js-to-wasm wrapper builtin, because that
            // one is supposed to show up in profiles.
            entry = CodeEntryStorage::create::<11>(CodeTag::Builtin, Ptr::new(rt::literal(b"js-to-wasm\0")));
            instruction_stream_map.add_code(self.instruction_start, entry, self.instruction_size);
        }
        if self.builtin == builtin::WasmToJsWrapperCSA {
            // Make sure to add the generic wasm-to-js wrapper builtin, because that
            // one is supposed to show up in profiles.
            entry = CodeEntryStorage::create::<11>(CodeTag::Builtin, Ptr::new(rt::literal(b"wasm-to-js\0")));
            instruction_stream_map.add_code(self.instruction_start, entry, self.instruction_size);
        }
    }
}

impl SamplingEventsProcessor {
    /// Tick sample events are filled directly in the buffer of the circular
    /// queue (because the structure is of fixed width, but usually not all
    /// stack frame entries are filled.) This method returns a pointer to the
    /// next record of the buffer.
    /// These methods are not thread-safe and should only ever be called by one
    /// producer (from CpuSampler::sample_stack()). For testing, use add_sample.
    #[inline]
    pub unsafe fn start_tick_sample(&self) -> Ptr<TickSample> {
        let address = self.ticks_buffer.start_enqueue().cast::<rt::c_void>();
        if address.is_null() {
            return Ptr::null();
        }
        let evt = address.cast::<TickSampleEventRecord>();
        evt.construct_with_order(self.last_code_event_id.to_value());
        evt.sample.p()
    }
}

impl CodeDeleteEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(&self, instruction_stream_map: Ptr<InstructionStreamMap>) {
        let removed = instruction_stream_map.remove_code(self.entry);
        check!(removed, c"removed");
    }
}

impl SamplingEventsProcessor {
    #[inline]
    pub unsafe fn finish_tick_sample(&self) { self.ticks_buffer.finish_enqueue(); }
}

pub const PROFILER_STACK_SIZE: i32 = 256 * KB;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuSampler {
    pub base: Sampler,
    pub processor: Ptr<SamplingEventsProcessor>,
    pub per_thread_data: Ptr<PerIsolateThreadData>,
}

rt::derives!(CpuSampler, base: Sampler);

impl CpuSampler {
    #[inline]
    pub unsafe fn destroy(&self) { Sampler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, processor: Ptr<SamplingEventsProcessor>) {
        Sampler::construct(self, isolate.cast());
        self.m().vptr = Ptr::new(rt::table!(CPU_SAMPLER_VTABLE));
        self.m().processor = processor;
        self.m().per_thread_data = isolate.find_per_thread_data_for_this_thread();
    }

    #[inline]
    pub unsafe fn sample_stack(&self, regs: Ptr<RegisterState>) {
        let isolate = self.isolate().cast::<Isolate>();
        if isolate.was_locker_ever_used()
            && (!isolate.thread_manager().is_locked_by_thread(self.per_thread_data.thread_id())
                || !self.per_thread_data.thread_state().is_null())
        {
            ProfilerStats::instance().add_reason(ProfilerStatsReason::IsolateNotLocked);
            return;
        }
        let sample = self.processor.start_tick_sample();
        if sample.is_null() {
            ProfilerStats::instance().add_reason(ProfilerStatsReason::TickBufferFull);
            return;
        }
        // Every bailout up until here resulted in a dropped sample. From now on,
        // the sample is created in the buffer.
        sample.init(
            isolate,
            regs,
            RecordCEntryFrame::IncludeCEntryFrame,
            /* update_stats */ true,
            /* use_simulator_reg_state */ true,
            self.processor.period(),
            optional_2::from_nullopt_t(/* trace_id */ NULLOPT),
            self.processor.extract_sample_context(),
        );
        if self.is_counting_samples && !sample.timestamp.is_null() {
            if matches!(sample.state, StateTag::JS) {
                self.m().js_sample_count = self.js_sample_count.wrapping_add(1);
            }
            if matches!(sample.state, StateTag::EXTERNAL) {
                self.m().external_sample_count = self.external_sample_count.wrapping_add(1);
            }
        }
        self.processor.finish_tick_sample();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuSamplerVtable {
    pub destroy: unsafe fn(*mut CpuSampler),
    pub delete: unsafe fn(*mut CpuSampler),
    pub sample_stack: unsafe fn(*mut CpuSampler, *const RegisterState),
}

pub static CPU_SAMPLER_VTABLE: rt::Const<(rt::VTable<CpuSamplerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CpuSamplerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        sample_stack: |p0, p1| unsafe { (*p0).sample_stack(Ptr::new(p1)) },
    },
},));

impl ProfilingScope {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, listener: Ptr<ProfilerListener>) {
        self.m().isolate = isolate;
        self.m().listener = listener;
        let mut profiler_count = self.isolate.num_cpu_profilers();
        profiler_count = profiler_count.wrapping_add(1);
        self.isolate.set_num_cpu_profilers(profiler_count);
        self.isolate.set_is_profiling(true);
        get_wasm_engine().enable_code_logging(self.isolate);
        check!(self.isolate.logger().add_listener(self.listener.cast()), c"isolate_->logger()->AddListener(listener_)");
        let file_logger = self.isolate.v8_file_logger();
        // Populate the ProfilerCodeObserver with the initial functions and
        // callbacks on the heap.
        rt::dcheck!(self.isolate.heap_mut().has_been_set_up());
        if !V8_FLAGS.prof_browser_mode.to_value() {
            file_logger.log_code_objects();
        }
        file_logger.log_compiled_functions(true);
        file_logger.log_accessor_callbacks();
    }

    pub unsafe fn destroy(&self) {
        check!(
            self.isolate.logger().remove_listener(self.listener.cast()),
            c"isolate_->logger()->RemoveListener(listener_)"
        );
        let mut profiler_count = self.isolate.num_cpu_profilers();
        rt::dcheck!(profiler_count > 0);
        profiler_count = profiler_count.wrapping_sub(1);
        self.isolate.set_num_cpu_profilers(profiler_count);
        if profiler_count == 0 {
            self.isolate.set_is_profiling(false);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ProfilerEventsProcessor {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        symbolizer: Ptr<Symbolizer>,
        code_observer: Ptr<ProfilerCodeObserver>,
        profiles: Ptr<CpuProfilesCollection>,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"v8:ProfEvntProc".p(), PROFILER_STACK_SIZE)));
        *rt::base_after!(self.p(), Thread, CodeEventObserver).m() = CodeEventObserver::new();
        self.m().vptr = Ptr::new(rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE));
        self.m().base_code_event_observer.vptr = Ptr::new(rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE, 1));
        self.m().symbolizer = symbolizer;
        self.m().code_observer = code_observer;
        self.m().profiles = profiles;
        self.m().running = AtomicBool::from_value(true);
        self.running_cond.construct();
        self.running_mutex.construct();
        self.events_buffer.construct();
        self.ticks_from_vm_buffer.construct_tick_sample_event_record();
        self.m().last_code_event_id = atomic::<u32, __atomic_base<u32>>::from_value(0);
        self.m().last_processed_code_event_id = 0;
        self.m().isolate = isolate;
        self.m().sample_context_extractor = sample_context_extractor;
        // DCHECK(!code_observer->processor());
        self.code_observer.set_processor(self.p());
    }
}

impl SamplingEventsProcessor {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        symbolizer: Ptr<Symbolizer>,
        code_observer: Ptr<ProfilerCodeObserver>,
        profiles: Ptr<CpuProfilesCollection>,
        period: TimeDelta,
        use_precise_sampling: bool,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        ProfilerEventsProcessor::construct(
            self,
            isolate,
            symbolizer,
            code_observer,
            profiles,
            sample_context_extractor,
        );
        self.m().vptr = Ptr::new(rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE));
        self.m().base_code_event_observer.vptr = Ptr::new(rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE, 1));
        self.ticks_buffer.construct();
        let p = rt::operator_new(size_of::<CpuSampler>()).cast::<CpuSampler>();
        p.construct(isolate, self.p());
        self.m().sampler = unique_ptr::<Sampler, default_delete<Sampler>>::with_ptr(p.cast());
        self.m().period = period;
        self.m().use_precise_sampling = use_precise_sampling;
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        check!(
            hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox(),
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        self.sampler.start();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE));
        self.m().base_code_event_observer.vptr = Ptr::new(rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE, 1));
        self.sampler.stop();
        self.sampler.destroy::<(), (), (), ()>();
        ProfilerEventsProcessor::destroy(self);
    }
}

impl ProfilerEventsProcessor {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProfilerEventsProcessorVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE));
        self.m().base_code_event_observer.vptr = Ptr::new(rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE, 1));
        // DCHECK_EQ(code_observer->processor(), this);
        self.code_observer.clear_processor();
        self.ticks_from_vm_buffer.destroy_2();
        self.events_buffer.destroy_2();
        self.running_mutex.destroy();
        self.running_cond.destroy();
        rt::base_after!(self.p(), Thread, CodeEventObserver).destroy();
        Thread::destroy(self);
    }

    pub unsafe fn extract_sample_context(&self) -> Ptr<rt::c_void> {
        if self.sample_context_extractor.is_none() {
            return Ptr::null();
        }
        Ptr::new(rt::known(self.sample_context_extractor)(self.isolate.raw() as *mut v8_isolate::Isolate))
    }

    pub unsafe fn enqueue(&self, event: Ptr<CodeEventsContainer>) {
        event.generic().m().order = self.last_code_event_id.inc();
        self.events_buffer.enqueue_2(*event);
    }

    pub unsafe fn add_deopt_stack(&self, from: usize, fp_to_sp_delta: i32) {
        rt::local!(record = TickSampleEventRecord::construct_with_order(self.last_code_event_id.to_value()));
        rt::object!(regs = RegisterState::construct());
        let fp = Isolate::c_entry_fp(self.isolate.thread_local_top_mut());
        regs.m().sp = Ptr::new(fp.wrapping_sub(fp_to_sp_delta as usize) as *mut rt::c_void);
        regs.m().fp = Ptr::new(fp as *mut rt::c_void);
        regs.m().pc = Ptr::new(from as *mut rt::c_void);
        record.sample.init(
            self.isolate,
            regs,
            RecordCEntryFrame::SkipCEntryFrame,
            /* update_stats */ false,
            /* use_simulator_reg_state */ false,
            TimeDelta::new(),
            optional_2::from_nullopt_t(/* trace_id */ NULLOPT),
            self.extract_sample_context(),
        );
        self.ticks_from_vm_buffer.enqueue(*record);
    }

    /// Puts current stack into the tick sample events buffer.
    pub unsafe fn add_current_stack(&self, update_stats: bool, trace_id: optional_2<usize>) {
        rt::local!(record = TickSampleEventRecord::construct_with_order(self.last_code_event_id.to_value()));
        rt::object!(regs = RegisterState::construct());
        rt::local!(
            it = StackFrameIterator::construct_with_thread_local_top(self.isolate, self.isolate.thread_local_top_mut())
        );
        if !it.done() {
            let frame = it.frame();
            regs.m().sp = Ptr::new(frame.sp() as *mut rt::c_void);
            regs.m().fp = Ptr::new(frame.fp() as *mut rt::c_void);
            regs.m().pc = Ptr::new(frame.pc() as *mut rt::c_void);
        }
        record.sample.init(
            self.isolate,
            regs,
            RecordCEntryFrame::SkipCEntryFrame,
            update_stats,
            /* use_simulator_reg_state */ false,
            TimeDelta::new(),
            trace_id,
            self.extract_sample_context(),
        );
        self.ticks_from_vm_buffer.enqueue(*record);
    }

    /// Add a sample into the tick sample events buffer. Used for testing.
    pub unsafe fn add_sample(&self, sample: TickSample) {
        rt::local!(record = TickSampleEventRecord::construct_with_order(self.last_code_event_id.to_value()));
        record.m().sample = sample;
        self.ticks_from_vm_buffer.enqueue(*record);
    }

    pub unsafe fn stop_synchronously(&self) {
        let mut expected = true;
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
            &self.running,
            expected.p(),
            false,
            MEMORY_ORDER_RELAXED,
        ) {
            return;
        }
        {
            let _guard = rt::scoped(MutexGuard::new(self.running_mutex.p()));
            self.running_cond.notify_one();
        }
        self.join();
    }

    /// Called from events processing thread (Run() method.)
    pub unsafe fn process_code_event(&self) -> bool {
        rt::local!(record = CodeEventsContainer::construct(CodeEventRecordType::NoEvent));
        if self.events_buffer.dequeue_ptr(record) {
            if matches!(record.generic().type_, CodeEventRecordType::NativeContextMove) {
                let nc_record: Ptr<NativeContextMoveEventRecord> = record.native_context_move_event_record();
                self.profiles
                    .update_native_context_address_for_current_profiles(nc_record.from_address, nc_record.to_address);
            } else {
                self.code_observer.code_event_handler_internal(record);
            }
            self.m().last_processed_code_event_id = record.generic().order;
            return true;
        }
        false
    }

    pub unsafe fn code_event_handler(&self, evt_rec: Ptr<CodeEventsContainer>) {
        match evt_rec.generic().type_ {
            CodeEventRecordType::CodeCreation
            | CodeEventRecordType::CodeMove
            | CodeEventRecordType::CodeDisableOpt
            | CodeEventRecordType::CodeDelete
            | CodeEventRecordType::NativeContextMove => {
                self.enqueue(evt_rec);
            }
            CodeEventRecordType::CodeDeopt => {
                let rec = evt_rec.code_deopt_event_record.p();
                let pc = rec.pc;
                let fp_to_sp_delta = rec.fp_to_sp_delta;
                self.enqueue(evt_rec);
                self.add_deopt_stack(pc, fp_to_sp_delta);
            }
            CodeEventRecordType::NoEvent | CodeEventRecordType::ReportBuiltin => {
                unreachable!();
            }
        }
    }
}

impl SamplingEventsProcessor {
    pub unsafe fn symbolize_and_add_to_profiles(&self, record: Ptr<TickSampleEventRecord>) {
        let tick_sample = record.sample.p();
        rt::object!(SymbolizedSample, symbolized = self.symbolizer.symbolize_tick_sample(tick_sample));
        self.profiles.add_path_to_current_profiles(
            tick_sample.timestamp,
            symbolized.stack_trace.p(),
            symbolized.src_pos,
            tick_sample.update_stats,
            tick_sample.sampling_interval,
            tick_sample.state,
            tick_sample.embedder_state,
            tick_sample.context.raw() as usize,
            tick_sample.embedder_context.raw() as usize,
            tick_sample.trace_id,
            tick_sample.sample_context,
        );
    }

    pub unsafe fn process_one_sample(&self) -> SampleProcessingResult {
        rt::local!(record1 = TickSampleEventRecord::construct());
        if self.ticks_from_vm_buffer.peek(record1) && record1.order == self.last_processed_code_event_id {
            rt::local!(record = TickSampleEventRecord::construct());
            self.ticks_from_vm_buffer.dequeue_ptr(record);
            self.symbolize_and_add_to_profiles(record);
            return SampleProcessingResult::OneSampleProcessed;
        }
        let record = self.ticks_buffer.peek();
        if record.is_null() {
            if self.ticks_from_vm_buffer.is_empty() {
                return SampleProcessingResult::NoSamplesInQueue;
            }
            return SampleProcessingResult::FoundSampleForNextCodeEvent;
        }
        if record.order != self.last_processed_code_event_id {
            return SampleProcessingResult::FoundSampleForNextCodeEvent;
        }
        self.symbolize_and_add_to_profiles(record);
        self.ticks_buffer.remove();
        SampleProcessingResult::OneSampleProcessed
    }

    pub unsafe fn run(&self) {
        // Set the current isolate such that trusted pointer tables etc are available.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.isolate));
        let _guard = rt::scoped(MutexGuard::new(self.running_mutex.p()));
        while AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.running, MEMORY_ORDER_RELAXED) {
            let next_sample_time = TimeTicks::now().add(self.period);
            let mut now = TimeTicks::new();
            let mut result = SampleProcessingResult::OneSampleProcessed;
            // Keep processing existing events until we need to do next sample
            // or the ticks buffer is empty.
            loop {
                result = self.process_one_sample();
                if matches!(result, SampleProcessingResult::FoundSampleForNextCodeEvent) {
                    // All ticks of the current last_processed_code_event_id are
                    // processed, proceed to the next code event.
                    self.process_code_event();
                }
                now = TimeTicks::now();
                if !(!matches!(result, SampleProcessingResult::NoSamplesInQueue)
                    && lt_strong_ordering_2(now.cmp(next_sample_time.base), CmpUnspecifiedParam { _empty: 0 }))
                {
                    break;
                }
            }
            if gt_strong_ordering_2(next_sample_time.cmp(now.base), CmpUnspecifiedParam { _empty: 0 }) {
                // Allow another thread to interrupt the delay between samples in the
                // event of profiler shutdown.
                while lt_strong_ordering_2(now.cmp(next_sample_time.base), CmpUnspecifiedParam { _empty: 0 })
                    && self.running_cond.wait_for(self.running_mutex.p(), Ptr::to(&mut next_sample_time.sub(now)))
                {
                    // If true was returned, we got interrupted before the timeout
                    // elapsed. If this was not due to a change in running state, a
                    // spurious wakeup occurred (thus we should continue to wait).
                    if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.running, MEMORY_ORDER_RELAXED)
                    {
                        break;
                    }
                    now = TimeTicks::now();
                }
            }
            // Schedule next sample.
            self.sampler.do_sample();
        }
        // Process remaining tick events.
        loop {
            let mut result = SampleProcessingResult::OneSampleProcessed;
            loop {
                result = self.process_one_sample();
                if !matches!(result, SampleProcessingResult::OneSampleProcessed) {
                    break;
                }
            }
            if !self.process_code_event() {
                break;
            }
        }
    }

    pub unsafe fn set_sampling_interval(&self, period: TimeDelta) {
        if self.period.eq(period) {
            return;
        }
        self.stop_synchronously();
        self.m().period = period;
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.running, true, MEMORY_ORDER_RELAXED);
        check!(self.start_synchronously(), c"StartSynchronously()");
    }

    /// SamplingCircularQueue has stricter alignment requirements than a normal new
    /// can fulfil, so we need to provide our own new/delete here.
    pub unsafe fn operator_new(size: usize) -> Ptr<rt::c_void> { aligned_alloc_with_retry(size, align_of::<Self>()) }

    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) { aligned_free(ptr); }
}

impl ProfilerCodeObserver {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, storage: Ptr<CodeEntryStorage>) {
        *self.p().cast::<CodeEventObserver>().m() = CodeEventObserver::new();
        self.m().vptr = Ptr::new(rt::table!(PROFILER_CODE_OBSERVER_VTABLE));
        self.m().isolate = isolate;
        self.m().code_entries = storage;
        self.code_map.construct(storage);
        self.m().weak_code_registry = WeakCodeRegistry::new(isolate);
        self.m().processor = Ptr::null();
        self.create_entries_for_runtime_call_stats();
        self.log_builtins();
    }

    pub unsafe fn clear_code_map(&self) {
        self.weak_code_registry.clear();
        self.code_map.clear();
    }

    pub unsafe fn code_event_handler(&self, evt_rec: Ptr<CodeEventsContainer>) {
        if !self.processor.is_null() {
            self.processor.code_event_handler(evt_rec);
            return;
        }
        self.code_event_handler_internal(evt_rec);
    }

    pub unsafe fn get_estimated_memory_usage(&self) -> usize {
        // To avoid race condition in codemap,
        // for now limit computation in EagerLogging mode
        if self.processor.is_null() {
            return size_of::<Self>()
                .wrapping_add(self.code_map.get_estimated_memory_usage())
                .wrapping_add(self.code_entries.strings().get_string_size());
        }
        0
    }

    pub unsafe fn code_event_handler_internal(&self, evt_rec: Ptr<CodeEventsContainer>) {
        let record = *evt_rec;
        match evt_rec.generic().type_ {
            CodeEventRecordType::CodeCreation => {
                record.code_create_event_record().update_code_map(self.code_map.p());
            }
            CodeEventRecordType::CodeMove => {
                record.code_move_event_record().update_code_map(self.code_map.p());
            }
            CodeEventRecordType::CodeDisableOpt => {
                record.code_disable_opt_event_record().update_code_map(self.code_map.p());
            }
            CodeEventRecordType::CodeDeopt => {
                record.code_deopt_event_record.update_code_map(self.code_map.p());
            }
            CodeEventRecordType::ReportBuiltin => {
                record.report_builtin_event_record().update_code_map(self.code_map.p());
            }
            CodeEventRecordType::CodeDelete => {
                record.code_delete_event_record().update_code_map(self.code_map.p());
            }
            _ => {}
        }
    }

    pub unsafe fn create_entries_for_runtime_call_stats(&self) {}

    pub unsafe fn log_builtins(&self) {
        let builtins = self.isolate.builtins();
        // DCHECK(builtins->is_initialized());
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            'next: {
                // We add the embedded data entry below.
                if builtin == builtin::WasmToJsWrapperCSA {
                    break 'next;
                }
                rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::ReportBuiltin));
                let rec: Ptr<ReportBuiltinEventRecord> = evt_rec.report_builtin_event_record();
                let code = builtins.code(builtin);
                rec.m().instruction_start = code.instruction_start();
                rec.m().instruction_size = code.instruction_size() as u32;
                rec.m().builtin = builtin;
                self.code_event_handler_internal(evt_rec);
            }
            inc(builtin.p());
        }
        // We can call the WasmToJS wrapper from the embedded blob
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::ReportBuiltin));
        let rec: Ptr<ReportBuiltinEventRecord> = evt_rec.report_builtin_event_record();
        rec.m().instruction_start = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperCSA);
        rec.m().instruction_size = EmbeddedData::from_blob().instruction_size_of(builtin::WasmToJsWrapperCSA);
        rec.m().builtin = builtin::WasmToJsWrapperCSA;
        self.code_event_handler_internal(evt_rec);
    }
}

impl CpuProfiler {
    pub unsafe fn get_profiles_count(&self) -> i32 {
        // The count of profiles doesn't depend on a security token.
        self.profiles.profiles().size() as i32
    }

    pub unsafe fn get_profile(&self, index: i32) -> Ptr<CpuProfile> {
        self.profiles.profiles().at_mut(index as usize).get()
    }

    pub unsafe fn delete_all_profiles(&self) {
        if self.is_profiling {
            self.stop_processor();
        }
        self.reset_profiles();
    }

    pub unsafe fn delete_profile(&self, profile: Ptr<CpuProfile>) {
        self.profiles.remove_profile(profile);
        if self.profiles.profiles().empty() && !self.is_profiling {
            // If this was the last profile, clean up all accessory data as well.
            self.reset_profiles();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilersManager {
    pub profilers: unordered_multimap,
    pub mutex: Mutex,
}

impl CpuProfilersManager {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().profilers = unordered_multimap::new();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn add_profiler(&self, isolate: Ptr<Isolate>, profiler: Ptr<CpuProfiler>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.profilers.emplace(isolate, profiler);
    }

    #[inline]
    pub unsafe fn remove_profiler(&self, isolate: Ptr<Isolate>, profiler: Ptr<CpuProfiler>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let range = self.profilers.equal_range(isolate.p());
        let it = range.first;
        while !eq(it, range.second) {
            'next: {
                if it.second != profiler {
                    break 'next;
                }
                self.profilers.erase(it);
                return;
            }
            it.inc();
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn call_collect_sample(&self, isolate: Ptr<Isolate>, trace_id: optional_2<usize>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let range = self.profilers.equal_range(isolate.p());
        let it = range.first;
        while !eq(it, range.second) {
            it.second.collect_sample(trace_id);
            it.inc();
        }
    }

    #[inline]
    pub unsafe fn get_all_profilers_memory_size(&self, isolate: Ptr<Isolate>) -> usize {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut estimated_memory: usize = 0;
        let range = self.profilers.equal_range(isolate.p());
        let it = range.first;
        while !eq(it, range.second) {
            estimated_memory = estimated_memory.wrapping_add(it.second.get_estimated_memory_usage());
            it.inc();
        }
        estimated_memory
    }
}

pub unsafe fn get_profilers_manager() -> Ptr<CpuProfilersManager> {
    if GET_PROFILERS_MANAGER_OBJECT_GUARD.begin() {
        GET_PROFILERS_MANAGER_OBJECT.p().construct_cpu_profilers_manager();
        GET_PROFILERS_MANAGER_OBJECT_GUARD.end();
    }
    GET_PROFILERS_MANAGER_OBJECT.p().get()
}

pub static GET_PROFILERS_MANAGER_OBJECT: rt::Global<LeakyObject<CpuProfilersManager>> = rt::Global::zeroed();

pub static GET_PROFILERS_MANAGER_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CpuProfiler {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        naming_mode: CpuProfilingNamingMode,
        logging_mode: CpuProfilingLoggingMode,
    ) {
        self.construct_with_test_profiles(
            isolate,
            naming_mode,
            logging_mode,
            {
                let p = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
                p.construct(isolate);
                p
            },
            Ptr::null(),
            Ptr::null(),
            {
                let p = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
                p.construct(isolate, self.code_entries.p());
                p
            },
        );
    }

    pub unsafe fn construct_with_test_profiles(
        &self,
        isolate: Ptr<Isolate>,
        naming_mode: CpuProfilingNamingMode,
        logging_mode: CpuProfilingLoggingMode,
        test_profiles: Ptr<CpuProfilesCollection>,
        test_symbolizer: Ptr<Symbolizer>,
        test_processor: Ptr<ProfilerEventsProcessor>,
        test_code_observer: Ptr<ProfilerCodeObserver>,
    ) {
        self.m().isolate = isolate;
        self.m().naming_mode = naming_mode;
        self.m().logging_mode = logging_mode;
        self.m().use_precise_sampling = true;
        self.m().sample_context_extractor = None;
        self.m().base_sampling_interval =
            TimeDelta::from_microseconds(V8_FLAGS.cpu_profiler_sampling_interval.to_value() as isize);
        self.code_entries.construct();
        self.m().code_observer =
            unique_ptr::<ProfilerCodeObserver, default_delete<ProfilerCodeObserver>>::with_ptr(test_code_observer);
        self.m().profiles =
            unique_ptr::<CpuProfilesCollection, default_delete<CpuProfilesCollection>>::with_ptr(test_profiles);
        self.m().symbolizer = unique_ptr::<Symbolizer, default_delete<Symbolizer>>::with_ptr(test_symbolizer);
        self.m().processor =
            unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::with_ptr(test_processor);
        self.m().profiler_listener = unique_ptr::<ProfilerListener, default_delete<ProfilerListener>>::new();
        self.m().profiling_scope = unique_ptr::<ProfilingScope, default_delete<ProfilingScope>>::new();
        self.m().is_profiling = false;
        self.profiles.set_cpu_profiler(self.p());
        get_profilers_manager().add_profiler(isolate, self.p());
        if matches!(logging_mode, CpuProfilingLoggingMode::EagerLogging) {
            self.enable_logging();
        }
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(!self.is_profiling);
        get_profilers_manager().remove_profiler(self.isolate, self.p());
        self.disable_logging();
        self.profiles.reset::<(), (), (), ()>(Ptr::null());
        // We don't currently expect any references to refcounted strings to be
        // maintained with zero profiles after the code map is cleared.
        // DCHECK(code_entries.strings().empty());
        self.profiling_scope.destroy::<(), (), (), ()>();
        self.profiler_listener.destroy::<(), (), (), ()>();
        self.processor.destroy::<(), (), (), ()>();
        self.symbolizer.destroy_2();
        self.profiles.destroy::<(), (), (), ()>();
        self.code_observer.destroy::<(), (), (), ()>();
        self.code_entries.destroy();
    }

    pub unsafe fn set_sampling_interval(&self, value: TimeDelta) {
        rt::dcheck!(!self.is_profiling);
        // DCHECK_GE(value, base::TimeDelta());
        self.m().base_sampling_interval = value;
    }

    pub unsafe fn set_use_precise_sampling(&self, value: bool) {
        rt::dcheck!(!self.is_profiling);
        self.m().use_precise_sampling = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_sample_context_extractor(
        &self,
        extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        rt::dcheck!(!self.is_profiling);
        self.m().sample_context_extractor = extractor;
    }

    pub unsafe fn reset_profiles(&self) {
        self.profiles.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
            p.construct(self.isolate);
            p
        });
        self.profiles.set_cpu_profiler(self.p());
    }

    pub unsafe fn enable_logging(&self) {
        if self.profiling_scope.to_bool() {
            return;
        }
        if !self.profiler_listener.to_bool() {
            self.profiler_listener.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<ProfilerListener>()).cast::<ProfilerListener>();
                p.construct(
                    self.isolate,
                    self.code_observer.get().cast(),
                    self.code_observer.code_entries(),
                    self.code_observer.weak_code_registry(),
                    self.naming_mode,
                );
                p
            });
        }
        self.profiling_scope.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<ProfilingScope>()).cast::<ProfilingScope>();
            p.construct(self.isolate, self.profiler_listener.get());
            p
        });
    }

    pub unsafe fn disable_logging(&self) {
        if !self.profiling_scope.to_bool() {
            return;
        }
        // DCHECK(profiler_listener);
        self.profiling_scope.reset::<(), (), (), ()>(Ptr::null());
        self.profiler_listener.reset::<(), (), (), ()>(Ptr::null());
        self.code_observer.clear_code_map();
    }

    /// Computes a sampling interval sufficient to accommodate attached profiles.
    pub unsafe fn compute_sampling_interval(&self) -> TimeDelta { self.profiles.get_common_sampling_interval() }

    /// Dynamically updates the sampler to use a sampling interval sufficient for
    /// child profiles.
    pub unsafe fn adjust_sampling_interval(&self) {
        if !self.processor.to_bool() {
            return;
        }
        let base_interval = self.compute_sampling_interval();
        self.processor.dyn_set_sampling_interval(base_interval);
    }

    /// |trace_id| is an optional identifier stored in the sample record used
    /// to associate the sample with a trace event.
    pub unsafe fn collect_sample_isolate(isolate: Ptr<Isolate>, trace_id: optional_2<usize>) {
        get_profilers_manager().call_collect_sample(isolate, trace_id);
    }

    pub unsafe fn collect_sample(&self, trace_id: optional_2<usize>) {
        if self.processor.to_bool() {
            self.processor.add_current_stack(false, trace_id);
        }
    }

    pub unsafe fn get_all_profilers_memory_size(isolate: Ptr<Isolate>) -> usize {
        get_profilers_manager().get_all_profilers_memory_size(isolate)
    }

    pub unsafe fn get_estimated_memory_usage(&self) -> usize { self.code_observer.get_estimated_memory_usage() }

    pub unsafe fn start_profiling(
        &self,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.start_profiling_str(Ptr::null(), t, unique_ptr::new_move(delegate.p()))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_profiling_str(
        &self,
        title: Ptr<i8>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        let result: CpuProfilingResult = {
            rt::temp!(t, CpuProfilingOptions);
            self.profiles.start_profiling(
                title,
                {
                    t.p().construct_move(options);
                    t.live()
                },
                unique_ptr::new_move(delegate.p()),
            )
        };
        // TODO(nicodubus): Revisit logic for if we want to do anything different for
        // AlreadyStarted
        if matches!(result.status, CpuProfilingStatus::Started | CpuProfilingStatus::AlreadyStarted) {
            let mut trace_event_unique_category_group_enabled =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC678.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled =
                    TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC678.p().raw(),
                    trace_event_unique_category_group_enabled.raw() as usize as isize,
                );
            }
            rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
            if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let h = add_trace_event(
                    b'X' as i8,
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".p(),
                    Ptr::null(),
                    NO_ID,
                    NO_ID,
                    0,
                );
                trace_event_unique_tracer.initialize(
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".p(),
                    h,
                );
            }
            self.adjust_sampling_interval();
            self.start_processor_if_not_started();
            // after start_processor_if_not_started processor must exist.
            // DCHECK(processor);
            // Collect script rundown at the start of profiling if trace category is
            // turned on
            let mut source_rundown_trace_enabled = false;
            let mut source_rundown_sources_trace_enabled = false;
            let mut trace_event_unique_category_group_enabled_2 =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC690.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled_2.is_null() {
                trace_event_unique_category_group_enabled_2 = TraceEventHelper::get_tracing_controller()
                    .dyn_get_category_group_enabled(c"disabled-by-default-devtools.v8-source-rundown".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC690.p().raw(),
                    trace_event_unique_category_group_enabled_2.raw() as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_trace_enabled = true;
            } else {
                source_rundown_trace_enabled = false;
            }
            let mut trace_event_unique_category_group_enabled_3 =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC693.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled_3.is_null() {
                trace_event_unique_category_group_enabled_3 = TraceEventHelper::get_tracing_controller()
                    .dyn_get_category_group_enabled(c"disabled-by-default-devtools.v8-source-rundown-sources".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC693.p().raw(),
                    trace_event_unique_category_group_enabled_3.raw() as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_sources_trace_enabled = true;
            } else {
                source_rundown_sources_trace_enabled = false;
            }
            if source_rundown_trace_enabled || source_rundown_sources_trace_enabled {
                let script_objects = self.isolate.factory().script_list();
                let script_objects_len = *Ptr::to(&mut script_objects.length()).value_move();
                for i in 0..script_objects_len {
                    let mut script_object = TaggedHeapObject::new();
                    if TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&script_objects, i)
                        .get_heap_object_if_weak_weak(script_object.p())
                    {
                        let script = cast::<Script, HeapObject, _, Tagged<Script>>(script_object);
                        if source_rundown_trace_enabled {
                            script.trace_script_rundown();
                        }
                        if source_rundown_sources_trace_enabled {
                            script.trace_script_rundown_sources();
                        }
                    }
                }
            }
        }
        result
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC678: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC690: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC693: rt::Global<isize> = rt::Global::new(0);

impl CpuProfiler {
    pub unsafe fn start_profiling_string(
        &self,
        title: Tagged<String>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        let a = self.profiles.get_name(Tagged::from_tagged(title));
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.start_profiling_str(a, t, unique_ptr::new_move(delegate.p()))
    }

    pub unsafe fn start_processor_if_not_started(&self) {
        if self.processor.to_bool() {
            self.processor.add_current_stack(false, optional_2::from_nullopt_t(NULLOPT));
            return;
        }
        if !self.profiling_scope.to_bool() {
            rt::dcheck!(matches!(self.logging_mode, CpuProfilingLoggingMode::LazyLogging));
            self.enable_logging();
        }
        if !self.symbolizer.to_bool() {
            self.symbolizer.assign_move_unique_ptr_move(Ptr::to(
                &mut rt::scoped(make_unique_symbolizer(self.code_observer.instruction_stream_map())).0,
            ));
        }
        let sampling_interval = self.compute_sampling_interval();
        self.processor.reset::<(), (), (), ()>(
            ({
                let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>())
                    .cast::<SamplingEventsProcessor>();
                p.construct(
                    self.isolate,
                    self.symbolizer.get(),
                    self.code_observer.get(),
                    self.profiles.get(),
                    sampling_interval,
                    self.use_precise_sampling,
                    self.sample_context_extractor,
                );
                p
            })
            .cast(),
        );
        self.m().is_profiling = true;
        // Enable stack sampling.
        self.processor.add_current_stack(false, optional_2::from_nullopt_t(NULLOPT));
        check!(self.processor.start_synchronously(), c"processor_->StartSynchronously()");
    }

    pub unsafe fn stop_profiling(&self, title: Ptr<i8>) -> Ptr<CpuProfile> {
        let profile = self.profiles.lookup(title);
        if !profile.is_null() {
            return self.stop_profiling_u32(profile.id());
        }
        Ptr::null()
    }

    pub unsafe fn stop_profiling_u32(&self, id: u32) -> Ptr<CpuProfile> {
        if !self.is_profiling {
            return Ptr::null();
        }
        let last_profile = self.profiles.is_last_profile_left(id);
        if last_profile {
            self.stop_processor();
        }
        let profile = self.profiles.stop_profiling(id);
        self.adjust_sampling_interval();
        // DCHECK(profiling_scope);
        if last_profile && matches!(self.logging_mode, CpuProfilingLoggingMode::LazyLogging) {
            self.disable_logging();
        }
        profile
    }

    pub unsafe fn stop_profiling_string(&self, title: Tagged<String>) -> Ptr<CpuProfile> {
        self.stop_profiling(self.profiles.get_name(Tagged::from_tagged(title)))
    }

    pub unsafe fn stop_processor(&self) {
        self.m().is_profiling = false;
        self.processor.stop_synchronously();
        self.processor.reset::<(), (), (), ()>(Ptr::null());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/cpu_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
