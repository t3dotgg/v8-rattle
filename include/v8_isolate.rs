// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-isolate.h

use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_callbacks::{JitCodeEvent, OOMDetails};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::Internals;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_snapshot::StartupData;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_Allocator_b4011;
use crate::src::execution::microtask_queue::MicrotaskQueue;

// *
// A set of constraints that specifies the limits of the runtime's memory use.
// You must set the heap size before initializing the VM - the size cannot be
// adjusted after the VM is initialized.
//
// If you are using threads then you should hold the V8::Locker lock while
// setting the stack limit and you must set a non-default stack limit separately
// for each thread.
//
// The arguments for set_max_semi_space_size, set_max_old_space_size,
// set_max_executable_size, set_code_range_size specify limits in MB.
//
// The argument for set_max_semi_space_size_in_kb is in KB.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints {
    pub code_range_size_: usize,
    pub max_old_generation_size_: usize,
    pub max_young_generation_size_: usize,
    pub initial_old_generation_size_: usize,
    pub initial_young_generation_size_: usize,
    pub physical_memory_size_: usize,
    pub stack_limit_: *mut u32,
}

impl ResourceConstraints {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code_range_size_: 0,
            max_old_generation_size_: 0,
            max_young_generation_size_: 0,
            initial_old_generation_size_: 0,
            initial_young_generation_size_: 0,
            physical_memory_size_: 0,
            stack_limit_: std::ptr::null_mut::<u32>(),
        }
    }

    // *
    // The address beyond which the VM's stack may not grow.
    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> *mut u32 { (*this).stack_limit_ }

    // *
    // The amount of virtual memory reserved for generated code. This is relevant
    // for 64-bit architectures that rely on code range for calls in code.
    //
    // When V8_COMPRESS_POINTERS_IN_SHARED_CAGE is defined, there is a shared
    // process-wide code range that is lazily initialized. This value is used to
    // configure that shared code range when the first Isolate is
    // created. Subsequent Isolates ignore this value.
    #[inline]
    pub unsafe fn code_range_size_in_bytes(this: *const Self) -> usize { (*this).code_range_size_ }

    #[inline]
    pub unsafe fn set_code_range_size_in_bytes(this: *mut Self, limit: usize) { (*this).code_range_size_ = limit; }

    // *
    // The maximum size of the old generation.
    // When the old generation approaches this limit, V8 will perform series of
    // garbage collections and invoke the NearHeapLimitCallback.
    // If the garbage collections do not help and the callback does not
    // increase the limit, then V8 will crash with V8::FatalProcessOutOfMemory.
    #[inline]
    pub unsafe fn max_old_generation_size_in_bytes(this: *const Self) -> usize { (*this).max_old_generation_size_ }

    #[inline]
    pub unsafe fn set_max_old_generation_size_in_bytes(this: *mut Self, limit: usize) {
        (*this).max_old_generation_size_ = limit;
    }

    // *
    // The maximum size of the young generation, which consists of two semi-spaces
    // and a large object space. This affects frequency of Scavenge garbage
    // collections and should be typically much smaller that the old generation.
    #[inline]
    pub unsafe fn max_young_generation_size_in_bytes(this: *const Self) -> usize { (*this).max_young_generation_size_ }

    #[inline]
    pub unsafe fn set_max_young_generation_size_in_bytes(this: *mut Self, limit: usize) {
        (*this).max_young_generation_size_ = limit;
    }

    #[inline]
    pub unsafe fn initial_old_generation_size_in_bytes(this: *const Self) -> usize {
        (*this).initial_old_generation_size_
    }

    #[inline]
    pub unsafe fn set_initial_old_generation_size_in_bytes(this: *mut Self, initial_size: usize) {
        (*this).initial_old_generation_size_ = initial_size;
    }

    #[inline]
    pub unsafe fn initial_young_generation_size_in_bytes(this: *const Self) -> usize {
        (*this).initial_young_generation_size_
    }

    #[inline]
    pub unsafe fn set_initial_young_generation_size_in_bytes(this: *mut Self, initial_size: usize) {
        (*this).initial_young_generation_size_ = initial_size;
    }

    #[inline]
    pub unsafe fn physical_memory_size_in_bytes(this: *const Self) -> usize { (*this).physical_memory_size_ }
}

// *
// Memory pressure level for the MemoryPressureNotification.
// kNone hints V8 that there is no memory pressure.
// kModerate hints V8 to speed up incremental garbage collection at the cost of
// of higher latency due to garbage collection pauses.
// kCritical hints V8 to free memory as soon as possible. Garbage collection
// pauses at this level will be large.
pub type MemoryPressureLevel = i32;
pub mod memory_pressure_level {
    pub const kNone: i32 = 0;
    pub const kModerate: i32 = 1;
    pub const kCritical: i32 = 2;
}

