// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-isolate.h

use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{JitCodeEvent, OOMDetails};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::{Internals, VALUE_HELPER_EMPTY};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_value::Value;
use crate::lib::memory::shared_ptr;
use crate::src::execution::isolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::init::isolate_group;

/// A set of constraints that specifies the limits of the runtime's memory use.
/// You must set the heap size before initializing the VM - the size cannot be
/// adjusted after the VM is initialized.
///
/// If you are using threads then you should hold the V8::Locker lock while
/// setting the stack limit and you must set a non-default stack limit separately
/// for each thread.
///
/// The arguments for set_max_semi_space_size, set_max_old_space_size,
/// set_max_executable_size, set_code_range_size specify limits in MB.
///
/// The argument for set_max_semi_space_size_in_kb is in KB.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints {
    pub code_range_size: usize,
    pub max_old_generation_size: usize,
    pub max_young_generation_size: usize,
    pub initial_old_generation_size: usize,
    pub initial_young_generation_size: usize,
    pub physical_memory_size: usize,
    pub stack_limit: *mut u32,
}

impl ResourceConstraints {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code_range_size: 0,
            max_old_generation_size: 0,
            max_young_generation_size: 0,
            initial_old_generation_size: 0,
            initial_young_generation_size: 0,
            physical_memory_size: 0,
            stack_limit: std::ptr::null_mut::<u32>(),
        }
    }

    /// The address beyond which the VM's stack may not grow.
    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> *mut u32 { (*this).stack_limit }

    /// The amount of virtual memory reserved for generated code. This is relevant
    /// for 64-bit architectures that rely on code range for calls in code.
    ///
    /// When V8_COMPRESS_POINTERS_IN_SHARED_CAGE is defined, there is a shared
    /// process-wide code range that is lazily initialized. This value is used to
    /// configure that shared code range when the first Isolate is
    /// created. Subsequent Isolates ignore this value.
    #[inline]
    pub unsafe fn code_range_size_in_bytes(this: *const Self) -> usize { (*this).code_range_size }

    #[inline]
    pub unsafe fn set_code_range_size_in_bytes(this: *mut Self, limit: usize) { (*this).code_range_size = limit; }

    /// The maximum size of the old generation.
    /// When the old generation approaches this limit, V8 will perform series of
    /// garbage collections and invoke the near_heap_limit_callback.
    /// If the garbage collections do not help and the callback does not
    /// increase the limit, then V8 will crash with V8::fatal_process_out_of_memory.
    #[inline]
    pub unsafe fn max_old_generation_size_in_bytes(this: *const Self) -> usize { (*this).max_old_generation_size }

    #[inline]
    pub unsafe fn set_max_old_generation_size_in_bytes(this: *mut Self, limit: usize) {
        (*this).max_old_generation_size = limit;
    }

    /// The maximum size of the young generation, which consists of two semi-spaces
    /// and a large object space. This affects frequency of Scavenge garbage
    /// collections and should be typically much smaller that the old generation.
    #[inline]
    pub unsafe fn max_young_generation_size_in_bytes(this: *const Self) -> usize { (*this).max_young_generation_size }

    #[inline]
    pub unsafe fn set_max_young_generation_size_in_bytes(this: *mut Self, limit: usize) {
        (*this).max_young_generation_size = limit;
    }

    #[inline]
    pub unsafe fn initial_old_generation_size_in_bytes(this: *const Self) -> usize {
        (*this).initial_old_generation_size
    }

    #[inline]
    pub unsafe fn set_initial_old_generation_size_in_bytes(this: *mut Self, initial_size: usize) {
        (*this).initial_old_generation_size = initial_size;
    }

    #[inline]
    pub unsafe fn initial_young_generation_size_in_bytes(this: *const Self) -> usize {
        (*this).initial_young_generation_size
    }

    #[inline]
    pub unsafe fn set_initial_young_generation_size_in_bytes(this: *mut Self, initial_size: usize) {
        (*this).initial_young_generation_size = initial_size;
    }

    #[inline]
    pub unsafe fn physical_memory_size_in_bytes(this: *const Self) -> usize { (*this).physical_memory_size }
}

