// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/cpu-profiler-inl.h, src/profiler/cpu-profiler.cc, src/profiler/cpu-profiler.h

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_internal::KB;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_profiler::{
    CpuProfileDeoptFrame, CpuProfilingLoggingMode, CpuProfilingNamingMode, CpuProfilingOptions, CpuProfilingResult,
    CpuProfilingStatus, DiscardedSamplesDelegate,
};
use crate::include::v8_unwinder::{RegisterState, StateTag};
use crate::lib::atomic::{AtomicBaseTrue, AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, lt_strong_ordering_2};
use crate::lib::hash_table::{HashNodeCpuProfiler, __hash_iterator};
use crate::lib::memory::{Delete, allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::unordered_map::{__hash_map_iterator, eq};
use crate::lib::vector::{VectorCpuProfile, vector};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::lazy_instance::{Construct_2, LeakyObject};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::copies::lib::memory::make_unique_symbolizer;
use crate::src::copies::lib::unordered_map::unordered_multimap;
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrameIteratorBase};
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData, SetCurrentIsolateScope};
use crate::src::execution::v8threads::ThreadManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::factory::Factory;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::{CodeTag, LogEventListener, Logger};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{TaggedArrayBase, WeakArrayList};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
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
use crate::src::profiler::strings_storage::StringsStorage;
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
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;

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
    pub entry: *mut CodeEntry,
    pub instruction_size: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeMoveEventRecord {
    pub base: CodeEventRecord,
    pub from_instruction_start: usize,
    pub to_instruction_start: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDisableOptEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub bailout_reason: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDeoptEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub deopt_reason: *const i8,
    pub deopt_id: i32,
    pub pc: usize,
    pub fp_to_sp_delta: i32,
    pub deopt_frames: *mut CpuProfileDeoptFrame,
    pub deopt_frame_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportBuiltinEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub instruction_size: u32,
    pub builtin: Builtin,
}

/// Signals that a native context's address has changed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextMoveEventRecord {
    pub base: CodeEventRecord,
    pub from_address: usize,
    pub to_address: usize,
}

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
    pub unsafe fn construct(this: *mut Self) { TickSample::construct(&raw mut (*this).sample); }

    #[inline]
    pub unsafe fn construct_with_order(this: *mut Self, order: u32) {
        (*this).order = order;
        TickSample::construct(&raw mut (*this).sample);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDeleteEventRecord {
    pub base: CodeEventRecord,
    pub entry: *mut CodeEntry,
}

/// A record type for sending code events (e.g. create, move, delete) to the
/// profiling thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventsContainer {
    pub code_deopt_event_record: CodeDeoptEventRecord,
}

impl CodeEventsContainer {
    #[inline(always)]
    pub unsafe fn generic(&self) -> *mut CodeEventRecord {
        &raw const self.code_deopt_event_record as *mut CodeEventRecord
    }

    #[inline(always)]
    pub unsafe fn code_create_event_record(&self) -> *mut CodeCreateEventRecord {
        &raw const self.code_deopt_event_record as *mut CodeCreateEventRecord
    }

    #[inline(always)]
    pub unsafe fn code_move_event_record(&self) -> *mut CodeMoveEventRecord {
        &raw const self.code_deopt_event_record as *mut CodeMoveEventRecord
    }

    #[inline(always)]
    pub unsafe fn code_disable_opt_event_record(&self) -> *mut CodeDisableOptEventRecord {
        &raw const self.code_deopt_event_record as *mut CodeDisableOptEventRecord
    }

    #[inline(always)]
    pub unsafe fn report_builtin_event_record(&self) -> *mut ReportBuiltinEventRecord {
        &raw const self.code_deopt_event_record as *mut ReportBuiltinEventRecord
    }

    #[inline(always)]
    pub unsafe fn code_delete_event_record(&self) -> *mut CodeDeleteEventRecord {
        &raw const self.code_deopt_event_record as *mut CodeDeleteEventRecord
    }

    #[inline(always)]
    pub unsafe fn native_context_move_event_record(&self) -> *mut NativeContextMoveEventRecord {
        &raw const self.code_deopt_event_record as *mut NativeContextMoveEventRecord
    }
}

impl CodeEventsContainer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, type_: CodeEventRecordType) { (*(*this).generic()).type_ = type_; }
}

/// Maintains the number of active CPU profilers in an isolate, and routes
/// logging to a given ProfilerListener.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingScope {
    pub isolate: *mut Isolate,
    pub listener: *mut ProfilerListener,
}

#[cfg(not(feature = "libv8.so"))]
/// This class implements both the profile events processor thread and
/// methods called by event producers: VM and stack sampler threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerEventsProcessor {
    pub base_thread: Thread,
    pub base_code_event_observer: CodeEventObserver,
    pub symbolizer: *mut Symbolizer,
    pub code_observer: *mut ProfilerCodeObserver,
    pub profiles: *mut CpuProfilesCollection,
    pub running: AtomicBool,
    pub running_cond: ConditionVariable,
    pub running_mutex: Mutex,
    pub events_buffer: LockedQueue<CodeEventsContainer>,
    pub ticks_from_vm_buffer: LockedQueue<TickSampleEventRecord>,
    pub last_code_event_id: atomic<u32, AtomicBaseTrue<u32>>,
    pub last_processed_code_event_id: u32,
    pub isolate: *mut Isolate,
    pub sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SampleProcessingResult {
    OneSampleProcessed,
    FoundSampleForNextCodeEvent,
    NoSamplesInQueue,
}