// *
// Signal for dependants of contexts. Useful for
// `ContextDisposedNotification()` to implement different strategies.
pub type ContextDependants = i32;
pub mod context_dependants {
    pub const kNoDependants: i32 = 0;
    pub const kSomeDependants: i32 = 1;
}

// *
// The set of V8 isolates in a process is partitioned into groups. Each group
// has its own sandbox (if V8 was configured with support for the sandbox) and
// pointer-compression cage (if configured with pointer compression).
//
// By default, all isolates are placed in the same group. This is the most
// efficient configuration in terms of speed and memory use. However, with
// pointer compression enabled, total heap usage of isolates in a group
// cannot exceed 4 GB, not counting array buffers and other off-heap storage.
// Using multiple isolate groups can allow embedders to allocate more than 4GB
// of objects with pointer compression enabled, if the embedder's use case can
// span multiple isolates.
//
// Creating an isolate group reserves a range of virtual memory addresses. A
// group's memory mapping will be released when the last isolate in the group is
// disposed, and there are no more live IsolateGroup objects that refer to it.
//
// Note that Isolate groups are reference counted, and
// the IsolateGroup type is a reference to one.
//
// Note that it's not going to be possible to pass shared JS objects
// across IsolateGroup boundary.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGroup {
    pub isolate_group_: *mut crate::src::init::isolate_group::IsolateGroup,
}

impl rt::Destroy for IsolateGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateGroup) { IsolateGroup::dtor(this) }
}

impl IsolateGroup {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).isolate_group_ == (*other).isolate_group_
    }
}

// *
// Isolate represents an isolated instance of the V8 engine.  V8 isolates have
// completely separate states.  Objects from one isolate must not be used in
// other isolates.  The embedder can create multiple isolates and use them in
// parallel in multiple threads.  An isolate can be entered by at most one
// thread at any given time.  The Locker/Unlocker API must be used to
// synchronize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate {
    pub _empty: u8,
}

// *
// Initial configuration parameters for a new Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_CreateParams {
    // *
    // Allows the host application to provide the address of a function that is
    // notified each time code is added, moved or removed.
    pub code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    // *
    // ResourceConstraints to use for the new Isolate.
    pub constraints: ResourceConstraints,
    // *
    // Explicitly specify a startup snapshot blob. The embedder owns the blob.
    // The embedder *must* ensure that the snapshot is from a trusted source.
    pub snapshot_blob: *const StartupData,
    // *
    // Enables the host application to provide a mechanism for recording
    // statistics counters.
    pub counter_lookup_callback: Option<unsafe fn(*const i8) -> *mut i32>,
    // *
    // Enables the host application to provide a mechanism for recording
    // histograms. The CreateHistogram function returns a
    // histogram which will later be passed to the AddHistogramSample
    // function.
    pub create_histogram_callback: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    pub add_histogram_sample_callback: Option<unsafe fn(*mut rt::c_void, i32)>,
    // *
    // The ArrayBuffer::Allocator to use for allocating and freeing the backing
    // store of ArrayBuffers.
    //
    // If the shared_ptr version is used, the Isolate instance and every
    // |BackingStore| allocated using this allocator hold a std::shared_ptr
    // to the allocator, in order to facilitate lifetime
    // management for the allocator instance.
    pub array_buffer_allocator: *mut ArrayBuffer_Allocator,
    pub array_buffer_allocator_shared: __Cr_shared_ptr_Allocator_b4011,
    // *
    // Specifies an optional nullptr-terminated array of raw addresses in the
    // embedder that V8 can match against during serialization and use for
    // deserialization. This array and its content must stay valid for the
    // entire lifetime of the isolate.
    pub external_references: *const isize,
    // *
    // Whether calling Atomics.wait (a function that may block) is allowed in
    // this isolate. This can also be configured via SetAllowAtomicsWait.
    pub allow_atomics_wait: bool,
    // *
    // Callbacks to invoke in case of fatal or OOM errors.
    pub fatal_error_callback: Option<unsafe fn(*const i8, *const i8)>,
    pub oom_error_callback: Option<unsafe fn(*const i8, *const OOMDetails)>,
    // *
    // A CppHeap used to construct the Isolate. V8 takes ownership of the
    // CppHeap passed this way.
    pub cpp_heap: *mut CppHeap,
}

impl rt::Destroy for Isolate_CreateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_CreateParams) { Isolate_CreateParams::dtor(this) }
}