#[cfg(not(feature = "libv8.so"))]
/// Memory pressure level for the memory_pressure_notification.
/// kNone hints V8 that there is no memory pressure.
/// Moderate hints V8 to speed up incremental garbage collection at the cost of
/// of higher latency due to garbage collection pauses.
/// Critical hints V8 to free memory as soon as possible. Garbage collection
/// pauses at this level will be large.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressureLevel {
    None,
    Moderate,
    Critical,
}

/// Signal for dependants of contexts. Useful for
/// `context_disposed_notification()` to implement different strategies.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextDependants {
    /// Context has no dependants. These are usually top-level contexts.
    NoDependants,
    /// Context has some dependants, i.e., it may depend on other contexts. This
    /// is usually the case for inner contexts.
    SomeDependants,
}

/// The set of V8 isolates in a process is partitioned into groups. Each group
/// has its own sandbox (if V8 was configured with support for the sandbox) and
/// pointer-compression cage (if configured with pointer compression).
///
/// By default, all isolates are placed in the same group. This is the most
/// efficient configuration in terms of speed and memory use. However, with
/// pointer compression enabled, total heap usage of isolates in a group
/// cannot exceed 4 GB, not counting array buffers and other off-heap storage.
/// Using multiple isolate groups can allow embedders to allocate more than 4GB
/// of objects with pointer compression enabled, if the embedder's use case can
/// span multiple isolates.
///
/// Creating an isolate group reserves a range of virtual memory addresses. A
/// group's memory mapping will be released when the last isolate in the group is
/// disposed, and there are no more live IsolateGroup objects that refer to it.
///
/// Note that Isolate groups are reference counted, and
/// the IsolateGroup type is a reference to one.
///
/// Note that it's not going to be possible to pass shared JS objects
/// across IsolateGroup boundary.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGroup {
    pub isolate_group: *mut isolate_group::IsolateGroup,
}

impl IsolateGroup {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool { (*this).isolate_group == (*other).isolate_group }
}

impl rt::Destroy for IsolateGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateGroup) { IsolateGroup::destroy(this) }
}

/// Isolate represents an isolated instance of the V8 engine.  V8 isolates have
/// completely separate states.  Objects from one isolate must not be used in
/// other isolates.  The embedder can create multiple isolates and use them in
/// parallel in multiple threads.  An isolate can be entered by at most one
/// thread at any given time.  The Locker/Unlocker API must be used to
/// synchronize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
/// Initial configuration parameters for a new Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateParams {
    /// Allows the host application to provide the address of a function that is
    /// notified each time code is added, moved or removed.
    pub code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
    /// ResourceConstraints to use for the new Isolate.
    pub constraints: ResourceConstraints,
    /// Explicitly specify a startup snapshot blob. The embedder owns the blob.
    /// The embedder *must* ensure that the snapshot is from a trusted source.
    pub snapshot_blob: *const StartupData,
    /// Enables the host application to provide a mechanism for recording
    /// statistics counters.
    pub counter_lookup_callback: Option<unsafe fn(*const i8) -> *mut i32>,
    /// Enables the host application to provide a mechanism for recording
    /// histograms. The create_histogram function returns a
    /// histogram which will later be passed to the add_histogram_sample
    /// function.
    pub create_histogram_callback: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    pub add_histogram_sample_callback: Option<unsafe fn(*mut rt::c_void, i32)>,
    /// The ArrayBuffer::Allocator to use for allocating and freeing the backing
    /// store of ArrayBuffers.
    ///
    /// If the shared_ptr version is used, the Isolate instance and every
    /// |BackingStore| allocated using this allocator hold a std::shared_ptr
    /// to the allocator, in order to facilitate lifetime
    /// management for the allocator instance.
    pub array_buffer_allocator: *mut ArrayBufferAllocator,
    pub array_buffer_allocator_shared: shared_ptr<ArrayBufferAllocator>,
    /// Specifies an optional nullptr-terminated array of raw addresses in the
    /// embedder that V8 can match against during serialization and use for
    /// deserialization. This array and its content must stay valid for the
    /// entire lifetime of the isolate.
    pub external_references: *const isize,
    /// Whether calling Atomics.wait (a function that may block) is allowed in
    /// this isolate. This can also be configured via set_allow_atomics_wait.
    pub allow_atomics_wait: bool,
    /// Callbacks to invoke in case of fatal or OOM errors.
    pub fatal_error_callback: Option<unsafe fn(*const i8, *const i8)>,
    pub oom_error_callback: Option<unsafe fn(*const i8, *const OOMDetails)>,
    /// A CppHeap used to construct the Isolate. V8 takes ownership of the
    /// CppHeap passed this way.
    pub cpp_heap: *mut CppHeap,
}