impl ProfilerEventsProcessor {
    #[inline(always)]
    pub unsafe fn dyn_set_sampling_interval(this: *mut Self, p1: TimeDelta) {
        ((**(this as *const *const ProfilerEventsProcessorVtable)).set_sampling_interval)(this, rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn set_sampling_interval(this: *mut Self, p1: TimeDelta) {}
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
        type_info: std::ptr::null(),
        slots: ProfilerEventsProcessorVtable {
            destroy: ProfilerEventsProcessor::destroy,
            delete: |p0| unsafe {
                ProfilerEventsProcessor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| rt::pure_virtual(),
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
            code_event_handler: ProfilerEventsProcessor::code_event_handler,
            set_sampling_interval: |p0, p1| unsafe {
                ProfilerEventsProcessor::set_sampling_interval(p0, rt::same_bytes(p1))
            },
            process_one_sample: |p0| rt::pure_virtual(),
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ProfilerEventsProcessor, base_code_event_observer) as isize),
        type_info: std::ptr::null(),
        slots: CodeEventObserverVtable {
            code_event_handler: |p0, p1| unsafe {
                ProfilerEventsProcessor::code_event_handler(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                        as *mut ProfilerEventsProcessor,
                    p1,
                )
            },
            destroy: |p0| unsafe {
                ProfilerEventsProcessor::destroy(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                        as *mut ProfilerEventsProcessor,
                )
            },
            delete: |p0| unsafe {
                ProfilerEventsProcessor::destroy(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                        as *mut ProfilerEventsProcessor,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                    as *mut rt::c_void);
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

impl SamplingEventsProcessor {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn sampler(this: *mut Self) -> *mut Sampler { (*this).sampler.get() }

    #[inline]
    pub unsafe fn period(this: *const Self) -> TimeDelta { (*this).period }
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
        type_info: std::ptr::null(),
        slots: SamplingEventsProcessorVtable {
            destroy: SamplingEventsProcessor::destroy,
            delete: |p0| unsafe {
                SamplingEventsProcessor::destroy(p0);
                SamplingEventsProcessor::operator_delete(p0 as *mut rt::c_void);
            },
            run: SamplingEventsProcessor::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
            code_event_handler: |p0, p1| unsafe {
                ProfilerEventsProcessor::code_event_handler(p0 as *mut ProfilerEventsProcessor, p1)
            },
            set_sampling_interval: |p0, p1| unsafe {
                SamplingEventsProcessor::set_sampling_interval(p0, rt::same_bytes(p1))
            },
            process_one_sample: |p0| unsafe { SamplingEventsProcessor::process_one_sample(p0) as u32 },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SamplingEventsProcessor, base.base_code_event_observer) as isize),
        type_info: std::ptr::null(),
        slots: CodeEventObserverVtable {
            code_event_handler: |p0, p1| unsafe {
                ProfilerEventsProcessor::code_event_handler(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_code_event_observer))
                        as *mut ProfilerEventsProcessor,
                    p1,
                )
            },
            destroy: |p0| unsafe {
                SamplingEventsProcessor::destroy(
                    (p0 as *mut u8).sub(offset_of!(SamplingEventsProcessor, base.base_code_event_observer))
                        as *mut SamplingEventsProcessor,
                )
            },
            delete: |p0| unsafe {
                SamplingEventsProcessor::destroy(
                    (p0 as *mut u8).sub(offset_of!(SamplingEventsProcessor, base.base_code_event_observer))
                        as *mut SamplingEventsProcessor,
                );
                SamplingEventsProcessor::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SamplingEventsProcessor, base.base_code_event_observer))
                        as *mut rt::c_void,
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
    pub isolate: *mut Isolate,
    pub code_entries: *mut CodeEntryStorage,
    pub code_map: InstructionStreamMap,
    pub weak_code_registry: WeakCodeRegistry,
    pub processor: *mut ProfilerEventsProcessor,
}

impl ProfilerCodeObserver {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ProfilerCodeObserverVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PROFILER_CODE_OBSERVER_VTABLE);
        WeakCodeRegistry::destroy(&raw mut (*this).weak_code_registry);
        InstructionStreamMap::destroy(&raw mut (*this).code_map);
        CodeEventObserver::destroy(this as *mut CodeEventObserver);
    }
}

rt::forward!(ProfilerCodeObserver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ProfilerCodeObserver {
    #[inline]
    pub unsafe fn code_entries(this: *mut Self) -> *mut CodeEntryStorage { (*this).code_entries }

    #[inline]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> *mut InstructionStreamMap { &raw mut (*this).code_map }

    #[inline]
    pub unsafe fn weak_code_registry(this: *mut Self) -> *mut WeakCodeRegistry { &raw mut (*this).weak_code_registry }

    /// Redirects code events to be enqueued on the given events processor.
    #[inline]
    pub unsafe fn set_processor(this: *mut Self, processor: *mut ProfilerEventsProcessor) {
        (*this).processor = processor;
    }

    /// Stops redirection of code events onto an events processor.
    #[inline]
    pub unsafe fn clear_processor(this: *mut Self) {
        (*this).processor = std::ptr::null_mut::<ProfilerEventsProcessor>();
    }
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
    unsafe fn destroy(this: *mut ProfilerCodeObserver) { ProfilerCodeObserver::destroy(this) }
}

pub static PROFILER_CODE_OBSERVER_VTABLE: rt::Const<(rt::VTable<ProfilerCodeObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilerCodeObserverVtable {
            code_event_handler: ProfilerCodeObserver::code_event_handler,
            destroy: ProfilerCodeObserver::destroy,
            delete: |p0| unsafe {
                ProfilerCodeObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
    pub isolate: *mut Isolate,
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
    pub unsafe fn sampling_interval(this: *const Self) -> TimeDelta { (*this).base_sampling_interval }

    #[inline]
    pub unsafe fn symbolizer(this: *const Self) -> *mut Symbolizer { (*this).symbolizer.get() }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn processor(this: *const Self) -> *mut ProfilerEventsProcessor { (*this).processor.get() }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn code_entries(this: *mut Self) -> *mut CodeEntryStorage { &raw mut (*this).code_entries }

    #[inline]
    pub unsafe fn profiler_listener_for_test(this: *const Self) -> *mut ProfilerListener {
        (*this).profiler_listener.get()
    }

    #[inline]
    pub unsafe fn code_map_for_test(this: *mut Self) -> *mut InstructionStreamMap {
        ProfilerCodeObserver::instruction_stream_map((*this).code_observer.arrow())
    }
}

impl rt::Destroy for CpuProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfiler) { CpuProfiler::destroy(this) }
}

impl CodeCreateEventRecord {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn update_code_map(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        InstructionStreamMap::add_code(
            instruction_stream_map,
            (*this).instruction_start,
            (*this).entry,
            (*this).instruction_size,
        );
    }
}

impl CodeMoveEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        InstructionStreamMap::move_code(
            instruction_stream_map,
            (*this).from_instruction_start,
            (*this).to_instruction_start,
        );
    }
}

impl CodeDisableOptEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let entry = InstructionStreamMap::find_entry(
            instruction_stream_map,
            (*this).instruction_start,
            std::ptr::null_mut::<usize>(),
        );
        if !entry.is_null() {
            CodeEntry::set_bailout_reason(entry, (*this).bailout_reason);
        }
    }
}

impl CodeDeoptEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let entry = InstructionStreamMap::find_entry(
            instruction_stream_map,
            (*this).instruction_start,
            std::ptr::null_mut::<usize>(),
        );
        if !entry.is_null() {
            rt::scoped!(vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>, frames_vector = vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::with_first_first::<*mut CpuProfileDeoptFrame, *mut CpuProfileDeoptFrame>((*this).deopt_frames, (*this).deopt_frames.offset((*this).deopt_frame_count as isize)));
            CodeEntry::set_deopt_info(
                entry,
                (*this).deopt_reason,
                (*this).deopt_id,
                &mut rt::scoped(vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::new_move(
                    &raw mut frames_vector,
                ))
                .0,
            );
        }
        if !(*this).deopt_frames.is_null() {
            rt::operator_delete_array((*this).deopt_frames as *mut rt::c_void);
        }
    }
}

impl ReportBuiltinEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let mut entry = InstructionStreamMap::find_entry(
            instruction_stream_map,
            (*this).instruction_start,
            std::ptr::null_mut::<usize>(),
        );
        if !entry.is_null() {
            CodeEntry::set_builtin_id(entry, (*this).builtin);
            return;
        }
        if (*this).builtin == builtin::JSToWasmWrapper {
            // Make sure to add the generic js-to-wasm wrapper builtin, because that
            // one is supposed to show up in profiles.
            entry = CodeEntryStorage::create::<11>(CodeTag::Builtin, rt::literal(b"js-to-wasm\0"));
            InstructionStreamMap::add_code(
                instruction_stream_map,
                (*this).instruction_start,
                entry,
                (*this).instruction_size,
            );
        }
        if (*this).builtin == builtin::WasmToJsWrapperCSA {
            // Make sure to add the generic wasm-to-js wrapper builtin, because that
            // one is supposed to show up in profiles.
            entry = CodeEntryStorage::create::<11>(CodeTag::Builtin, rt::literal(b"wasm-to-js\0"));
            InstructionStreamMap::add_code(
                instruction_stream_map,
                (*this).instruction_start,
                entry,
                (*this).instruction_size,
            );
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
    pub unsafe fn start_tick_sample(this: *mut Self) -> *mut TickSample {
        let address = SamplingCircularQueue246::start_enqueue(&raw mut (*this).ticks_buffer) as *mut rt::c_void;
        if address.is_null() {
            return std::ptr::null_mut::<TickSample>();
        }
        let evt = address as *mut TickSampleEventRecord;
        TickSampleEventRecord::construct_with_order(
            evt,
            __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::to_u32(
                &raw const (*this).base.last_code_event_id.base.base,
            ),
        );
        &raw mut (*evt).sample
    }
}