impl Isolate_CreateParams {
    #[inline]
    pub unsafe fn v8_ctor_CreateParams_ref_9ecc7(this: *mut Self, p1: *const Self) {
        (*this).code_event_handler = (*p1).code_event_handler;
        (*this).constraints = (*p1).constraints;
        (*this).snapshot_blob = (*p1).snapshot_blob;
        (*this).counter_lookup_callback = (*p1).counter_lookup_callback;
        (*this).create_histogram_callback = (*p1).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*p1).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*p1).array_buffer_allocator;
        (*this).array_buffer_allocator_shared =
            __Cr_shared_ptr_Allocator_b4011::__Cr_new_shared_ptr_Allocator_ref_27440(
                (*p1).array_buffer_allocator_shared,
            );
        (*this).external_references = (*p1).external_references;
        (*this).allow_atomics_wait = (*p1).allow_atomics_wait;
        (*this).fatal_error_callback = (*p1).fatal_error_callback;
        (*this).oom_error_callback = (*p1).oom_error_callback;
        (*this).cpp_heap = (*p1).cpp_heap;
    }

    #[inline]
    pub unsafe fn v8_ctor_CreateParams_ref_fe9f0(this: *mut Self, p1: *mut Self) {
        (*this).code_event_handler = (*p1).code_event_handler;
        (*this).constraints = (*p1).constraints;
        (*this).snapshot_blob = (*p1).snapshot_blob;
        (*this).counter_lookup_callback = (*p1).counter_lookup_callback;
        (*this).create_histogram_callback = (*p1).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*p1).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*p1).array_buffer_allocator;
        (*this).array_buffer_allocator_shared =
            __Cr_shared_ptr_Allocator_b4011::__Cr_new_shared_ptr_Allocator_ref_b9865(
                &raw mut (*p1).array_buffer_allocator_shared,
            );
        (*this).external_references = (*p1).external_references;
        (*this).allow_atomics_wait = (*p1).allow_atomics_wait;
        (*this).fatal_error_callback = (*p1).fatal_error_callback;
        (*this).oom_error_callback = (*p1).oom_error_callback;
        (*this).cpp_heap = (*p1).cpp_heap;
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn v8_op_assign_CreateParams_ref_0abb9(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).code_event_handler = (*p1).code_event_handler;
        (*this).constraints = (*p1).constraints;
        (*this).snapshot_blob = (*p1).snapshot_blob;
        (*this).counter_lookup_callback = (*p1).counter_lookup_callback;
        (*this).create_histogram_callback = (*p1).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*p1).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*p1).array_buffer_allocator;
        __Cr_shared_ptr_Allocator_b4011::__Cr_op_assign_shared_ptr_Allocator_ref_2db9d(
            &raw mut (*this).array_buffer_allocator_shared,
            (*p1).array_buffer_allocator_shared,
        );
        (*this).external_references = (*p1).external_references;
        (*this).allow_atomics_wait = (*p1).allow_atomics_wait;
        (*this).fatal_error_callback = (*p1).fatal_error_callback;
        (*this).oom_error_callback = (*p1).oom_error_callback;
        (*this).cpp_heap = (*p1).cpp_heap;
        this
    }

    #[inline]
    pub unsafe fn v8_op_assign_CreateParams_ref_a0d29(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).code_event_handler = (*p1).code_event_handler;
        (*this).constraints = (*p1).constraints;
        (*this).snapshot_blob = (*p1).snapshot_blob;
        (*this).counter_lookup_callback = (*p1).counter_lookup_callback;
        (*this).create_histogram_callback = (*p1).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*p1).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*p1).array_buffer_allocator;
        __Cr_shared_ptr_Allocator_b4011::__Cr_op_assign_shared_ptr_Allocator_ref_efcd9(
            &raw mut (*this).array_buffer_allocator_shared,
            &raw mut (*p1).array_buffer_allocator_shared,
        );
        (*this).external_references = (*p1).external_references;
        (*this).allow_atomics_wait = (*p1).allow_atomics_wait;
        (*this).fatal_error_callback = (*p1).fatal_error_callback;
        (*this).oom_error_callback = (*p1).oom_error_callback;
        (*this).cpp_heap = (*p1).cpp_heap;
        this
    }
}

// *
// Stack-allocated class which sets the isolate for all operations
// executed within a local scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_Scope {
    pub v8_isolate_: *mut Isolate,
}

impl rt::Destroy for Isolate_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_Scope) { Isolate_Scope::dtor(this) }
}

impl Isolate_Scope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { v8_isolate_: isolate };
        Isolate::Enter(this.v8_isolate_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Isolate::Exit((*this).v8_isolate_); }
}

// *
// Assert that no Javascript code is invoked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_DisallowJavascriptExecutionScope {
    pub v8_isolate_: *mut Isolate,
    pub on_failure_: Isolate_DisallowJavascriptExecutionScope_OnFailure,
    pub was_execution_allowed_: bool,
}

impl rt::Destroy for Isolate_DisallowJavascriptExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_DisallowJavascriptExecutionScope) {
        Isolate_DisallowJavascriptExecutionScope::dtor(this)
    }
}

pub type Isolate_DisallowJavascriptExecutionScope_OnFailure = u32;
impl Isolate_DisallowJavascriptExecutionScope {
    pub const CRASH_ON_FAILURE: Isolate_DisallowJavascriptExecutionScope_OnFailure = 0;
    pub const THROW_ON_FAILURE: Isolate_DisallowJavascriptExecutionScope_OnFailure = 1;
    pub const DUMP_ON_FAILURE: Isolate_DisallowJavascriptExecutionScope_OnFailure = 2;
}