impl CreateParams {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).code_event_handler = (*other).code_event_handler;
        (*this).constraints = (*other).constraints;
        (*this).snapshot_blob = (*other).snapshot_blob;
        (*this).counter_lookup_callback = (*other).counter_lookup_callback;
        (*this).create_histogram_callback = (*other).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*other).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*other).array_buffer_allocator;
        (*this).array_buffer_allocator_shared =
            <shared_ptr<ArrayBufferAllocator>>::new_copy((*other).array_buffer_allocator_shared);
        (*this).external_references = (*other).external_references;
        (*this).allow_atomics_wait = (*other).allow_atomics_wait;
        (*this).fatal_error_callback = (*other).fatal_error_callback;
        (*this).oom_error_callback = (*other).oom_error_callback;
        (*this).cpp_heap = (*other).cpp_heap;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).code_event_handler = (*other).code_event_handler;
        (*this).constraints = (*other).constraints;
        (*this).snapshot_blob = (*other).snapshot_blob;
        (*this).counter_lookup_callback = (*other).counter_lookup_callback;
        (*this).create_histogram_callback = (*other).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*other).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*other).array_buffer_allocator;
        (*this).array_buffer_allocator_shared =
            <shared_ptr<ArrayBufferAllocator>>::new_move(&raw mut (*other).array_buffer_allocator_shared);
        (*this).external_references = (*other).external_references;
        (*this).allow_atomics_wait = (*other).allow_atomics_wait;
        (*this).fatal_error_callback = (*other).fatal_error_callback;
        (*this).oom_error_callback = (*other).oom_error_callback;
        (*this).cpp_heap = (*other).cpp_heap;
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).code_event_handler = (*other).code_event_handler;
        (*this).constraints = (*other).constraints;
        (*this).snapshot_blob = (*other).snapshot_blob;
        (*this).counter_lookup_callback = (*other).counter_lookup_callback;
        (*this).create_histogram_callback = (*other).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*other).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*other).array_buffer_allocator;
        <shared_ptr<ArrayBufferAllocator>>::assign(
            &raw mut (*this).array_buffer_allocator_shared,
            (*other).array_buffer_allocator_shared,
        );
        (*this).external_references = (*other).external_references;
        (*this).allow_atomics_wait = (*other).allow_atomics_wait;
        (*this).fatal_error_callback = (*other).fatal_error_callback;
        (*this).oom_error_callback = (*other).oom_error_callback;
        (*this).cpp_heap = (*other).cpp_heap;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).code_event_handler = (*other).code_event_handler;
        (*this).constraints = (*other).constraints;
        (*this).snapshot_blob = (*other).snapshot_blob;
        (*this).counter_lookup_callback = (*other).counter_lookup_callback;
        (*this).create_histogram_callback = (*other).create_histogram_callback;
        (*this).add_histogram_sample_callback = (*other).add_histogram_sample_callback;
        (*this).array_buffer_allocator = (*other).array_buffer_allocator;
        <shared_ptr<ArrayBufferAllocator>>::assign_move(
            &raw mut (*this).array_buffer_allocator_shared,
            &raw mut (*other).array_buffer_allocator_shared,
        );
        (*this).external_references = (*other).external_references;
        (*this).allow_atomics_wait = (*other).allow_atomics_wait;
        (*this).fatal_error_callback = (*other).fatal_error_callback;
        (*this).oom_error_callback = (*other).oom_error_callback;
        (*this).cpp_heap = (*other).cpp_heap;
        this
    }
}