impl CodeDeleteEventRecord {
    #[inline(always)]
    pub unsafe fn update_code_map(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let removed = InstructionStreamMap::remove_code(instruction_stream_map, (*this).entry);
        check!(removed, c"removed");
    }
}

impl SamplingEventsProcessor {
    #[inline]
    pub unsafe fn finish_tick_sample(this: *mut Self) {
        SamplingCircularQueue246::finish_enqueue(&raw mut (*this).ticks_buffer);
    }
}

pub const PROFILER_STACK_SIZE: i32 = 256 * KB;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuSampler {
    pub base: Sampler,
    pub processor: *mut SamplingEventsProcessor,
    pub per_thread_data: *mut PerIsolateThreadData,
}

impl CpuSampler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Sampler::destroy(this as *mut Sampler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, processor: *mut SamplingEventsProcessor) {
        Sampler::construct(this as *mut Sampler, isolate as *mut v8_isolate::Isolate);
        (*this).base.vptr = rt::table!(CPU_SAMPLER_VTABLE);
        (*this).processor = processor;
        (*this).per_thread_data = Isolate::find_per_thread_data_for_this_thread(isolate);
    }

    #[inline]
    pub unsafe fn sample_stack(this: *mut Self, regs: *const RegisterState) {
        let isolate = Sampler::isolate(this as *const Sampler) as *mut Isolate;
        if Isolate::was_locker_ever_used(isolate)
            && (!ThreadManager::is_locked_by_thread(
                Isolate::thread_manager(isolate),
                PerIsolateThreadData::thread_id((*this).per_thread_data),
            ) || !PerIsolateThreadData::thread_state((*this).per_thread_data).is_null())
        {
            ProfilerStats::add_reason(ProfilerStats::instance(), ProfilerStatsReason::IsolateNotLocked);
            return;
        }
        let sample = SamplingEventsProcessor::start_tick_sample((*this).processor);
        if sample.is_null() {
            ProfilerStats::add_reason(ProfilerStats::instance(), ProfilerStatsReason::TickBufferFull);
            return;
        }
        // Every bailout up until here resulted in a dropped sample. From now on,
        // the sample is created in the buffer.
        TickSample::init(
            sample,
            isolate,
            regs,
            RecordCEntryFrame::IncludeCEntryFrame,
            /* update_stats */ true,
            /* use_simulator_reg_state */ true,
            SamplingEventsProcessor::period((*this).processor),
            optional::<usize>::from_nullopt_t_nullopt_t(/* trace_id */ NULLOPT),
            ProfilerEventsProcessor::extract_sample_context((*this).processor as *const ProfilerEventsProcessor),
        );
        if (*this).base.is_counting_samples && !(*sample).timestamp.base.is_null() {
            if matches!((*sample).state, StateTag::JS) {
                (*this).base.js_sample_count = (*this).base.js_sample_count.wrapping_add(1);
            }
            if matches!((*sample).state, StateTag::EXTERNAL) {
                (*this).base.external_sample_count = (*this).base.external_sample_count.wrapping_add(1);
            }
        }
        SamplingEventsProcessor::finish_tick_sample((*this).processor);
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
    type_info: std::ptr::null(),
    slots: CpuSamplerVtable {
        destroy: CpuSampler::destroy,
        delete: |p0| unsafe {
            CpuSampler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sample_stack: CpuSampler::sample_stack,
    },
},));

impl ProfilingScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, listener: *mut ProfilerListener) {
        (*this).isolate = isolate;
        (*this).listener = listener;
        let mut profiler_count = Isolate::num_cpu_profilers((*this).isolate);
        profiler_count = profiler_count.wrapping_add(1);
        Isolate::set_num_cpu_profilers((*this).isolate, profiler_count);
        Isolate::set_is_profiling((*this).isolate, true);
        WasmEngine::enable_code_logging(get_wasm_engine(), (*this).isolate);
        check!(
            Logger::add_listener(Isolate::logger((*this).isolate), (*this).listener as *mut LogEventListener),
            c"isolate_->logger()->AddListener(listener_)"
        );
        let file_logger = Isolate::v8_file_logger((*this).isolate);
        // Populate the ProfilerCodeObserver with the initial functions and
        // callbacks on the heap.
        if !V8_FLAGS.prof_browser_mode.to_bool() {
            V8FileLogger::log_code_objects(file_logger);
        }
        V8FileLogger::log_compiled_functions(file_logger, true);
        V8FileLogger::log_accessor_callbacks(file_logger);
    }

    pub unsafe fn destroy(this: *mut Self) {
        check!(
            Logger::remove_listener(Isolate::logger((*this).isolate), (*this).listener as *mut LogEventListener),
            c"isolate_->logger()->RemoveListener(listener_)"
        );
        let mut profiler_count = Isolate::num_cpu_profilers((*this).isolate);
        profiler_count = profiler_count.wrapping_sub(1);
        Isolate::set_num_cpu_profilers((*this).isolate, profiler_count);
        if profiler_count == 0 {
            Isolate::set_is_profiling((*this).isolate, false);
        }
    }
}

rt::forward!(ProfilingScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(not(feature = "libv8.so"))]
impl ProfilerEventsProcessor {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        symbolizer: *mut Symbolizer,
        code_observer: *mut ProfilerCodeObserver,
        profiles: *mut CpuProfilesCollection,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"v8:ProfEvntProc".as_ptr(), PROFILER_STACK_SIZE),
        );
        *rt::base_after::<Thread, _, CodeEventObserver>(this) = CodeEventObserver::new();
        (*this).base_thread.vptr = rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE);
        (*this).base_code_event_observer.vptr = rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE, 1);
        (*this).symbolizer = symbolizer;
        (*this).code_observer = code_observer;
        (*this).profiles = profiles;
        (*this).running = AtomicBool::from_d(true);
        ConditionVariable::construct(&raw mut (*this).running_cond);
        Mutex::construct(&raw mut (*this).running_mutex);
        LockedQueue::<CodeEventsContainer>::construct(&raw mut (*this).events_buffer);
        LockedQueue::<TickSampleEventRecord>::construct_tick_sample_event_record(&raw mut (*this).ticks_from_vm_buffer);
        (*this).last_code_event_id = atomic::<u32, AtomicBaseTrue<u32>>::from_d(0);
        (*this).last_processed_code_event_id = 0;
        (*this).isolate = isolate;
        (*this).sample_context_extractor = sample_context_extractor;
        ProfilerCodeObserver::set_processor((*this).code_observer, this);
    }
}