// *
// Introduce exception to DisallowJavascriptExecutionScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_AllowJavascriptExecutionScope {
    pub v8_isolate_: *mut Isolate,
    pub was_execution_allowed_assert_: bool,
    pub was_execution_allowed_throws_: bool,
    pub was_execution_allowed_dump_: bool,
}

impl rt::Destroy for Isolate_AllowJavascriptExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_AllowJavascriptExecutionScope) {
        Isolate_AllowJavascriptExecutionScope::dtor(this)
    }
}

// *
// Do not run microtasks while this scope is active, even if microtasks are
// automatically executed otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate_SuppressMicrotaskExecutionScope {
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub microtask_queue_: *mut MicrotaskQueue,
    pub previous_stack_height_: usize,
}

impl rt::Destroy for Isolate_SuppressMicrotaskExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Isolate_SuppressMicrotaskExecutionScope) {
        Isolate_SuppressMicrotaskExecutionScope::dtor(this)
    }
}

// *
// Types of garbage collections that can be requested via
// RequestGarbageCollectionForTesting.
pub type Isolate_GarbageCollectionType = u32;
impl Isolate {
    pub const kFullGarbageCollection: Isolate_GarbageCollectionType = 0;
    pub const kMinorGarbageCollection: Isolate_GarbageCollectionType = 1;
}