impl rt::Destroy for CreateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateParams) { CreateParams::destroy(this) }
}

/// Stack-allocated class which sets the isolate for all operations
/// executed within a local scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateScope {
    pub v8_isolate: *mut Isolate,
}

impl IsolateScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { v8_isolate: isolate };
        Isolate::enter(this.v8_isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Isolate::exit((*this).v8_isolate); }
}

impl rt::Destroy for IsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateScope) { IsolateScope::destroy(this) }
}

/// Assert that no Javascript code is invoked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowJavascriptExecutionScope {
    pub v8_isolate: *mut Isolate,
    pub on_failure: OnFailure,
    pub was_execution_allowed: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnFailure {
    CRASH_ON_FAILURE,
    THROW_ON_FAILURE,
    DUMP_ON_FAILURE,
}

impl rt::Destroy for DisallowJavascriptExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowJavascriptExecutionScope) { DisallowJavascriptExecutionScope::destroy(this) }
}

/// Introduce exception to DisallowJavascriptExecutionScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowJavascriptExecutionScope {
    pub v8_isolate: *mut Isolate,
    pub was_execution_allowed_assert: bool,
    pub was_execution_allowed_throws: bool,
    pub was_execution_allowed_dump: bool,
}

impl rt::Destroy for AllowJavascriptExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowJavascriptExecutionScope) { AllowJavascriptExecutionScope::destroy(this) }
}

/// Do not run microtasks while this scope is active, even if microtasks are
/// automatically executed otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuppressMicrotaskExecutionScope {
    pub i_isolate: *mut isolate::Isolate,
    pub microtask_queue: *mut MicrotaskQueue,
    pub previous_stack_height: usize,
}

impl rt::Destroy for SuppressMicrotaskExecutionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuppressMicrotaskExecutionScope) { SuppressMicrotaskExecutionScope::destroy(this) }
}

/// Types of garbage collections that can be requested via
/// request_garbage_collection_for_testing.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GarbageCollectionType {
    FullGarbageCollection,
    MinorGarbageCollection,
}