impl SamplingEventsProcessor {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        symbolizer: *mut Symbolizer,
        code_observer: *mut ProfilerCodeObserver,
        profiles: *mut CpuProfilesCollection,
        period: TimeDelta,
        use_precise_sampling: bool,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        ProfilerEventsProcessor::construct(
            this as *mut ProfilerEventsProcessor,
            isolate,
            symbolizer,
            code_observer,
            profiles,
            sample_context_extractor,
        );
        (*this).base.base_thread.vptr = rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE);
        (*this).base.base_code_event_observer.vptr = rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE, 1);
        SamplingCircularQueue246::construct(&raw mut (*this).ticks_buffer);
        let p = rt::operator_new(size_of::<CpuSampler>()) as *mut CpuSampler;
        CpuSampler::construct(p, isolate, this);
        (*this).sampler = unique_ptr::<Sampler, default_delete<Sampler>>::with_p(p as *mut Sampler);
        (*this).period = period;
        (*this).use_precise_sampling = use_precise_sampling;
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        check!(
            hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox(),
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        Sampler::start((*this).sampler.arrow());
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_thread.vptr = rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE);
        (*this).base.base_code_event_observer.vptr = rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE, 1);
        Sampler::stop((*this).sampler.arrow());
        unique_ptr::<Sampler, default_delete<Sampler>>::destroy::<(), (), ()>(&raw mut (*this).sampler);
        ProfilerEventsProcessor::destroy(this as *mut ProfilerEventsProcessor);
    }
}

impl ProfilerEventsProcessor {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ProfilerEventsProcessorVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_thread.vptr = rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE);
        (*this).base_code_event_observer.vptr = rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE, 1);
        ProfilerCodeObserver::clear_processor((*this).code_observer);
        LockedQueue::<TickSampleEventRecord>::destroy_2(&raw mut (*this).ticks_from_vm_buffer);
        LockedQueue::<CodeEventsContainer>::destroy_2(&raw mut (*this).events_buffer);
        Mutex::destroy(&raw mut (*this).running_mutex);
        ConditionVariable::destroy(&raw mut (*this).running_cond);
        CodeEventObserver::destroy(rt::base_after::<Thread, _, _>(this));
        Thread::destroy(this as *mut Thread);
    }
}

rt::forward!(ProfilerEventsProcessor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ProfilerEventsProcessor {
    pub unsafe fn extract_sample_context(this: *const Self) -> *mut rt::c_void {
        if (*this).sample_context_extractor.is_none() {
            return std::ptr::null_mut::<rt::c_void>();
        }
        rt::known((*this).sample_context_extractor)((*this).isolate as *mut v8_isolate::Isolate)
    }

    pub unsafe fn enqueue(this: *mut Self, event: *const CodeEventsContainer) {
        (*(*event).generic()).order = AtomicBaseTrue::<u32>::inc(&raw mut (*this).last_code_event_id.base);
        LockedQueue::<CodeEventsContainer>::enqueue(&raw mut (*this).events_buffer, *event);
    }

    pub unsafe fn add_deopt_stack(this: *mut Self, from: usize, fp_to_sp_delta: i32) {
        rt::local!(
            record =
                TickSampleEventRecord::construct_with_order(__atomic_base::<u32, __cxx_atomic_base_impl<u32>>::to_u32(
                    &raw const (*this).last_code_event_id.base.base
                ))
        );
        rt::object!(regs = RegisterState::construct());
        let fp = Isolate::c_entry_fp(Isolate::thread_local_top_mut((*this).isolate));
        (*regs).sp = fp.wrapping_sub(fp_to_sp_delta as usize) as *mut rt::c_void;
        (*regs).fp = fp as *mut rt::c_void;
        (*regs).pc = from as *mut rt::c_void;
        TickSample::init(
            &raw mut (*record).sample,
            (*this).isolate,
            regs,
            RecordCEntryFrame::SkipCEntryFrame,
            /* update_stats */ false,
            /* use_simulator_reg_state */ false,
            TimeDelta::new(),
            optional::<usize>::from_nullopt_t_nullopt_t(/* trace_id */ NULLOPT),
            Self::extract_sample_context(this),
        );
        LockedQueue::<TickSampleEventRecord>::enqueue_tick_sample_event_record(
            &raw mut (*this).ticks_from_vm_buffer,
            *record,
        );
    }

    /// Puts current stack into the tick sample events buffer.
    pub unsafe fn add_current_stack(this: *mut Self, update_stats: bool, trace_id: optional<usize>) {
        rt::local!(
            record =
                TickSampleEventRecord::construct_with_order(__atomic_base::<u32, __cxx_atomic_base_impl<u32>>::to_u32(
                    &raw const (*this).last_code_event_id.base.base
                ))
        );
        rt::object!(regs = RegisterState::construct());
        rt::local!(
            it = StackFrameIterator::construct_with_t((*this).isolate, Isolate::thread_local_top_mut((*this).isolate))
        );
        if !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            let frame = StackFrameIterator::frame(it);
            (*regs).sp = StackFrame::sp(frame) as *mut rt::c_void;
            (*regs).fp = StackFrame::fp(frame) as *mut rt::c_void;
            (*regs).pc = StackFrame::pc(frame) as *mut rt::c_void;
        }
        TickSample::init(
            &raw mut (*record).sample,
            (*this).isolate,
            regs,
            RecordCEntryFrame::SkipCEntryFrame,
            update_stats,
            /* use_simulator_reg_state */ false,
            TimeDelta::new(),
            trace_id,
            Self::extract_sample_context(this),
        );
        LockedQueue::<TickSampleEventRecord>::enqueue_tick_sample_event_record(
            &raw mut (*this).ticks_from_vm_buffer,
            *record,
        );
    }

    /// Add a sample into the tick sample events buffer. Used for testing.
    pub unsafe fn add_sample(this: *mut Self, sample: TickSample) {
        rt::local!(
            record =
                TickSampleEventRecord::construct_with_order(__atomic_base::<u32, __cxx_atomic_base_impl<u32>>::to_u32(
                    &raw const (*this).last_code_event_id.base.base
                ))
        );
        (*record).sample = sample;
        LockedQueue::<TickSampleEventRecord>::enqueue_tick_sample_event_record(
            &raw mut (*this).ticks_from_vm_buffer,
            *record,
        );
    }

    pub unsafe fn stop_synchronously(this: *mut Self) {
        let mut expected = true;
        if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
            &raw mut (*this).running.base,
            &raw mut expected,
            false,
            MEMORY_ORDER_RELAXED,
        ) {
            return;
        }
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).running_mutex));
            ConditionVariable::notify_one(&raw mut (*this).running_cond);
        }
        Thread::join(this as *mut Thread);
    }

    /// Called from events processing thread (Run() method.)
    pub unsafe fn process_code_event(this: *mut Self) -> bool {
        rt::local!(record = CodeEventsContainer::construct(CodeEventRecordType::NoEvent));
        if LockedQueue::<CodeEventsContainer>::dequeue_ptr(&raw mut (*this).events_buffer, record) {
            if matches!((*(*record).generic()).type_, CodeEventRecordType::NativeContextMove) {
                let nc_record: *mut NativeContextMoveEventRecord = (*record).native_context_move_event_record();
                CpuProfilesCollection::update_native_context_address_for_current_profiles(
                    (*this).profiles,
                    (*nc_record).from_address,
                    (*nc_record).to_address,
                );
            } else {
                ProfilerCodeObserver::code_event_handler_internal((*this).code_observer, record);
            }
            (*this).last_processed_code_event_id = (*(*record).generic()).order;
            return true;
        }
        false
    }

    pub unsafe fn code_event_handler(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        match (*(*evt_rec).generic()).type_ {
            CodeEventRecordType::CodeCreation
            | CodeEventRecordType::CodeMove
            | CodeEventRecordType::CodeDisableOpt
            | CodeEventRecordType::CodeDelete
            | CodeEventRecordType::NativeContextMove => {
                Self::enqueue(this, evt_rec);
            }
            CodeEventRecordType::CodeDeopt => {
                let rec = &raw const (*evt_rec).code_deopt_event_record;
                let pc = (*rec).pc;
                let fp_to_sp_delta = (*rec).fp_to_sp_delta;
                Self::enqueue(this, evt_rec);
                Self::add_deopt_stack(this, pc, fp_to_sp_delta);
            }
            CodeEventRecordType::NoEvent | CodeEventRecordType::ReportBuiltin => {
                unreachable!();
            }
        }
    }
}