// *
// Features reported via the SetUseCounterCallback callback. Do not change
// assigned numbers of existing items; add new features to the end of this
// list.
// Dead features can be marked `V8_DEPRECATE_SOON`, then `V8_DEPRECATED`, and
// then finally be renamed to `kOBSOLETE_...` to stop embedders from using
// them.
pub type Isolate_UseCounterFeature = u32;
impl Isolate {
    pub const kUseAsm: Isolate_UseCounterFeature = 0;
    pub const kBreakIterator: Isolate_UseCounterFeature = 1;
    pub const kOBSOLETE_LegacyConst: Isolate_UseCounterFeature = 2;
    pub const kOBSOLETE_MarkDequeOverflow: Isolate_UseCounterFeature = 3;
    pub const kOBSOLETE_StoreBufferOverflow: Isolate_UseCounterFeature = 4;
    pub const kOBSOLETE_SlotsBufferOverflow: Isolate_UseCounterFeature = 5;
    pub const kOBSOLETE_ObjectObserve: Isolate_UseCounterFeature = 6;
    pub const kForcedGC: Isolate_UseCounterFeature = 7;
    pub const kSloppyMode: Isolate_UseCounterFeature = 8;
    pub const kStrictMode: Isolate_UseCounterFeature = 9;
    pub const kOBSOLETE_StrongMode: Isolate_UseCounterFeature = 10;
    pub const kRegExpPrototypeStickyGetter: Isolate_UseCounterFeature = 11;
    pub const kRegExpPrototypeToString: Isolate_UseCounterFeature = 12;
    pub const kRegExpPrototypeUnicodeGetter: Isolate_UseCounterFeature = 13;
    pub const kOBSOLETE_IntlV8Parse: Isolate_UseCounterFeature = 14;
    pub const kOBSOLETE_IntlPattern: Isolate_UseCounterFeature = 15;
    pub const kOBSOLETE_IntlResolved: Isolate_UseCounterFeature = 16;
    pub const kOBSOLETE_PromiseChain: Isolate_UseCounterFeature = 17;
    pub const kOBSOLETE_PromiseAccept: Isolate_UseCounterFeature = 18;
    pub const kOBSOLETE_PromiseDefer: Isolate_UseCounterFeature = 19;
    pub const kHtmlCommentInExternalScript: Isolate_UseCounterFeature = 20;
    pub const kHtmlComment: Isolate_UseCounterFeature = 21;
    pub const kSloppyModeBlockScopedFunctionRedefinition: Isolate_UseCounterFeature = 22;
    pub const kForInInitializer: Isolate_UseCounterFeature = 23;
    pub const kOBSOLETE_ArrayProtectorDirtied: Isolate_UseCounterFeature = 24;
    pub const kArraySpeciesModified: Isolate_UseCounterFeature = 25;
    pub const kArrayPrototypeConstructorModified: Isolate_UseCounterFeature = 26;
    pub const kOBSOLETE_ArrayInstanceProtoModified: Isolate_UseCounterFeature = 27;
    pub const kArrayInstanceConstructorModified: Isolate_UseCounterFeature = 28;
    pub const kOBSOLETE_LegacyFunctionDeclaration: Isolate_UseCounterFeature = 29;
    pub const kOBSOLETE_RegExpPrototypeSourceGetter: Isolate_UseCounterFeature = 30;
    pub const kOBSOLETE_RegExpPrototypeOldFlagGetter: Isolate_UseCounterFeature = 31;
    pub const kDecimalWithLeadingZeroInStrictMode: Isolate_UseCounterFeature = 32;
    pub const kLegacyDateParser: Isolate_UseCounterFeature = 33;
    pub const kDefineGetterOrSetterWouldThrow: Isolate_UseCounterFeature = 34;
    pub const kFunctionConstructorReturnedUndefined: Isolate_UseCounterFeature = 35;
    pub const kAssigmentExpressionLHSIsCallInSloppy: Isolate_UseCounterFeature = 36;
    pub const kAssigmentExpressionLHSIsCallInStrict: Isolate_UseCounterFeature = 37;
    pub const kPromiseConstructorReturnedUndefined: Isolate_UseCounterFeature = 38;
    pub const kOBSOLETE_ConstructorNonUndefinedPrimitiveReturn: Isolate_UseCounterFeature = 39;
    pub const kOBSOLETE_LabeledExpressionStatement: Isolate_UseCounterFeature = 40;
    pub const kOBSOLETE_LineOrParagraphSeparatorAsLineTerminator: Isolate_UseCounterFeature = 41;
    pub const kIndexAccessor: Isolate_UseCounterFeature = 42;
    pub const kErrorCaptureStackTrace: Isolate_UseCounterFeature = 43;
    pub const kErrorPrepareStackTrace: Isolate_UseCounterFeature = 44;
    pub const kErrorStackTraceLimit: Isolate_UseCounterFeature = 45;
    pub const kWebAssemblyInstantiation: Isolate_UseCounterFeature = 46;
    pub const kDeoptimizerDisableSpeculation: Isolate_UseCounterFeature = 47;
    pub const kOBSOLETE_ArrayPrototypeSortJSArrayModifiedPrototype: Isolate_UseCounterFeature = 48;
    pub const kFunctionTokenOffsetTooLongForToString: Isolate_UseCounterFeature = 49;
    pub const kWasmSharedMemory: Isolate_UseCounterFeature = 50;
    pub const kWasmThreadOpcodes: Isolate_UseCounterFeature = 51;
    pub const kOBSOLETE_AtomicsNotify: Isolate_UseCounterFeature = 52;
    pub const kOBSOLETE_AtomicsWake: Isolate_UseCounterFeature = 53;
    pub const kCollator: Isolate_UseCounterFeature = 54;
    pub const kNumberFormat: Isolate_UseCounterFeature = 55;
    pub const kDateTimeFormat: Isolate_UseCounterFeature = 56;
    pub const kPluralRules: Isolate_UseCounterFeature = 57;
    pub const kRelativeTimeFormat: Isolate_UseCounterFeature = 58;
    pub const kLocale: Isolate_UseCounterFeature = 59;
    pub const kListFormat: Isolate_UseCounterFeature = 60;
    pub const kSegmenter: Isolate_UseCounterFeature = 61;
    pub const kStringLocaleCompare: Isolate_UseCounterFeature = 62;
    pub const kOBSOLETE_StringToLocaleUpperCase: Isolate_UseCounterFeature = 63;
    pub const kStringToLocaleLowerCase: Isolate_UseCounterFeature = 64;
    pub const kNumberToLocaleString: Isolate_UseCounterFeature = 65;
    pub const kDateToLocaleString: Isolate_UseCounterFeature = 66;
    pub const kDateToLocaleDateString: Isolate_UseCounterFeature = 67;
    pub const kDateToLocaleTimeString: Isolate_UseCounterFeature = 68;
    pub const kAttemptOverrideReadOnlyOnPrototypeSloppy: Isolate_UseCounterFeature = 69;
    pub const kAttemptOverrideReadOnlyOnPrototypeStrict: Isolate_UseCounterFeature = 70;
    pub const kOBSOLETE_OptimizedFunctionWithOneShotBytecode: Isolate_UseCounterFeature = 71;
    pub const kRegExpMatchIsTrueishOnNonJSRegExp: Isolate_UseCounterFeature = 72;
    pub const kRegExpMatchIsFalseishOnJSRegExp: Isolate_UseCounterFeature = 73;
    pub const kOBSOLETE_DateGetTimezoneOffset: Isolate_UseCounterFeature = 74;
    pub const kStringNormalize: Isolate_UseCounterFeature = 75;
    pub const kCallSiteAPIGetFunctionSloppyCall: Isolate_UseCounterFeature = 76;
    pub const kCallSiteAPIGetThisSloppyCall: Isolate_UseCounterFeature = 77;
    pub const kOBSOLETE_RegExpMatchAllWithNonGlobalRegExp: Isolate_UseCounterFeature = 78;
    pub const kRegExpExecCalledOnSlowRegExp: Isolate_UseCounterFeature = 79;
    pub const kRegExpReplaceCalledOnSlowRegExp: Isolate_UseCounterFeature = 80;
    pub const kDisplayNames: Isolate_UseCounterFeature = 81;
    pub const kSharedArrayBufferConstructed: Isolate_UseCounterFeature = 82;
    pub const kArrayPrototypeHasElements: Isolate_UseCounterFeature = 83;
    pub const kObjectPrototypeHasElements: Isolate_UseCounterFeature = 84;
    pub const kNumberFormatStyleUnit: Isolate_UseCounterFeature = 85;
    pub const kDateTimeFormatRange: Isolate_UseCounterFeature = 86;
    pub const kDateTimeFormatDateTimeStyle: Isolate_UseCounterFeature = 87;
    pub const kBreakIteratorTypeWord: Isolate_UseCounterFeature = 88;
    pub const kBreakIteratorTypeLine: Isolate_UseCounterFeature = 89;
    pub const kInvalidatedArrayBufferDetachingProtector: Isolate_UseCounterFeature = 90;
    pub const kInvalidatedArrayConstructorProtector: Isolate_UseCounterFeature = 91;
    pub const kInvalidatedArrayIteratorLookupChainProtector: Isolate_UseCounterFeature = 92;
    pub const kInvalidatedArraySpeciesLookupChainProtector: Isolate_UseCounterFeature = 93;
    pub const kInvalidatedIsConcatSpreadableLookupChainProtector: Isolate_UseCounterFeature = 94;
    pub const kInvalidatedMapIteratorLookupChainProtector: Isolate_UseCounterFeature = 95;
    pub const kInvalidatedNoElementsProtector: Isolate_UseCounterFeature = 96;
    pub const kInvalidatedPromiseHookProtector: Isolate_UseCounterFeature = 97;
    pub const kInvalidatedPromiseResolveLookupChainProtector: Isolate_UseCounterFeature = 98;
    pub const kInvalidatedPromiseSpeciesLookupChainProtector: Isolate_UseCounterFeature = 99;
    pub const kInvalidatedPromiseThenLookupChainProtector: Isolate_UseCounterFeature = 100;
    pub const kInvalidatedRegExpSpeciesLookupChainProtector: Isolate_UseCounterFeature = 101;
    pub const kInvalidatedSetIteratorLookupChainProtector: Isolate_UseCounterFeature = 102;
    pub const kInvalidatedStringIteratorLookupChainProtector: Isolate_UseCounterFeature = 103;
    pub const kInvalidatedStringLengthOverflowLookupChainProtector: Isolate_UseCounterFeature = 104;
    pub const kInvalidatedTypedArraySpeciesLookupChainProtector: Isolate_UseCounterFeature = 105;
    pub const kWasmSimdOpcodes: Isolate_UseCounterFeature = 106;
    pub const kVarRedeclaredCatchBinding: Isolate_UseCounterFeature = 107;
    pub const kWasmRefTypes: Isolate_UseCounterFeature = 108;
    pub const kWasmBulkMemory: Isolate_UseCounterFeature = 109;
    pub const kWasmMultiValue: Isolate_UseCounterFeature = 110;
    pub const kWasmExceptionHandling: Isolate_UseCounterFeature = 111;
    pub const kInvalidatedMegaDOMProtector: Isolate_UseCounterFeature = 112;
    pub const kFunctionPrototypeArguments: Isolate_UseCounterFeature = 113;
    pub const kFunctionPrototypeCaller: Isolate_UseCounterFeature = 114;
    pub const kTurboFanOsrCompileStarted: Isolate_UseCounterFeature = 115;
    pub const kAsyncStackTaggingCreateTaskCall: Isolate_UseCounterFeature = 116;
    pub const kDurationFormat: Isolate_UseCounterFeature = 117;
    pub const kInvalidatedNumberStringNotRegexpLikeProtector: Isolate_UseCounterFeature = 118;
    pub const kOBSOLETE_RegExpUnicodeSetIncompatibilitiesWithUnicodeMode: Isolate_UseCounterFeature = 119;
    pub const kOBSOLETE_ImportAssertionDeprecatedSyntax: Isolate_UseCounterFeature = 120;
    pub const kLocaleInfoObsoletedGetters: Isolate_UseCounterFeature = 121;
    pub const kLocaleInfoFunctions: Isolate_UseCounterFeature = 122;
    pub const kCompileHintsMagicAll: Isolate_UseCounterFeature = 123;
    pub const kInvalidatedNoProfilingProtector: Isolate_UseCounterFeature = 124;
    pub const kWasmMemory64: Isolate_UseCounterFeature = 125;
    pub const kWasmMultiMemory: Isolate_UseCounterFeature = 126;
    pub const kWasmGC: Isolate_UseCounterFeature = 127;
    pub const kWasmImportedStrings: Isolate_UseCounterFeature = 128;
    pub const kSourceMappingUrlMagicCommentAtSign: Isolate_UseCounterFeature = 129;
    pub const kTemporalObject: Isolate_UseCounterFeature = 130;
    pub const kWasmModuleCompilation: Isolate_UseCounterFeature = 131;
    pub const kInvalidatedNoUndetectableObjectsProtector: Isolate_UseCounterFeature = 132;
    pub const kWasmJavaScriptPromiseIntegration: Isolate_UseCounterFeature = 133;
    pub const kWasmReturnCall: Isolate_UseCounterFeature = 134;
    pub const kWasmExtendedConst: Isolate_UseCounterFeature = 135;
    pub const kWasmRelaxedSimd: Isolate_UseCounterFeature = 136;
    pub const kWasmTypeReflection: Isolate_UseCounterFeature = 137;
    pub const kWasmExnRef: Isolate_UseCounterFeature = 138;
    pub const kWasmTypedFuncRef: Isolate_UseCounterFeature = 139;
    pub const kInvalidatedStringWrapperToPrimitiveProtector: Isolate_UseCounterFeature = 140;
    pub const kDocumentAllLegacyCall: Isolate_UseCounterFeature = 141;
    pub const kDocumentAllLegacyConstruct: Isolate_UseCounterFeature = 142;
    pub const kConsoleContext: Isolate_UseCounterFeature = 143;
    pub const kWasmImportedStringsUtf8: Isolate_UseCounterFeature = 144;
    pub const kResizableArrayBuffer: Isolate_UseCounterFeature = 145;
    pub const kGrowableSharedArrayBuffer: Isolate_UseCounterFeature = 146;
    pub const kArrayByCopy: Isolate_UseCounterFeature = 147;
    pub const kArrayFromAsync: Isolate_UseCounterFeature = 148;
    pub const kIteratorMethods: Isolate_UseCounterFeature = 149;
    pub const kPromiseAny: Isolate_UseCounterFeature = 150;
    pub const kSetMethods: Isolate_UseCounterFeature = 151;
    pub const kArrayFindLast: Isolate_UseCounterFeature = 152;
    pub const kArrayGroup: Isolate_UseCounterFeature = 153;
    pub const kArrayBufferTransfer: Isolate_UseCounterFeature = 154;
    pub const kPromiseWithResolvers: Isolate_UseCounterFeature = 155;
    pub const kAtomicsWaitAsync: Isolate_UseCounterFeature = 156;
    pub const kExtendingNonExtensibleWithPrivate: Isolate_UseCounterFeature = 157;
    pub const kPromiseTry: Isolate_UseCounterFeature = 158;
    pub const kStringReplaceAll: Isolate_UseCounterFeature = 159;
    pub const kStringWellFormed: Isolate_UseCounterFeature = 160;
    pub const kWeakReferences: Isolate_UseCounterFeature = 161;
    pub const kErrorIsError: Isolate_UseCounterFeature = 162;
    pub const kInvalidatedTypedArrayLengthLookupChainProtector: Isolate_UseCounterFeature = 163;
    pub const kRegExpEscape: Isolate_UseCounterFeature = 164;
    pub const kFloat16Array: Isolate_UseCounterFeature = 165;
    pub const kExplicitResourceManagement: Isolate_UseCounterFeature = 166;
    pub const kWasmBranchHinting: Isolate_UseCounterFeature = 167;
    pub const kWasmMutableGlobals: Isolate_UseCounterFeature = 168;
    pub const kUint8ArrayToFromBase64AndHex: Isolate_UseCounterFeature = 169;
    pub const kAtomicsPause: Isolate_UseCounterFeature = 170;
    pub const kTopLevelAwait: Isolate_UseCounterFeature = 171;
    pub const kLogicalAssignment: Isolate_UseCounterFeature = 172;
    pub const kNullishCoalescing: Isolate_UseCounterFeature = 173;
    pub const kInvalidatedNoDateTimeConfigurationChangeProtector: Isolate_UseCounterFeature = 174;
    pub const kWasmNonTrappingFloatToInt: Isolate_UseCounterFeature = 175;
    pub const kWasmSignExtensionOps: Isolate_UseCounterFeature = 176;
    pub const kRegExpCompile: Isolate_UseCounterFeature = 177;
    pub const kRegExpStaticProperties: Isolate_UseCounterFeature = 178;
    pub const kRegExpStaticPropertiesWithLastMatch: Isolate_UseCounterFeature = 179;
    pub const kWithStatement: Isolate_UseCounterFeature = 180;
    pub const kHtmlWrapperMethods: Isolate_UseCounterFeature = 181;
    pub const kWasmCustomDescriptors: Isolate_UseCounterFeature = 182;
    pub const kOBSOLETE_WasmResizableBuffers: Isolate_UseCounterFeature = 183;
    pub const kInvalidatedArrayBufferMutableProtector: Isolate_UseCounterFeature = 184;
    pub const kHoleyArrayReadthrough: Isolate_UseCounterFeature = 185;
    pub const kWasmGCAllocation: Isolate_UseCounterFeature = 186;
    pub const kModuleNamespaceMissingDefaultWithStarExport: Isolate_UseCounterFeature = 187;
    pub const kRegExpMatcherFlagsMismatch: Isolate_UseCounterFeature = 188;
    pub const kRegExpCustomSpecies: Isolate_UseCounterFeature = 189;
    pub const kWasmWideArithmetic: Isolate_UseCounterFeature = 190;
    pub const kBigInt: Isolate_UseCounterFeature = 191;
    pub const kExtendingNonExtensibleWithPrivateProxyTrap: Isolate_UseCounterFeature = 192;
    pub const kUseCounterFeatureCount: Isolate_UseCounterFeature = 193;
}