/// Features reported via the set_use_counter_callback callback. Do not change
/// assigned numbers of existing items; add new features to the end of this
/// list.
/// Dead features can be marked `V8_DEPRECATE_SOON`, then `V8_DEPRECATED`, and
/// then finally be renamed to `kOBSOLETE_...` to stop embedders from using
/// them.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UseCounterFeature {
    UseAsm = 0,
    BreakIterator = 1,
    OBSOLETE_LegacyConst = 2,
    OBSOLETE_MarkDequeOverflow = 3,
    OBSOLETE_StoreBufferOverflow = 4,
    OBSOLETE_SlotsBufferOverflow = 5,
    OBSOLETE_ObjectObserve = 6,
    ForcedGC = 7,
    SloppyMode = 8,
    StrictMode = 9,
    OBSOLETE_StrongMode = 10,
    RegExpPrototypeStickyGetter = 11,
    RegExpPrototypeToString = 12,
    RegExpPrototypeUnicodeGetter = 13,
    OBSOLETE_IntlV8Parse = 14,
    OBSOLETE_IntlPattern = 15,
    OBSOLETE_IntlResolved = 16,
    OBSOLETE_PromiseChain = 17,
    OBSOLETE_PromiseAccept = 18,
    OBSOLETE_PromiseDefer = 19,
    HtmlCommentInExternalScript = 20,
    HtmlComment = 21,
    SloppyModeBlockScopedFunctionRedefinition = 22,
    ForInInitializer = 23,
    OBSOLETE_ArrayProtectorDirtied = 24,
    ArraySpeciesModified = 25,
    ArrayPrototypeConstructorModified = 26,
    OBSOLETE_ArrayInstanceProtoModified = 27,
    ArrayInstanceConstructorModified = 28,
    OBSOLETE_LegacyFunctionDeclaration = 29,
    OBSOLETE_RegExpPrototypeSourceGetter = 30,
    OBSOLETE_RegExpPrototypeOldFlagGetter = 31,
    DecimalWithLeadingZeroInStrictMode = 32,
    LegacyDateParser = 33,
    DefineGetterOrSetterWouldThrow = 34,
    FunctionConstructorReturnedUndefined = 35,
    AssigmentExpressionLHSIsCallInSloppy = 36,
    AssigmentExpressionLHSIsCallInStrict = 37,
    PromiseConstructorReturnedUndefined = 38,
    OBSOLETE_ConstructorNonUndefinedPrimitiveReturn = 39,
    OBSOLETE_LabeledExpressionStatement = 40,
    OBSOLETE_LineOrParagraphSeparatorAsLineTerminator = 41,
    IndexAccessor = 42,
    ErrorCaptureStackTrace = 43,
    ErrorPrepareStackTrace = 44,
    ErrorStackTraceLimit = 45,
    WebAssemblyInstantiation = 46,
    DeoptimizerDisableSpeculation = 47,
    OBSOLETE_ArrayPrototypeSortJSArrayModifiedPrototype = 48,
    FunctionTokenOffsetTooLongForToString = 49,
    WasmSharedMemory = 50,
    WasmThreadOpcodes = 51,
    OBSOLETE_AtomicsNotify = 52,
    OBSOLETE_AtomicsWake = 53,
    Collator = 54,
    NumberFormat = 55,
    DateTimeFormat = 56,
    PluralRules = 57,
    RelativeTimeFormat = 58,
    Locale = 59,
    ListFormat = 60,
    Segmenter = 61,
    StringLocaleCompare = 62,
    OBSOLETE_StringToLocaleUpperCase = 63,
    StringToLocaleLowerCase = 64,
    NumberToLocaleString = 65,
    DateToLocaleString = 66,
    DateToLocaleDateString = 67,
    DateToLocaleTimeString = 68,
    AttemptOverrideReadOnlyOnPrototypeSloppy = 69,
    AttemptOverrideReadOnlyOnPrototypeStrict = 70,
    OBSOLETE_OptimizedFunctionWithOneShotBytecode = 71,
    RegExpMatchIsTrueishOnNonJSRegExp = 72,
    RegExpMatchIsFalseishOnJSRegExp = 73,
    OBSOLETE_DateGetTimezoneOffset = 74,
    StringNormalize = 75,
    CallSiteAPIGetFunctionSloppyCall = 76,
    CallSiteAPIGetThisSloppyCall = 77,
    OBSOLETE_RegExpMatchAllWithNonGlobalRegExp = 78,
    RegExpExecCalledOnSlowRegExp = 79,
    RegExpReplaceCalledOnSlowRegExp = 80,
    DisplayNames = 81,
    SharedArrayBufferConstructed = 82,
    ArrayPrototypeHasElements = 83,
    ObjectPrototypeHasElements = 84,
    NumberFormatStyleUnit = 85,
    DateTimeFormatRange = 86,
    DateTimeFormatDateTimeStyle = 87,
    BreakIteratorTypeWord = 88,
    BreakIteratorTypeLine = 89,
    InvalidatedArrayBufferDetachingProtector = 90,
    InvalidatedArrayConstructorProtector = 91,
    InvalidatedArrayIteratorLookupChainProtector = 92,
    InvalidatedArraySpeciesLookupChainProtector = 93,
    InvalidatedIsConcatSpreadableLookupChainProtector = 94,
    InvalidatedMapIteratorLookupChainProtector = 95,
    InvalidatedNoElementsProtector = 96,
    InvalidatedPromiseHookProtector = 97,
    InvalidatedPromiseResolveLookupChainProtector = 98,
    InvalidatedPromiseSpeciesLookupChainProtector = 99,
    InvalidatedPromiseThenLookupChainProtector = 100,
    InvalidatedRegExpSpeciesLookupChainProtector = 101,
    InvalidatedSetIteratorLookupChainProtector = 102,
    InvalidatedStringIteratorLookupChainProtector = 103,
    InvalidatedStringLengthOverflowLookupChainProtector = 104,
    InvalidatedTypedArraySpeciesLookupChainProtector = 105,
    WasmSimdOpcodes = 106,
    VarRedeclaredCatchBinding = 107,
    WasmRefTypes = 108,
    WasmBulkMemory = 109,
    WasmMultiValue = 110,
    WasmExceptionHandling = 111,
    InvalidatedMegaDOMProtector = 112,
    FunctionPrototypeArguments = 113,
    FunctionPrototypeCaller = 114,
    TurboFanOsrCompileStarted = 115,
    AsyncStackTaggingCreateTaskCall = 116,
    DurationFormat = 117,
    InvalidatedNumberStringNotRegexpLikeProtector = 118,
    OBSOLETE_RegExpUnicodeSetIncompatibilitiesWithUnicodeMode = 119,
    OBSOLETE_ImportAssertionDeprecatedSyntax = 120,
    LocaleInfoObsoletedGetters = 121,
    LocaleInfoFunctions = 122,
    CompileHintsMagicAll = 123,
    InvalidatedNoProfilingProtector = 124,
    WasmMemory64 = 125,
    WasmMultiMemory = 126,
    WasmGC = 127,
    WasmImportedStrings = 128,
    SourceMappingUrlMagicCommentAtSign = 129,
    TemporalObject = 130,
    WasmModuleCompilation = 131,
    InvalidatedNoUndetectableObjectsProtector = 132,
    WasmJavaScriptPromiseIntegration = 133,
    WasmReturnCall = 134,
    WasmExtendedConst = 135,
    WasmRelaxedSimd = 136,
    WasmTypeReflection = 137,
    WasmExnRef = 138,
    WasmTypedFuncRef = 139,
    InvalidatedStringWrapperToPrimitiveProtector = 140,
    DocumentAllLegacyCall = 141,
    DocumentAllLegacyConstruct = 142,
    ConsoleContext = 143,
    WasmImportedStringsUtf8 = 144,
    ResizableArrayBuffer = 145,
    GrowableSharedArrayBuffer = 146,
    ArrayByCopy = 147,
    ArrayFromAsync = 148,
    IteratorMethods = 149,
    PromiseAny = 150,
    SetMethods = 151,
    ArrayFindLast = 152,
    ArrayGroup = 153,
    ArrayBufferTransfer = 154,
    PromiseWithResolvers = 155,
    AtomicsWaitAsync = 156,
    ExtendingNonExtensibleWithPrivate = 157,
    PromiseTry = 158,
    StringReplaceAll = 159,
    StringWellFormed = 160,
    WeakReferences = 161,
    ErrorIsError = 162,
    InvalidatedTypedArrayLengthLookupChainProtector = 163,
    RegExpEscape = 164,
    Float16Array = 165,
    ExplicitResourceManagement = 166,
    WasmBranchHinting = 167,
    WasmMutableGlobals = 168,
    Uint8ArrayToFromBase64AndHex = 169,
    AtomicsPause = 170,
    TopLevelAwait = 171,
    LogicalAssignment = 172,
    NullishCoalescing = 173,
    InvalidatedNoDateTimeConfigurationChangeProtector = 174,
    WasmNonTrappingFloatToInt = 175,
    WasmSignExtensionOps = 176,
    RegExpCompile = 177,
    RegExpStaticProperties = 178,
    RegExpStaticPropertiesWithLastMatch = 179,
    WithStatement = 180,
    HtmlWrapperMethods = 181,
    WasmCustomDescriptors = 182,
    OBSOLETE_WasmResizableBuffers = 183,
    InvalidatedArrayBufferMutableProtector = 184,
    HoleyArrayReadthrough = 185,
    WasmGCAllocation = 186,
    ModuleNamespaceMissingDefaultWithStarExport = 187,
    RegExpMatcherFlagsMismatch = 188,
    RegExpCustomSpecies = 189,
    WasmWideArithmetic = 190,
    BigInt = 191,
    ExtendingNonExtensibleWithPrivateProxyTrap = 192,
    /// If you add new values here, you'll also need to update Chromium's:
    /// web_feature.mojom, use_counter_callback.cc, and enums.xml. V8 changes to
    /// this list need to be landed first, then changes on the Chromium side.
    /// This enum value must be last.
    UseCounterFeatureCount,
}