impl SamplingEventsProcessor {
    pub unsafe fn symbolize_and_add_to_profiles(this: *mut Self, record: *const TickSampleEventRecord) {
        let tick_sample = &raw const (*record).sample;
        rt::object!(
            SymbolizedSample,
            symbolized = Symbolizer::symbolize_tick_sample((*this).base.symbolizer, tick_sample)
        );
        CpuProfilesCollection::add_path_to_current_profiles(
            (*this).base.profiles,
            (*tick_sample).timestamp,
            &raw const (*symbolized).stack_trace,
            (*symbolized).src_pos,
            (*tick_sample).update_stats,
            (*tick_sample).sampling_interval,
            (*tick_sample).state,
            (*tick_sample).embedder_state,
            (*tick_sample).context as usize,
            (*tick_sample).embedder_context as usize,
            (*tick_sample).trace_id,
            (*tick_sample).sample_context,
        );
    }

    pub unsafe fn process_one_sample(this: *mut Self) -> SampleProcessingResult {
        rt::local!(record1 = TickSampleEventRecord::construct());
        if LockedQueue::<TickSampleEventRecord>::peek(&raw const (*this).base.ticks_from_vm_buffer, record1)
            && (*record1).order == (*this).base.last_processed_code_event_id
        {
            rt::local!(record = TickSampleEventRecord::construct());
            LockedQueue::<TickSampleEventRecord>::dequeue_ptr(&raw mut (*this).base.ticks_from_vm_buffer, record);
            Self::symbolize_and_add_to_profiles(this, record);
            return SampleProcessingResult::OneSampleProcessed;
        }
        let record = SamplingCircularQueue246::peek(&raw mut (*this).ticks_buffer) as *const TickSampleEventRecord;
        if record.is_null() {
            if LockedQueue::<TickSampleEventRecord>::is_empty(&raw const (*this).base.ticks_from_vm_buffer) {
                return SampleProcessingResult::NoSamplesInQueue;
            }
            return SampleProcessingResult::FoundSampleForNextCodeEvent;
        }
        if (*record).order != (*this).base.last_processed_code_event_id {
            return SampleProcessingResult::FoundSampleForNextCodeEvent;
        }
        Self::symbolize_and_add_to_profiles(this, record);
        SamplingCircularQueue246::remove(&raw mut (*this).ticks_buffer);
        SampleProcessingResult::OneSampleProcessed
    }

    pub unsafe fn run(this: *mut Self) {
        // Set the current isolate such that trusted pointer tables etc are available.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new((*this).base.isolate));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).base.running_mutex));
        while __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).base.running.base,
            MEMORY_ORDER_RELAXED,
        ) {
            let next_sample_time = TimeTicks::now().base.add((*this).period);
            let mut now = TimeTicks::new();
            let mut result = SampleProcessingResult::OneSampleProcessed;
            // Keep processing existing events until we need to do next sample
            // or the ticks buffer is empty.
            loop {
                result = Self::process_one_sample(this);
                if matches!(result, SampleProcessingResult::FoundSampleForNextCodeEvent) {
                    // All ticks of the current last_processed_code_event_id are
                    // processed, proceed to the next code event.
                    ProfilerEventsProcessor::process_code_event(this as *mut ProfilerEventsProcessor);
                }
                now = TimeTicks::now();
                if !(!matches!(result, SampleProcessingResult::NoSamplesInQueue)
                    && lt_strong_ordering_2(now.base.cmp(next_sample_time.base), CmpUnspecifiedParam { _empty: 0 }))
                {
                    break;
                }
            }
            if gt_strong_ordering_2(next_sample_time.base.cmp(now.base), CmpUnspecifiedParam { _empty: 0 }) {
                // Allow another thread to interrupt the delay between samples in the
                // event of profiler shutdown.
                while lt_strong_ordering_2(now.base.cmp(next_sample_time.base), CmpUnspecifiedParam { _empty: 0 })
                    && ConditionVariable::wait_for(
                        &raw mut (*this).base.running_cond,
                        &raw mut (*this).base.running_mutex,
                        &next_sample_time.base.sub(now),
                    )
                {
                    // If true was returned, we got interrupted before the timeout
                    // elapsed. If this was not due to a change in running state, a
                    // spurious wakeup occurred (thus we should continue to wait).
                    if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
                        &raw const (*this).base.running.base,
                        MEMORY_ORDER_RELAXED,
                    ) {
                        break;
                    }
                    now = TimeTicks::now();
                }
            }
            // Schedule next sample.
            Sampler::do_sample((*this).sampler.arrow());
        }
        // Process remaining tick events.
        loop {
            let mut result = SampleProcessingResult::OneSampleProcessed;
            loop {
                result = Self::process_one_sample(this);
                if !matches!(result, SampleProcessingResult::OneSampleProcessed) {
                    break;
                }
            }
            if !ProfilerEventsProcessor::process_code_event(this as *mut ProfilerEventsProcessor) {
                break;
            }
        }
    }

    pub unsafe fn set_sampling_interval(this: *mut Self, period: TimeDelta) {
        if (*this).period.eq(period) {
            return;
        }
        ProfilerEventsProcessor::stop_synchronously(this as *mut ProfilerEventsProcessor);
        (*this).period = period;
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).base.running.base,
            true,
            MEMORY_ORDER_RELAXED,
        );
        check!(Thread::start_synchronously(this as *mut Thread), c"StartSynchronously()");
    }

    /// SamplingCircularQueue has stricter alignment requirements than a normal new
    /// can fulfil, so we need to provide our own new/delete here.
    pub unsafe fn operator_new(size: usize) -> *mut rt::c_void { aligned_alloc_with_retry(size, align_of::<Self>()) }

    pub unsafe fn operator_delete(ptr: *mut rt::c_void) { aligned_free(ptr); }
}