pub type Isolate_MessageErrorLevel = u32;
impl Isolate {
    pub const kMessageLog: Isolate_MessageErrorLevel = 1 << 0;
    pub const kMessageDebug: Isolate_MessageErrorLevel = 1 << 1;
    pub const kMessageInfo: Isolate_MessageErrorLevel = 1 << 2;
    pub const kMessageError: Isolate_MessageErrorLevel = 1 << 3;
    pub const kMessageWarning: Isolate_MessageErrorLevel = 1 << 4;
    pub const kMessageAll: Isolate_MessageErrorLevel = Isolate::kMessageLog
        | Isolate::kMessageDebug
        | Isolate::kMessageInfo
        | Isolate::kMessageError
        | Isolate::kMessageWarning;
}

// The different priorities that an isolate can have.
pub type Isolate_Priority = i32;
pub mod isolate_priority {
    pub const kBestEffort: i32 = 0;
    pub const kUserVisible: i32 = 1;
    pub const kUserBlocking: i32 = 2;
}

impl Isolate {
    // *
    // Schedules a v8::Exception::Error with the given message.
    // See ThrowException for more details. Templatized to provide compile-time
    // errors in case of too long strings (see v8::String::NewFromUtf8Literal).
    #[inline]
    pub unsafe fn ThrowError_17(this: *mut Self, message: *const [i8; 17]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_17(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_19(this: *mut Self, message: *const [i8; 19]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_19(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_20(this: *mut Self, message: *const [i8; 20]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_20(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_21(this: *mut Self, message: *const [i8; 21]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_21(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_22(this: *mut Self, message: *const [i8; 22]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_22(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_23(this: *mut Self, message: *const [i8; 23]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_23(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_24(this: *mut Self, message: *const [i8; 24]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_24(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_25(this: *mut Self, message: *const [i8; 25]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_25(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_27(this: *mut Self, message: *const [i8; 27]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_27(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_28(this: *mut Self, message: *const [i8; 28]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_28(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_29(this: *mut Self, message: *const [i8; 29]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_29(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_32(this: *mut Self, message: *const [i8; 32]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_32(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_35(this: *mut Self, message: *const [i8; 35]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_35(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_36(this: *mut Self, message: *const [i8; 36]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_36(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_41(this: *mut Self, message: *const [i8; 41]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_41(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_42(this: *mut Self, message: *const [i8; 42]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_42(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_43(this: *mut Self, message: *const [i8; 43]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_43(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_49(this: *mut Self, message: *const [i8; 49]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_49(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_51(this: *mut Self, message: *const [i8; 51]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_51(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_53(this: *mut Self, message: *const [i8; 53]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_53(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_57(this: *mut Self, message: *const [i8; 57]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_57(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_60(this: *mut Self, message: *const [i8; 60]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_60(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_64(this: *mut Self, message: *const [i8; 64]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_64(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_66(this: *mut Self, message: *const [i8; 66]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_66(this, message, new_string_type::kNormal))
    }

    pub const kMinCodePagesBufferSize: usize = 32;
}

// *
// Time zone redetection indicator for
// DateTimeConfigurationChangeNotification.
//
// kSkip indicates V8 that the notification should not trigger redetecting
// host time zone. kRedetect indicates V8 that host time zone should be
// redetected, and used to set the default time zone.
//
// The host time zone detection may require file system access or similar
// operations unlikely to be available inside a sandbox. If v8 is run inside a
// sandbox, the host time zone has to be detected outside the sandbox before
// calling DateTimeConfigurationChangeNotification function.
pub type Isolate_TimeZoneDetection = i32;
pub mod isolate_time_zone_detection {
    pub const kSkip: i32 = 0;
    pub const kRedetect: i32 = 1;
}

impl Isolate {
    #[inline(always)]
    pub unsafe fn SetData(this: *mut Self, slot: u32, data: *mut rt::c_void) {
        Internals::SetEmbedderData(this, slot, data);
    }

    #[inline(always)]
    pub unsafe fn GetData(this: *mut Self, slot: u32) -> *mut rt::c_void { Internals::GetEmbedderData(this, slot) }

    #[inline(always)]
    pub unsafe fn GetNumberOfDataSlots() -> u32 { Internals::kNumIsolateDataSlots }
}