pub type MessageErrorLevel = u32;
impl Isolate {
    pub const MESSAGE_LOG: MessageErrorLevel = 1 << 0;
    pub const MESSAGE_DEBUG: MessageErrorLevel = 1 << 1;
    pub const MESSAGE_INFO: MessageErrorLevel = 1 << 2;
    pub const MESSAGE_ERROR: MessageErrorLevel = 1 << 3;
    pub const MESSAGE_WARNING: MessageErrorLevel = 1 << 4;
    pub const MESSAGE_ALL: MessageErrorLevel =
        Self::MESSAGE_LOG | Self::MESSAGE_DEBUG | Self::MESSAGE_INFO | Self::MESSAGE_ERROR | Self::MESSAGE_WARNING;
}

/// The different priorities that an isolate can have.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsolatePriority {
    /// The isolate does not relate to content that is currently important
    /// to the user. Lowest priority.
    BestEffort,
    /// The isolate contributes to content that is visible to the user, like a
    /// visible iframe that's not interacted directly with. High priority.
    UserVisible,
    /// The isolate contributes to content that is of the utmost importance to
    /// the user, like visible content in the focused window. Highest priority.
    UserBlocking,
}

/// Time zone redetection indicator for
/// date_time_configuration_change_notification.
///
/// Skip indicates V8 that the notification should not trigger redetecting
/// host time zone. Redetect indicates V8 that host time zone should be
/// redetected, and used to set the default time zone.
///
/// The host time zone detection may require file system access or similar
/// operations unlikely to be available inside a sandbox. If v8 is run inside a
/// sandbox, the host time zone has to be detected outside the sandbox before
/// calling date_time_configuration_change_notification function.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsolateTimeZoneDetection {
    Skip,
    Redetect,
}