impl ProfilerCodeObserver {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, storage: *mut CodeEntryStorage) {
        *(this as *mut CodeEventObserver) = CodeEventObserver::new();
        (*this).base.vptr = rt::table!(PROFILER_CODE_OBSERVER_VTABLE);
        (*this).isolate = isolate;
        (*this).code_entries = storage;
        InstructionStreamMap::construct(&raw mut (*this).code_map, storage);
        (*this).weak_code_registry = WeakCodeRegistry::new(isolate);
        (*this).processor = std::ptr::null_mut::<ProfilerEventsProcessor>();
        Self::create_entries_for_runtime_call_stats(this);
        Self::log_builtins(this);
    }

    pub unsafe fn clear_code_map(this: *mut Self) {
        WeakCodeRegistry::clear(&raw mut (*this).weak_code_registry);
        InstructionStreamMap::clear(&raw mut (*this).code_map);
    }

    pub unsafe fn code_event_handler(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        if !(*this).processor.is_null() {
            ProfilerEventsProcessor::code_event_handler((*this).processor, evt_rec);
            return;
        }
        Self::code_event_handler_internal(this, evt_rec);
    }

    pub unsafe fn get_estimated_memory_usage(this: *const Self) -> usize {
        // To avoid race condition in codemap,
        // for now limit computation in EagerLogging mode
        if (*this).processor.is_null() {
            return size_of::<Self>()
                .wrapping_add(InstructionStreamMap::get_estimated_memory_usage(&raw const (*this).code_map))
                .wrapping_add(StringsStorage::get_string_size(CodeEntryStorage::strings((*this).code_entries)));
        }
        0
    }

    pub unsafe fn code_event_handler_internal(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        let mut record = *evt_rec;
        match (*(*evt_rec).generic()).type_ {
            CodeEventRecordType::CodeCreation => {
                CodeCreateEventRecord::update_code_map(record.code_create_event_record(), &raw mut (*this).code_map);
            }
            CodeEventRecordType::CodeMove => {
                CodeMoveEventRecord::update_code_map(record.code_move_event_record(), &raw mut (*this).code_map);
            }
            CodeEventRecordType::CodeDisableOpt => {
                CodeDisableOptEventRecord::update_code_map(
                    record.code_disable_opt_event_record(),
                    &raw mut (*this).code_map,
                );
            }
            CodeEventRecordType::CodeDeopt => {
                CodeDeoptEventRecord::update_code_map(
                    &raw mut record.code_deopt_event_record,
                    &raw mut (*this).code_map,
                );
            }
            CodeEventRecordType::ReportBuiltin => {
                ReportBuiltinEventRecord::update_code_map(
                    record.report_builtin_event_record(),
                    &raw mut (*this).code_map,
                );
            }
            CodeEventRecordType::CodeDelete => {
                CodeDeleteEventRecord::update_code_map(record.code_delete_event_record(), &raw mut (*this).code_map);
            }
            _ => {}
        }
    }

    pub unsafe fn create_entries_for_runtime_call_stats(this: *mut Self) {}

    pub unsafe fn log_builtins(this: *mut Self) {
        let builtins = Isolate::builtins((*this).isolate);
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            'next: {
                // We add the embedded data entry below.
                if builtin == builtin::WasmToJsWrapperCSA {
                    break 'next;
                }
                rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::ReportBuiltin));
                let rec: *mut ReportBuiltinEventRecord = (*evt_rec).report_builtin_event_record();
                let code = Builtins::code(builtins, builtin);
                (*rec).instruction_start = Code::instruction_start(code.arrow());
                (*rec).instruction_size = Code::instruction_size(code.arrow()) as u32;
                (*rec).builtin = builtin;
                Self::code_event_handler_internal(this, evt_rec);
            }
            inc(&raw mut builtin);
        }
        // We can call the WasmToJS wrapper from the embedded blob
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::ReportBuiltin));
        let rec: *mut ReportBuiltinEventRecord = (*evt_rec).report_builtin_event_record();
        (*rec).instruction_start = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperCSA);
        (*rec).instruction_size =
            EmbeddedData::instruction_size_of(&EmbeddedData::from_blob(), builtin::WasmToJsWrapperCSA);
        (*rec).builtin = builtin::WasmToJsWrapperCSA;
        Self::code_event_handler_internal(this, evt_rec);
    }
}

impl CpuProfiler {
    pub unsafe fn get_profiles_count(this: *mut Self) -> i32 {
        // The count of profiles doesn't depend on a security token.
        VectorCpuProfile::size(CpuProfilesCollection::profiles((*this).profiles.arrow())) as i32
    }

    pub unsafe fn get_profile(this: *mut Self, index: i32) -> *mut CpuProfile {
        (*VectorCpuProfile::at_mut(CpuProfilesCollection::profiles((*this).profiles.arrow()), index as usize)).get()
    }

    pub unsafe fn delete_all_profiles(this: *mut Self) {
        if (*this).is_profiling {
            Self::stop_processor(this);
        }
        Self::reset_profiles(this);
    }

    pub unsafe fn delete_profile(this: *mut Self, profile: *mut CpuProfile) {
        CpuProfilesCollection::remove_profile((*this).profiles.arrow(), profile);
        if VectorCpuProfile::empty(CpuProfilesCollection::profiles((*this).profiles.arrow())) && !(*this).is_profiling {
            // If this was the last profile, clean up all accessory data as well.
            Self::reset_profiles(this);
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).profilers = unordered_multimap::new();
        Mutex::construct(&raw mut (*this).mutex);
    }
}

rt::forward!(CpuProfilersManager as Construct_2: construct(this: *mut Self) = Self::construct);

impl CpuProfilersManager {
    #[inline]
    pub unsafe fn add_profiler(this: *mut Self, isolate: *mut Isolate, profiler: *mut CpuProfiler) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        unordered_multimap::emplace(&raw mut (*this).profilers, isolate, profiler);
    }

    #[inline]
    pub unsafe fn remove_profiler(this: *mut Self, isolate: *mut Isolate, profiler: *mut CpuProfiler) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let range = unordered_multimap::equal_range(&raw mut (*this).profilers, &raw const isolate);
        let mut it = range.first;
        while !eq::<*mut Isolate, *mut CpuProfiler>(it, range.second) {
            'next: {
                if (*it.arrow()).second != profiler {
                    break 'next;
                }
                unordered_multimap::erase(&raw mut (*this).profilers, it);
                return;
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeCpuProfiler>>::inc(&raw mut it);
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn call_collect_sample(this: *mut Self, isolate: *mut Isolate, trace_id: optional<usize>) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let range = unordered_multimap::equal_range(&raw mut (*this).profilers, &raw const isolate);
        let mut it = range.first;
        while !eq::<*mut Isolate, *mut CpuProfiler>(it, range.second) {
            CpuProfiler::collect_sample((*it.arrow()).second, trace_id);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeCpuProfiler>>::inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn get_all_profilers_memory_size(this: *mut Self, isolate: *mut Isolate) -> usize {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut estimated_memory: usize = 0;
        let range = unordered_multimap::equal_range(&raw mut (*this).profilers, &raw const isolate);
        let mut it = range.first;
        while !eq::<*mut Isolate, *mut CpuProfiler>(it, range.second) {
            estimated_memory =
                estimated_memory.wrapping_add(CpuProfiler::get_estimated_memory_usage((*it.arrow()).second));
            __hash_map_iterator::<__hash_iterator<*mut HashNodeCpuProfiler>>::inc(&raw mut it);
        }
        estimated_memory
    }
}

pub unsafe fn get_profilers_manager() -> *mut CpuProfilersManager {
    if GET_PROFILERS_MANAGER_OBJECT_GUARD.begin() {
        LeakyObject::<CpuProfilersManager>::construct(GET_PROFILERS_MANAGER_OBJECT.p());
        GET_PROFILERS_MANAGER_OBJECT_GUARD.end();
    }
    LeakyObject::<CpuProfilersManager>::get(GET_PROFILERS_MANAGER_OBJECT.p())
}

pub static GET_PROFILERS_MANAGER_OBJECT: rt::Global<LeakyObject<CpuProfilersManager>> = rt::Global::zeroed();

pub static GET_PROFILERS_MANAGER_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CpuProfiler {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        naming_mode: CpuProfilingNamingMode,
        logging_mode: CpuProfilingLoggingMode,
    ) {
        let p = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
        CpuProfilesCollection::construct(p, isolate);
        let p_2 = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
        ProfilerCodeObserver::construct(p_2, isolate, &raw mut (*this).code_entries);
        Self::construct_with_test_profiles(
            this,
            isolate,
            naming_mode,
            logging_mode,
            p,
            std::ptr::null_mut::<Symbolizer>(),
            std::ptr::null_mut::<ProfilerEventsProcessor>(),
            p_2,
        );
    }

    pub unsafe fn construct_with_test_profiles(
        this: *mut Self,
        isolate: *mut Isolate,
        naming_mode: CpuProfilingNamingMode,
        logging_mode: CpuProfilingLoggingMode,
        test_profiles: *mut CpuProfilesCollection,
        test_symbolizer: *mut Symbolizer,
        test_processor: *mut ProfilerEventsProcessor,
        test_code_observer: *mut ProfilerCodeObserver,
    ) {
        (*this).isolate = isolate;
        (*this).naming_mode = naming_mode;
        (*this).logging_mode = logging_mode;
        (*this).use_precise_sampling = true;
        (*this).sample_context_extractor = None;
        (*this).base_sampling_interval =
            TimeDelta::from_microseconds(V8_FLAGS.cpu_profiler_sampling_interval.to_u32() as isize);
        CodeEntryStorage::construct(&raw mut (*this).code_entries);
        (*this).code_observer =
            unique_ptr::<ProfilerCodeObserver, default_delete<ProfilerCodeObserver>>::with_p(test_code_observer);
        (*this).profiles =
            unique_ptr::<CpuProfilesCollection, default_delete<CpuProfilesCollection>>::with_p(test_profiles);
        (*this).symbolizer = unique_ptr::<Symbolizer, default_delete<Symbolizer>>::with_p(test_symbolizer);
        (*this).processor =
            unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::with_p(test_processor);
        (*this).profiler_listener = unique_ptr::<ProfilerListener, default_delete<ProfilerListener>>::new();
        (*this).profiling_scope = unique_ptr::<ProfilingScope, default_delete<ProfilingScope>>::new();
        (*this).is_profiling = false;
        CpuProfilesCollection::set_cpu_profiler((*this).profiles.arrow(), this);
        CpuProfilersManager::add_profiler(get_profilers_manager(), isolate, this);
        if matches!(logging_mode, CpuProfilingLoggingMode::EagerLogging) {
            Self::enable_logging(this);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        CpuProfilersManager::remove_profiler(get_profilers_manager(), (*this).isolate, this);
        Self::disable_logging(this);
        unique_ptr::<CpuProfilesCollection, default_delete<CpuProfilesCollection>>::reset::<()>(
            &raw mut (*this).profiles,
            std::ptr::null_mut::<CpuProfilesCollection>(),
        );
        // We don't currently expect any references to refcounted strings to be
        // maintained with zero profiles after the code map is cleared.
        unique_ptr::<ProfilingScope, default_delete<ProfilingScope>>::destroy_2::<()>(&raw mut (*this).profiling_scope);
        unique_ptr::<ProfilerListener, default_delete<ProfilerListener>>::destroy::<(), (), ()>(
            &raw mut (*this).profiler_listener,
        );
        unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::destroy::<(), (), ()>(
            &raw mut (*this).processor,
        );
        unique_ptr::<Symbolizer, default_delete<Symbolizer>>::destroy_3(&raw mut (*this).symbolizer);
        unique_ptr::<CpuProfilesCollection, default_delete<CpuProfilesCollection>>::destroy_2::<()>(
            &raw mut (*this).profiles,
        );
        unique_ptr::<ProfilerCodeObserver, default_delete<ProfilerCodeObserver>>::destroy::<(), (), ()>(
            &raw mut (*this).code_observer,
        );
        CodeEntryStorage::destroy(&raw mut (*this).code_entries);
    }
}

rt::forward!(CpuProfiler as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CpuProfiler {
    pub unsafe fn set_sampling_interval(this: *mut Self, value: TimeDelta) { (*this).base_sampling_interval = value; }

    pub unsafe fn set_use_precise_sampling(this: *mut Self, value: bool) { (*this).use_precise_sampling = value; }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_sample_context_extractor(
        this: *mut Self,
        extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        (*this).sample_context_extractor = extractor;
    }

    pub unsafe fn reset_profiles(this: *mut Self) {
        let p = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
        CpuProfilesCollection::construct(p, (*this).isolate);
        unique_ptr::<CpuProfilesCollection, default_delete<CpuProfilesCollection>>::reset::<()>(
            &raw mut (*this).profiles,
            p,
        );
        CpuProfilesCollection::set_cpu_profiler((*this).profiles.arrow(), this);
    }

    pub unsafe fn enable_logging(this: *mut Self) {
        if (*this).profiling_scope.to_bool() {
            return;
        }
        if !(*this).profiler_listener.to_bool() {
            let p = rt::operator_new(size_of::<ProfilerListener>()) as *mut ProfilerListener;
            ProfilerListener::construct(
                p,
                (*this).isolate,
                (*this).code_observer.get() as *mut CodeEventObserver,
                ProfilerCodeObserver::code_entries((*this).code_observer.arrow()),
                ProfilerCodeObserver::weak_code_registry((*this).code_observer.arrow()),
                (*this).naming_mode,
            );
            unique_ptr::<ProfilerListener, default_delete<ProfilerListener>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).profiler_listener,
                p,
            );
        }
        let p = rt::operator_new(size_of::<ProfilingScope>()) as *mut ProfilingScope;
        ProfilingScope::construct(p, (*this).isolate, (*this).profiler_listener.get());
        unique_ptr::<ProfilingScope, default_delete<ProfilingScope>>::reset::<()>(&raw mut (*this).profiling_scope, p);
    }

    pub unsafe fn disable_logging(this: *mut Self) {
        if !(*this).profiling_scope.to_bool() {
            return;
        }
        unique_ptr::<ProfilingScope, default_delete<ProfilingScope>>::reset::<()>(
            &raw mut (*this).profiling_scope,
            std::ptr::null_mut::<ProfilingScope>(),
        );
        unique_ptr::<ProfilerListener, default_delete<ProfilerListener>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).profiler_listener,
            std::ptr::null_mut::<ProfilerListener>(),
        );
        ProfilerCodeObserver::clear_code_map((*this).code_observer.arrow());
    }

    /// Computes a sampling interval sufficient to accommodate attached profiles.
    pub unsafe fn compute_sampling_interval(this: *mut Self) -> TimeDelta {
        CpuProfilesCollection::get_common_sampling_interval((*this).profiles.arrow())
    }

    /// Dynamically updates the sampler to use a sampling interval sufficient for
    /// child profiles.
    pub unsafe fn adjust_sampling_interval(this: *mut Self) {
        if !(*this).processor.to_bool() {
            return;
        }
        let base_interval = Self::compute_sampling_interval(this);
        ProfilerEventsProcessor::dyn_set_sampling_interval((*this).processor.arrow(), base_interval);
    }

    /// |trace_id| is an optional identifier stored in the sample record used
    /// to associate the sample with a trace event.
    pub unsafe fn collect_sample_isolate(isolate: *mut Isolate, trace_id: optional<usize>) {
        CpuProfilersManager::call_collect_sample(get_profilers_manager(), isolate, trace_id);
    }

    pub unsafe fn collect_sample(this: *mut Self, trace_id: optional<usize>) {
        if (*this).processor.to_bool() {
            ProfilerEventsProcessor::add_current_stack((*this).processor.arrow(), false, trace_id);
        }
    }

    pub unsafe fn get_all_profilers_memory_size(isolate: *mut Isolate) -> usize {
        CpuProfilersManager::get_all_profilers_memory_size(get_profilers_manager(), isolate)
    }

    pub unsafe fn get_estimated_memory_usage(this: *const Self) -> usize {
        ProfilerCodeObserver::get_estimated_memory_usage((*this).code_observer.arrow())
    }

    pub unsafe fn start_profiling(
        this: *mut Self,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        {
            rt::temp!(t, CpuProfilingOptions);
            CpuProfilingOptions::construct_move(t.p(), options);
            Self::start_profiling_str(
                this,
                std::ptr::null::<i8>(),
                t.live(),
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
                    &raw mut delegate,
                ),
            )
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_profiling_str(
        this: *mut Self,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        let result: CpuProfilingResult = {
            rt::temp!(t, CpuProfilingOptions);
            CpuProfilesCollection::start_profiling(
                (*this).profiles.arrow(),
                title,
                {
                    CpuProfilingOptions::construct_move(t.p(), options);
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
                    &raw mut delegate,
                ),
            )
        };
        // TODO(nicodubus): Revisit logic for if we want to do anything different for
        // AlreadyStarted
        if matches!(result.status, CpuProfilingStatus::Started | CpuProfilingStatus::AlreadyStarted) {
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC678.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                    TraceEventHelper::get_tracing_controller(),
                    c"v8".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC678.p(),
                    trace_event_unique_category_group_enabled as usize as isize,
                );
            }
            rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
            if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let h = add_trace_event(
                    b'X' as i8,
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".as_ptr(),
                    std::ptr::null::<i8>(),
                    NO_ID,
                    NO_ID,
                    0,
                );
                ScopedTracer::initialize(
                    &raw mut trace_event_unique_tracer,
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".as_ptr(),
                    h,
                );
            }
            Self::adjust_sampling_interval(this);
            Self::start_processor_if_not_started(this);
            // after start_processor_if_not_started processor must exist.
            // Collect script rundown at the start of profiling if trace category is
            // turned on
            let mut source_rundown_trace_enabled = false;
            let mut source_rundown_sources_trace_enabled = false;
            let mut trace_event_unique_category_group_enabled_2 =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC690.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled_2.is_null() {
                trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
                    TraceEventHelper::get_tracing_controller(),
                    c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC690.p(),
                    trace_event_unique_category_group_enabled_2 as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_trace_enabled = true;
            } else {
                source_rundown_trace_enabled = false;
            }
            let mut trace_event_unique_category_group_enabled_3 =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC693.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled_3.is_null() {
                trace_event_unique_category_group_enabled_3 = TracingController::dyn_get_category_group_enabled(
                    TraceEventHelper::get_tracing_controller(),
                    c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC693.p(),
                    trace_event_unique_category_group_enabled_3 as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_sources_trace_enabled = true;
            } else {
                source_rundown_sources_trace_enabled = false;
            }
            if source_rundown_trace_enabled || source_rundown_sources_trace_enabled {
                let script_objects = Factory::script_list(Isolate::factory((*this).isolate));
                let script_objects_len =
                    *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(script_objects.arrow().arrow()));
                for i in 0..script_objects_len {
                    let mut script_object = TaggedHeapObject::new();
                    if TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                        script_objects.arrow().arrow()
                            as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                        i,
                    )
                    .base
                    .get_heap_object_if_weak_weak(&raw mut script_object)
                    {
                        let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(script_object);
                        if source_rundown_trace_enabled {
                            Script::trace_script_rundown(script.arrow());
                        }
                        if source_rundown_sources_trace_enabled {
                            Script::trace_script_rundown_sources(script.arrow());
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
        this: *mut Self,
        title: Tagged<String>,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        {
            rt::temp!(t, CpuProfilingOptions);
            Self::start_profiling_str(
                this,
                CpuProfilesCollection::get_name((*this).profiles.arrow(), <Tagged<Name>>::from_tagged::<String>(title)),
                {
                    CpuProfilingOptions::construct_move(t.p(), options);
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
                    &raw mut delegate,
                ),
            )
        }
    }

    pub unsafe fn start_processor_if_not_started(this: *mut Self) {
        if (*this).processor.to_bool() {
            ProfilerEventsProcessor::add_current_stack(
                (*this).processor.arrow(),
                false,
                optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
            );
            return;
        }
        if !(*this).profiling_scope.to_bool() {
            Self::enable_logging(this);
        }
        if !(*this).symbolizer.to_bool() {
            unique_ptr::<Symbolizer, default_delete<Symbolizer>>::assign_move_unique_ptr_2(
                &raw mut (*this).symbolizer,
                &mut rt::scoped(make_unique_symbolizer(ProfilerCodeObserver::instruction_stream_map(
                    (*this).code_observer.arrow(),
                )))
                .0,
            );
        }
        let sampling_interval = Self::compute_sampling_interval(this);
        let p =
            SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
        SamplingEventsProcessor::construct(
            p,
            (*this).isolate,
            (*this).symbolizer.get(),
            (*this).code_observer.get(),
            (*this).profiles.get(),
            sampling_interval,
            (*this).use_precise_sampling,
            (*this).sample_context_extractor,
        );
        unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).processor,
            p as *mut ProfilerEventsProcessor,
        );
        (*this).is_profiling = true;
        // Enable stack sampling.
        ProfilerEventsProcessor::add_current_stack(
            (*this).processor.arrow(),
            false,
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
        );
        check!(
            Thread::start_synchronously((*this).processor.arrow() as *mut Thread),
            c"processor_->StartSynchronously()"
        );
    }

    pub unsafe fn stop_profiling(this: *mut Self, title: *const i8) -> *mut CpuProfile {
        let profile = CpuProfilesCollection::lookup((*this).profiles.arrow(), title);
        if !profile.is_null() {
            return Self::stop_profiling_u32(this, CpuProfile::id(profile));
        }
        std::ptr::null_mut::<CpuProfile>()
    }

    pub unsafe fn stop_profiling_u32(this: *mut Self, id: u32) -> *mut CpuProfile {
        if !(*this).is_profiling {
            return std::ptr::null_mut::<CpuProfile>();
        }
        let last_profile = CpuProfilesCollection::is_last_profile_left((*this).profiles.arrow(), id);
        if last_profile {
            Self::stop_processor(this);
        }
        let profile = CpuProfilesCollection::stop_profiling((*this).profiles.arrow(), id);
        Self::adjust_sampling_interval(this);
        if last_profile && matches!((*this).logging_mode, CpuProfilingLoggingMode::LazyLogging) {
            Self::disable_logging(this);
        }
        profile
    }

    pub unsafe fn stop_profiling_string(this: *mut Self, title: Tagged<String>) -> *mut CpuProfile {
        Self::stop_profiling(
            this,
            CpuProfilesCollection::get_name((*this).profiles.arrow(), <Tagged<Name>>::from_tagged::<String>(title)),
        )
    }

    pub unsafe fn stop_processor(this: *mut Self) {
        (*this).is_profiling = false;
        ProfilerEventsProcessor::stop_synchronously((*this).processor.arrow());
        unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).processor,
            std::ptr::null_mut::<ProfilerEventsProcessor>(),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/cpu_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