impl UseCounterFeature {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::UseCounterFeatureCount as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Isolate {
    /// Schedules a v8::Exception::Error with the given message.
    /// See throw_exception for more details. Templatized to provide compile-time
    /// errors in case of too long strings (see v8::String::new_from_utf8_literal).
    #[inline]
    pub unsafe fn throw_error<const N: usize, const N_2: i32>(
        this: *mut Self,
        message: *const [i8; N],
    ) -> Local<Value> {
        Self::throw_error_string(
            this,
            String::new_from_utf8_literal_with_type::<N, N_2>(this, message, NewStringType::Normal),
        )
    }

    /// Return data that was previously attached to the isolate snapshot via
    /// SnapshotCreator, and removes the reference to it.
    /// Repeated call with the same index returns an empty MaybeLocal.
    #[inline(always)]
    pub unsafe fn get_data_from_snapshot_once_as<T: Copy>(this: *mut Self, index: usize) -> MaybeLocal<T> {
        let repr = Self::get_data_from_snapshot_once(this, index);
        if repr != *VALUE_HELPER_EMPTY.p() {
            return MaybeLocal::from_local(Local::<T>::from_repr(repr));
        }
        MaybeLocal::new()
    }

    pub const MIN_CODE_PAGES_BUFFER_SIZE: usize = 32;

    /// Associate embedder-specific data with the isolate. |slot| has to be
    /// between 0 and get_number_of_data_slots() - 1.
    #[inline(always)]
    pub unsafe fn set_data(this: *mut Self, slot: u32, data: *mut rt::c_void) {
        Internals::set_embedder_data(this, slot, data);
    }

    /// Retrieve embedder-specific data from the isolate.
    /// Returns NULL if set_data has never been called for the given |slot|.
    #[inline(always)]
    pub unsafe fn get_data(this: *mut Self, slot: u32) -> *mut rt::c_void { Internals::get_embedder_data(this, slot) }

    /// Returns the maximum number of available embedder data slots. Valid slots
    /// are in the range of 0 - get_number_of_data_slots() - 1.
    #[inline(always)]
    pub unsafe fn get_number_of_data_slots() -> u32 { Internals::NUM_ISOLATE_DATA_SLOTS }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_isolate.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
