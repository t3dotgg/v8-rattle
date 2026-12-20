// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frames-inl.h, src/execution/frames.cc, src/execution/frames.h

use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_internal::{
    HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, Internals, NULL_ADDRESS, SMI_TAG, SMI_TAG_MASK, SMI_TAG_SIZE,
};
use crate::lib::algorithm::reverse;
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleI32, get_move_0_3, get_move_1_3, tuple_2};
use crate::lib::utility::{PairCodeTagged, PairGcSafeCode};
use crate::lib::vector::{
    VectorSharedFunctionInfoHandleAllocator, VectorSharedFunctionInfoTaggedAllocator, VectorWasmFunction,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::AllowAllocationTag;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::bounds::is_in_range_2;
use crate::src::base::flags::bitand_4;
use crate::src::base::hashing::hash32;
use crate::src::base::logging::{
    check, check_le_2, check_not_null, cmp_eq_impl_tagged, cmp_ne_impl_usize_i32, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::memory::memory;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, CallInterfaceDescriptorDataFlag};
use crate::src::codegen::machine_type::{MachineRepresentation, is_any_tagged};
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointEntry, MaglevSafepointTable};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::safepoint_table::{SafepointEntry, SafepointTable};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{Register, argument_padding_slots};
use crate::src::common::assert_scope::{AllowSideEffectsInInterruptHandler, PerThreadAssertScopeEmpty};
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationSpace, AllocationType, BITS_PER_BYTE, DOUBLE_SIZE, DeoptimizeKind,
    FUNCTION_ENTRY_BYTECODE_OFFSET, HeapObjectReferenceType, NO_SOURCE_POSITION, PC_ON_STACK_SIZE, RELAXED_LOAD,
    SYSTEM_POINTER_SIZE, StackFrameId, has_smi_tag, kDontAdaptArgumentsSentinel, kJSArgcReceiverSlots,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::bits::{count_trailing_zeros_u32, count_trailing_zeros_u8};
use crate::src::copies::base::logging::{
    cmp_eq_impl_object, cmp_eq_impl_stack_state, cmp_eq_impl_the_hole, cmp_ne_impl_u16,
};
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::copies::base::small_vector::INLINE_SIZE_3;
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrameIterator, TranslatedFrameKind, TranslatedState, TranslatedValue,
};
use crate::src::deoptimizer::translation_opcode::{
    TranslationOpcode, is_translation_interpreter_frame_opcode, is_translation_js_frame_opcode,
    translation_opcode_operand_count,
};
use crate::src::execution::frame_constants::{
    ApiAccessorExitFrameConstants, ApiCallbackExitFrameConstants, ApiConstructExitFrameConstants,
    BuiltinContinuationFrameConstants, BuiltinExitFrameConstants, BuiltinFrameConstants, CWasmEntryFrameConstants,
    CommonFrameConstants, ConstructFrameConstants, ExitFrameConstants, FastConstructFrameConstants,
    InterpreterFrameConstants, StandardFrameConstants, TypedFrameConstants, UnoptimizedFrameConstants,
    WasmFrameConstants, WasmJspiFrameConstants, WasmToJSWrapperConstants,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::execution::x64::frame_constants_x64::{
    EntryFrameConstants, PARAMETER_SPILLS_OFFSET, WasmDebugBreakFrameConstants, WasmLiftoffSetupFrameConstants,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleScript, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::ic::ic_stats::ICStats;
use crate::src::interpreter::bytecode_register;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, code_kind_can_deoptimize, code_kind_to_marker};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::debug_objects::StackFrameInfo;
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationData, DeoptimizationFrameTranslationIterator, DeoptimizationLiteralArray,
};
use crate::src::objects::heap_object::{
    HeapObject, is_context, is_js_function, is_js_function_heap_object, is_script, is_string,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, object_address_for_hashing, short_print};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::scope_info::{LocalNamesRange, LocalNamesRangeIterator, ScopeInfo, ne};
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SourceCodeOf, print_source_code_of};
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE, SlotBaseFullObjectSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::utils::{BytecodeOffset, print_f_io_file};
use crate::src::wasm::stacks::{JumpBuffer, StackMemory, StackState, StackSwitchInfo};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueType, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_engine::{get_wasm_code_manager, get_wasm_stack_entry_wrapper_cache};
use crate::src::wasm::wasm_linkage::{
    FP_PARAM_REGISTERS, GP_PARAM_REGISTERS, LinkageLocationAllocator, SIMD128_PARAM_REGISTERS,
};
use crate::src::wasm::wasm_module::get_source_position;
use crate::src::wasm::wasm_objects::{
    WasmExportedFunctionData, WasmImportData, WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandlerConstants {
    pub _empty: u8,
}

impl StackHandlerConstants {
    pub const NEXT_OFFSET: i32 = 0 * SYSTEM_POINTER_SIZE;

    pub const PADDING_OFFSET: i32 = 1 * SYSTEM_POINTER_SIZE;

    pub const SIZE: i32 = Self::PADDING_OFFSET + SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandler {
    pub _empty: u8,
}

/// Abstract base class for all stack frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrame {
    pub vptr: *const rt::Table,
    pub iterator: *const StackFrameIteratorBase,
    pub isolate: *mut Isolate,
    pub state: StackFrameState,
}
const _: () = assert!((JsFrameMarker::INNER_JSENTRY_FRAME as isize & HEAP_OBJECT_TAG_MASK) != HEAP_OBJECT_TAG as isize);
const _: () =
    assert!((JsFrameMarker::OUTERMOST_JSENTRY_FRAME as isize & HEAP_OBJECT_TAG_MASK) != HEAP_OBJECT_TAG as isize);

pub type StackFrameType = u32;
impl StackFrame {
    pub const NO_FRAME_TYPE: StackFrameType = 0;
    pub const ENTRY: StackFrameType = 1;
    pub const CONSTRUCT_ENTRY: StackFrameType = 2;
    pub const EXIT: StackFrameType = 3;
    pub const INTERPRETED: StackFrameType = 4;
    pub const BASELINE: StackFrameType = 5;
    pub const MAGLEV: StackFrameType = 6;
    pub const TURBOFAN_JS: StackFrameType = 7;
    pub const STUB: StackFrameType = 8;
    pub const TURBOFAN_STUB_WITH_CONTEXT: StackFrameType = 9;
    pub const BUILTIN_CONTINUATION: StackFrameType = 10;
    pub const JAVASCRIPT_BUILTIN_CONTINUATION: StackFrameType = 11;
    pub const JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH: StackFrameType = 12;
    pub const INTERNAL: StackFrameType = 13;
    pub const CONSTRUCT: StackFrameType = 14;
    pub const FAST_CONSTRUCT: StackFrameType = 15;
    pub const BUILTIN: StackFrameType = 16;
    pub const BUILTIN_EXIT: StackFrameType = 17;
    pub const API_CALLBACK_EXIT: StackFrameType = 18;
    pub const API_CONSTRUCT_EXIT: StackFrameType = 19;
    pub const API_NAMED_ACCESSOR_EXIT: StackFrameType = 20;
    pub const API_INDEXED_ACCESSOR_EXIT: StackFrameType = 21;
    pub const NATIVE: StackFrameType = 22;
    pub const IRREGEXP: StackFrameType = 23;
    pub const WASM: StackFrameType = 24;
    pub const WASM_TO_JS: StackFrameType = 25;
    pub const JS_TO_WASM: StackFrameType = 26;
    pub const WASM_JSPI: StackFrameType = 27;
    pub const WASM_DEBUG_BREAK: StackFrameType = 28;
    pub const C_WASM_ENTRY: StackFrameType = 29;
    pub const WASM_STACK_ENTRY: StackFrameType = 30;
    pub const WASM_STACK_EXIT: StackFrameType = 31;
    pub const WASM_EXIT: StackFrameType = 32;
    pub const WASM_LIFTOFF_SETUP: StackFrameType = 33;
    pub const NUMBER_OF_TYPES: StackFrameType = 34;
    /// Used by FrameScope to indicate that the stack frame is constructed
    /// manually and the FrameScope does not need to emit code.
    pub const MANUAL: StackFrameType = 35;
}

/// Used to mark the outermost JS entry frame.
///
/// The mark is an opaque value that should be pushed onto the stack directly,
/// carefully crafted to not be interpreted as a tagged pointer.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JsFrameMarker {
    INNER_JSENTRY_FRAME,
    OUTERMOST_JSENTRY_FRAME = 2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameState {
    pub sp: usize,
    pub fp: usize,
    pub pc_address: *mut usize,
    pub callee_fp: usize,
    pub callee_pc: usize,
    pub constant_pool_address: *mut usize,
    pub is_profiler_entry_frame: bool,
    pub is_stack_exit_frame: bool,
    /// The iteration depth of StackFrameIterator,
    /// see StackFrameIterator::Advance.
    pub iteration_depth: u32,
}

/// Printing support.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackFramePrintMode {
    OVERVIEW,
    DETAILS,
}

impl StackFrameState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sp: NULL_ADDRESS,
            fp: NULL_ADDRESS,
            pc_address: std::ptr::null_mut::<usize>(),
            callee_fp: NULL_ADDRESS,
            callee_pc: NULL_ADDRESS,
            constant_pool_address: std::ptr::null_mut::<usize>(),
            is_profiler_entry_frame: false,
            is_stack_exit_frame: false,
            iteration_depth: 0,
        }
    }
}

impl StackFrame {
    /// Convert a stack frame type to a marker that can be stored on the stack.
    ///
    /// The marker is an opaque value, not intended to be interpreted in any way
    /// except being checked by is_type_marker or converted by marker_to_type.
    /// It has the same tagging as Smis, so any marker value that does not pass
    /// is_type_marker can instead be interpreted as a tagged pointer.
    ///
    /// Note that the marker is not a Smi: Smis on 64-bit architectures are stored
    /// in the top 32 bits of a 64-bit value, which in turn makes them expensive
    /// (in terms of code/instruction size) to push as immediates onto the stack.
    #[inline]
    pub unsafe fn type_to_marker(type_: StackFrameType) -> i32 { ((type_ as i32) << SMI_TAG_SIZE) | SMI_TAG }

    /// Convert a marker back to a stack frame type.
    ///
    /// Unlike the return value of type_to_marker, this takes an intptr_t, as that is
    /// the type of the value on the stack.
    #[inline]
    pub unsafe fn marker_to_type(marker: isize) -> StackFrameType { (marker >> SMI_TAG_SIZE) as StackFrameType }

    /// Check if a marker is a stack frame type marker.
    ///
    /// Returns true if the given marker is tagged as a stack frame type marker,
    /// and should be converted back to a stack frame type using marker_to_type.
    #[inline]
    pub unsafe fn is_type_marker(function_or_marker: usize) -> bool {
        const { assert!(SMI_TAG == 0) };
        const { assert!(usize::MAX >> SMI_TAG_SIZE > Self::NUMBER_OF_TYPES as usize) };
        (function_or_marker & SMI_TAG_MASK as usize) == SMI_TAG as usize
            && function_or_marker < ((Self::NUMBER_OF_TYPES as i32) << SMI_TAG_SIZE) as usize
    }

    /// Type testers.
    #[inline]
    pub unsafe fn is_entry(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::ENTRY
    }

    #[inline]
    pub unsafe fn is_construct_entry(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::CONSTRUCT_ENTRY
    }

    #[inline]
    pub unsafe fn is_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::EXIT
    }

    #[inline]
    pub unsafe fn is_optimized_js(this: *const Self) -> bool {
        const { assert!(Self::TURBOFAN_JS as i32 == Self::MAGLEV as i32 + 1) };
        is_in_range_2(((**(this as *const *const StackFrameVtable)).type_)(this), Self::MAGLEV, Self::TURBOFAN_JS)
    }

    #[inline]
    pub unsafe fn is_unoptimized_js(this: *const Self) -> bool {
        const { assert!(Self::BASELINE as i32 == Self::INTERPRETED as i32 + 1) };
        is_in_range_2(((**(this as *const *const StackFrameVtable)).type_)(this), Self::INTERPRETED, Self::BASELINE)
    }

    #[inline]
    pub unsafe fn is_interpreted(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::INTERPRETED
    }

    #[inline]
    pub unsafe fn is_baseline(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::BASELINE
    }

    #[inline]
    pub unsafe fn is_maglev(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::MAGLEV
    }

    #[inline]
    pub unsafe fn is_turbofan_js(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::TURBOFAN_JS
    }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::WASM
    }

    #[inline]
    pub unsafe fn is_c_wasm_entry(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::C_WASM_ENTRY
    }

    #[inline]
    pub unsafe fn is_wasm_debug_break(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::WASM_DEBUG_BREAK
    }

    #[inline]
    pub unsafe fn is_wasm_to_js(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::WASM_TO_JS
    }

    #[inline]
    pub unsafe fn is_js_to_wasm(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::JS_TO_WASM
    }

    #[inline]
    pub unsafe fn is_construct(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::CONSTRUCT
    }

    #[inline]
    pub unsafe fn is_fast_construct(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::FAST_CONSTRUCT
    }

    #[inline]
    pub unsafe fn is_builtin_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::BUILTIN_EXIT
    }

    #[inline]
    pub unsafe fn is_api_named_accessor_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::API_NAMED_ACCESSOR_EXIT
    }

    #[inline]
    pub unsafe fn is_api_indexed_accessor_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::API_INDEXED_ACCESSOR_EXIT
    }

    #[inline]
    pub unsafe fn is_api_callback_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrameVtable)).type_)(this) == Self::API_CALLBACK_EXIT
    }

    #[inline]
    pub unsafe fn is_java_script(t: StackFrameType) -> bool {
        const { assert!(Self::INTERPRETED as i32 + 1 == Self::BASELINE as i32) };
        const { assert!(Self::BASELINE as i32 + 1 == Self::MAGLEV as i32) };
        const { assert!(Self::MAGLEV as i32 + 1 == Self::TURBOFAN_JS as i32) };
        t as i32 >= Self::INTERPRETED as i32 && t as i32 <= Self::TURBOFAN_JS as i32
    }

    #[inline]
    pub unsafe fn is_javascript(this: *const Self) -> bool {
        Self::is_java_script(((**(this as *const *const StackFrameVtable)).type_)(this))
    }

    /// Accessors.
    #[inline]
    pub unsafe fn sp(this: *const Self) -> usize { (*this).state.sp }

    #[inline]
    pub unsafe fn fp(this: *const Self) -> usize { (*this).state.fp }

    #[inline]
    pub unsafe fn callee_fp(this: *const Self) -> usize { (*this).state.callee_fp }

    #[inline]
    pub unsafe fn callee_pc(this: *const Self) -> usize { (*this).state.callee_pc }

    #[inline]
    pub unsafe fn caller_sp(this: *const Self) -> usize {
        ((**(this as *const *const StackFrameVtable)).get_caller_stack_pointer)(this)
    }

    #[inline]
    pub unsafe fn iteration_depth(this: *const Self) -> u32 { (*this).state.iteration_depth }

    #[inline]
    pub unsafe fn is_profiler_entry_frame(this: *const Self) -> bool { (*this).state.is_profiler_entry_frame }

    #[inline]
    pub unsafe fn is_stack_exit_frame(this: *const Self) -> bool { (*this).state.is_stack_exit_frame }

    /// If the stack pointer is missing, this is a fast C call frame. For such
    /// frames we cannot compute a stack pointer because of the missing ExitFrame.
    #[inline]
    pub unsafe fn in_fast_c_call(this: *const Self) -> bool { (*this).state.sp == NULL_ADDRESS }

    #[inline]
    pub unsafe fn pc_address(this: *const Self) -> *mut usize { (*this).state.pc_address }

    #[inline]
    pub unsafe fn constant_pool_address(this: *const Self) -> *mut usize { (*this).state.constant_pool_address }

    /// Get the id of this stack frame.
    #[inline]
    pub unsafe fn id(this: *const Self) -> StackFrameId { Self::caller_sp(this) as StackFrameId }
}

impl StackFramePrintMode {
    #[inline(always)]
    pub const fn print_mode(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl StackFrame {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameVtable {
    pub type_: unsafe fn(*const StackFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const StackFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const StackFrame, *mut RootVisitor),
    pub print: unsafe fn(*const StackFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const StackFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const StackFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const StackFrame, *mut StackFrameState) -> StackFrameType,
}

pub static STACK_FRAME_VTABLE: rt::Const<(rt::VTable<StackFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| rt::pure_virtual(),
        iterate: |p0, p1| rt::pure_virtual(),
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| rt::pure_virtual(),
        compute_caller_state: |p0, p1| rt::pure_virtual(),
        get_caller_state: StackFrame::get_caller_state,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary {
    pub bytes: [u64; 6],
}

impl FrameSummary {
    #[inline(always)]
    pub unsafe fn base(&self) -> *mut FrameSummaryBase { &raw const self.bytes as *mut FrameSummaryBase }

    #[inline(always)]
    pub unsafe fn javascript_summary(&self) -> *mut JavaScriptFrameSummary {
        &raw const self.bytes as *mut JavaScriptFrameSummary
    }

    #[inline(always)]
    pub unsafe fn builtin_summary(&self) -> *mut BuiltinFrameSummary {
        &raw const self.bytes as *mut BuiltinFrameSummary
    }

    #[inline(always)]
    pub unsafe fn wasm_summary(&self) -> *mut WasmFrameSummary { &raw const self.bytes as *mut WasmFrameSummary }

    #[inline(always)]
    pub unsafe fn wasm_inlined_summary(&self) -> *mut WasmInlinedFrameSummary {
        &raw const self.bytes as *mut WasmInlinedFrameSummary
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameSummaryKind {
    JAVASCRIPT,
    BUILTIN,
    WASM,
    WASM_INLINED,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummaryBase {
    pub isolate: *mut Isolate,
    pub kind: FrameSummaryKind,
}

impl FrameSummaryBase {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, kind: FrameSummaryKind) -> Self { Self { isolate, kind } }

    #[inline]
    pub unsafe fn isolate(self) -> *mut Isolate { self.isolate }

    #[inline]
    pub unsafe fn kind(self) -> FrameSummaryKind { self.kind }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptFrameSummary {
    pub base: FrameSummaryBase,
    pub receiver: Handle<Object>,
    pub function: Handle<JSFunction>,
    pub abstract_code: Handle<AbstractCode>,
    pub code_offset: i32,
    pub is_constructor: bool,
}

impl JavaScriptFrameSummary {
    #[inline]
    pub unsafe fn receiver(this: *const Self) -> Handle<Object> { (*this).receiver }

    #[inline]
    pub unsafe fn function(this: *const Self) -> Handle<JSFunction> { (*this).function }

    #[inline]
    pub unsafe fn abstract_code(this: *const Self) -> Handle<AbstractCode> { (*this).abstract_code }

    #[inline]
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).code_offset }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { (*this).is_constructor }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrameSummary {
    pub base: FrameSummaryBase,
    pub instance_data: Handle<WasmTrustedInstanceData>,
    pub code: *mut WasmCode,
    pub byte_offset: i32,
    pub function_index: i32,
}

impl WasmFrameSummary {
    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut WasmCode { (*this).code }

    /// Returns the wire bytes offset relative to the function entry.
    #[inline]
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).byte_offset }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn source_statement_position(this: *const Self) -> i32 { Self::source_position(this) }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data(this: *const Self) -> DirectHandle<WasmTrustedInstanceData> {
        DirectHandle::<WasmTrustedInstanceData>::from_handle((*this).instance_data)
    }
}

/// Summary of a wasm frame inlined into JavaScript. (Wasm frames inlined into
/// wasm are expressed by a WasmFrameSummary.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlinedFrameSummary {
    pub base: FrameSummaryBase,
    pub instance_data: Handle<WasmTrustedInstanceData>,
    pub function_index: i32,
    /// relative to function offset.
    pub op_wire_bytes_offset: i32,
}

impl WasmInlinedFrameSummary {
    #[inline]
    pub unsafe fn wasm_trusted_instance_data(this: *const Self) -> DirectHandle<WasmTrustedInstanceData> {
        DirectHandle::<WasmTrustedInstanceData>::from_handle((*this).instance_data)
    }

    #[inline]
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).op_wire_bytes_offset }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn source_statement_position(this: *const Self) -> i32 { Self::source_position(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrameSummary {
    pub isolate: *mut Isolate,
    pub kind: FrameSummaryKind,
    pub builtin: Builtin,
}

impl BuiltinFrameSummary {
    #[inline]
    pub unsafe fn builtin(self) -> Builtin { self.builtin }

    #[inline]
    pub unsafe fn code_offset(self) -> i32 { 0 }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(self) -> bool { false }

    #[inline]
    pub unsafe fn source_position(self) -> i32 { NO_SOURCE_POSITION }

    #[inline]
    pub unsafe fn source_statement_position(self) -> i32 { 0 }
}

impl FrameSummary {
    #[inline]
    pub unsafe fn from_java_script_frame_summary(summ: JavaScriptFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.javascript_summary() = summ;
        this
    }

    #[inline]
    pub unsafe fn from_wasm_inlined_frame_summary(summ: WasmInlinedFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.wasm_inlined_summary() = summ;
        this
    }

    #[inline]
    pub unsafe fn new(summ: WasmFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.wasm_summary() = summ;
        this
    }

    #[inline]
    pub unsafe fn from_builtin_frame_summary(summ: BuiltinFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.builtin_summary() = summ;
        this
    }

    #[inline]
    pub unsafe fn as_builtin(this: *const Self) -> *const BuiltinFrameSummary { (*this).builtin_summary() }

    #[inline]
    pub unsafe fn as_java_script(this: *const Self) -> *const JavaScriptFrameSummary { (*this).javascript_summary() }

    #[inline]
    pub unsafe fn as_wasm(this: *const Self) -> *const WasmFrameSummary { (*this).wasm_summary() }

    #[inline]
    pub unsafe fn as_wasm_inlined(this: *const Self) -> *const WasmInlinedFrameSummary {
        (*this).wasm_inlined_summary()
    }

    #[inline]
    pub unsafe fn is_builtin(this: *const Self) -> bool {
        matches!((*(*this).base()).kind(), FrameSummaryKind::BUILTIN)
    }

    #[inline]
    pub unsafe fn is_java_script(this: *const Self) -> bool {
        matches!((*(*this).base()).kind(), FrameSummaryKind::JAVASCRIPT)
    }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool { matches!((*(*this).base()).kind(), FrameSummaryKind::WASM) }

    #[inline]
    pub unsafe fn is_wasm_inlined(this: *const Self) -> bool {
        matches!((*(*this).base()).kind(), FrameSummaryKind::WASM_INLINED)
    }
}

impl rt::Destroy for FrameSummary {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameSummary) { FrameSummary::destroy(this) }
}

/// FrameSummaries represents a collection of summarized frames
/// within a standard frame. In unoptimized code, there is only one frame,
/// while in optimized code, multiple frames may exist due to inlining.
/// The functions are ordered bottom-to-top (i.e. summaries.last() is the
/// top-most activation; caller comes before callee).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummaries {
    pub frames: SmallVector<FrameSummary, 3>,
    pub top_frame_is_construct_call: bool,
}

impl FrameSummaries {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <SmallVector<FrameSummary, 3>>::construct_move::<{ INLINE_SIZE_3 }, 0>(
            &raw mut (*this).frames,
            &raw mut (*p1).frames,
        );
        (*this).top_frame_is_construct_call = (*p1).top_frame_is_construct_call;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <SmallVector<FrameSummary, 3>>::assign_move_frame_summary(&raw mut (*this).frames, &raw mut (*p1).frames);
        (*this).top_frame_is_construct_call = (*p1).top_frame_is_construct_call;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<FrameSummary, 3>>::destroy_2(&raw mut (*this).frames); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <SmallVector<FrameSummary, 3>>::construct_11(&raw mut (*this).frames);
        (*this).top_frame_is_construct_call = false;
    }

    #[inline]
    pub unsafe fn construct_with_summary(this: *mut Self, summary: *mut FrameSummary) {
        (*this).frames = rt::zeroed!(SmallVector<FrameSummary, 3>);
        <SmallVector<FrameSummary, 3>>::construct_11(&raw mut (*this).frames);
        (*this).top_frame_is_construct_call = false;
        <SmallVector<FrameSummary, 3>>::push_back_frame_summary(&raw mut (*this).frames, &mut rt::scoped(*summary).0);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        <SmallVector<FrameSummary, 3>>::size(&raw const (*this).frames) as i32
    }
}

impl rt::Destroy for FrameSummaries {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameSummaries) { FrameSummaries::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrame {
    pub base: StackFrame,
}

impl CommonFrame {
    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self {
        // It is always safe to cast to common.
        frame as *mut Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameVtable {
    pub type_: unsafe fn(*const CommonFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const CommonFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const CommonFrame, *mut RootVisitor),
    pub print: unsafe fn(*const CommonFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const CommonFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const CommonFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const CommonFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const CommonFrame) -> TaggedObject,
    pub position: unsafe fn(*const CommonFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const CommonFrame, u8),
    pub get_expression_address: unsafe fn(*const CommonFrame, i32) -> usize,
}

pub static COMMON_FRAME_VTABLE: rt::Const<(rt::VTable<CommonFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| rt::pure_virtual(),
        iterate: |p0, p1| rt::pure_virtual(),
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: CommonFrame::get_caller_stack_pointer,
        compute_caller_state: CommonFrame::compute_caller_state,
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: CommonFrame::context,
        position: CommonFrame::position,
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1, rt::same_bytes(p2)) },
        get_expression_address: CommonFrame::get_expression_address,
    },
},));

/// This frame is used for TF-optimized code without JS linkage, but
/// contains the context instead of a type marker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanStubWithContextFrame {
    pub base: CommonFrame,
}

impl TurbofanStubWithContextFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::TURBOFAN_STUB_WITH_CONTEXT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanStubWithContextFrameVtable {
    pub type_: unsafe fn(*const TurbofanStubWithContextFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const TurbofanStubWithContextFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const TurbofanStubWithContextFrame, *mut RootVisitor),
    pub print: unsafe fn(*const TurbofanStubWithContextFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const TurbofanStubWithContextFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const TurbofanStubWithContextFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const TurbofanStubWithContextFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const TurbofanStubWithContextFrame) -> TaggedObject,
    pub position: unsafe fn(*const TurbofanStubWithContextFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const TurbofanStubWithContextFrame, u8),
    pub get_expression_address: unsafe fn(*const TurbofanStubWithContextFrame, i32) -> usize,
}

pub static TURBOFAN_STUB_WITH_CONTEXT_FRAME_VTABLE: rt::Const<(rt::VTable<TurbofanStubWithContextFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurbofanStubWithContextFrameVtable {
            type_: TurbofanStubWithContextFrame::type_,
            unchecked_code: TurbofanStubWithContextFrame::unchecked_code,
            iterate: TurbofanStubWithContextFrame::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrame {
    pub base: CommonFrame,
}

impl TypedFrame {
    #[inline]
    pub unsafe fn unchecked_code(this: *const Self) -> TaggedHeapObject { TaggedHeapObject::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameVtable {
    pub type_: unsafe fn(*const TypedFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const TypedFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const TypedFrame, *mut RootVisitor),
    pub print: unsafe fn(*const TypedFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const TypedFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const TypedFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const TypedFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const TypedFrame) -> TaggedObject,
    pub position: unsafe fn(*const TypedFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const TypedFrame, u8),
    pub get_expression_address: unsafe fn(*const TypedFrame, i32) -> usize,
}

pub static TYPED_FRAME_VTABLE: rt::Const<(rt::VTable<TypedFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: TypedFrame::unchecked_code,
        iterate: TypedFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: TypedFrame::compute_caller_state,
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameWithJSLinkage {
    pub base: CommonFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameWithJSLinkageVtable {
    pub type_: unsafe fn(*const CommonFrameWithJSLinkage) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const CommonFrameWithJSLinkage) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const CommonFrameWithJSLinkage, *mut RootVisitor),
    pub print: unsafe fn(*const CommonFrameWithJSLinkage, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const CommonFrameWithJSLinkage) -> usize,
    pub compute_caller_state: unsafe fn(*const CommonFrameWithJSLinkage, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const CommonFrameWithJSLinkage, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const CommonFrameWithJSLinkage) -> TaggedObject,
    pub position: unsafe fn(*const CommonFrameWithJSLinkage) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const CommonFrameWithJSLinkage, u8),
    pub get_expression_address: unsafe fn(*const CommonFrameWithJSLinkage, i32) -> usize,
    pub function: unsafe fn(*const CommonFrameWithJSLinkage) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const CommonFrameWithJSLinkage) -> TaggedObject,
    pub get_parameter: unsafe fn(*const CommonFrameWithJSLinkage, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const CommonFrameWithJSLinkage) -> u32,
    pub get_actual_argument_count: unsafe fn(*const CommonFrameWithJSLinkage) -> u32,
    pub lookup_exception_handler_in_table:
        unsafe fn(*mut CommonFrameWithJSLinkage, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const CommonFrameWithJSLinkage) -> bool,
}

pub static COMMON_FRAME_WITH_JS_LINKAGE_VTABLE: rt::Const<(rt::VTable<CommonFrameWithJSLinkageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonFrameWithJSLinkageVtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: CommonFrameWithJSLinkage::unchecked_code,
            iterate: |p0, p1| rt::pure_virtual(),
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrameWithJSLinkage::summarize(p0, p1, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
            function: |p0| rt::pure_virtual(),
            receiver: CommonFrameWithJSLinkage::receiver,
            get_parameter: CommonFrameWithJSLinkage::get_parameter,
            compute_parameters_count: CommonFrameWithJSLinkage::compute_parameters_count,
            get_actual_argument_count: CommonFrameWithJSLinkage::get_actual_argument_count,
            lookup_exception_handler_in_table: CommonFrameWithJSLinkage::lookup_exception_handler_in_table,
            is_constructor: CommonFrameWithJSLinkage::is_constructor,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameWithJSLinkage {
    pub base: CommonFrameWithJSLinkage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameWithJSLinkageVtable {
    pub type_: unsafe fn(*const TypedFrameWithJSLinkage) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const TypedFrameWithJSLinkage) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const TypedFrameWithJSLinkage, *mut RootVisitor),
    pub print: unsafe fn(*const TypedFrameWithJSLinkage, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const TypedFrameWithJSLinkage) -> usize,
    pub compute_caller_state: unsafe fn(*const TypedFrameWithJSLinkage, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const TypedFrameWithJSLinkage, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const TypedFrameWithJSLinkage) -> TaggedObject,
    pub position: unsafe fn(*const TypedFrameWithJSLinkage) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const TypedFrameWithJSLinkage, u8),
    pub get_expression_address: unsafe fn(*const TypedFrameWithJSLinkage, i32) -> usize,
    pub function: unsafe fn(*const TypedFrameWithJSLinkage) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const TypedFrameWithJSLinkage) -> TaggedObject,
    pub get_parameter: unsafe fn(*const TypedFrameWithJSLinkage, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const TypedFrameWithJSLinkage) -> u32,
    pub get_actual_argument_count: unsafe fn(*const TypedFrameWithJSLinkage) -> u32,
    pub lookup_exception_handler_in_table:
        unsafe fn(*mut TypedFrameWithJSLinkage, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const TypedFrameWithJSLinkage) -> bool,
}

pub static TYPED_FRAME_WITH_JS_LINKAGE_VTABLE: rt::Const<(rt::VTable<TypedFrameWithJSLinkageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFrameWithJSLinkageVtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: |p0| unsafe {
                CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage)
            },
            iterate: TypedFrameWithJSLinkage::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe {
                CommonFrameWithJSLinkage::summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
            function: |p0| rt::pure_virtual(),
            receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
            get_parameter: |p0, p1| unsafe {
                CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
            },
            compute_parameters_count: |p0| unsafe {
                CommonFrameWithJSLinkage::compute_parameters_count(p0 as *const CommonFrameWithJSLinkage)
            },
            get_actual_argument_count: |p0| unsafe {
                CommonFrameWithJSLinkage::get_actual_argument_count(p0 as *const CommonFrameWithJSLinkage)
            },
            lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
                CommonFrameWithJSLinkage::lookup_exception_handler_in_table(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
            },
            is_constructor: |p0| unsafe {
                CommonFrameWithJSLinkage::is_constructor(p0 as *const CommonFrameWithJSLinkage)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptFrame {
    pub base: CommonFrameWithJSLinkage,
}

impl JavaScriptFrame {
    #[inline]
    pub unsafe fn is_unoptimized(this: *const Self) -> bool { StackFrame::is_unoptimized_js(this as *const StackFrame) }

    #[inline]
    pub unsafe fn is_optimized(this: *const Self) -> bool { StackFrame::is_optimized_js(this as *const StackFrame) }

    #[inline]
    pub unsafe fn is_turbofan(this: *const Self) -> bool { StackFrame::is_turbofan_js(this as *const StackFrame) }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn print_frame_kind(this: *const Self, accumulator: *mut StringStream) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptFrameVtable {
    pub type_: unsafe fn(*const JavaScriptFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const JavaScriptFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const JavaScriptFrame, *mut RootVisitor),
    pub print: unsafe fn(*const JavaScriptFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const JavaScriptFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const JavaScriptFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const JavaScriptFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const JavaScriptFrame) -> TaggedObject,
    pub position: unsafe fn(*const JavaScriptFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const JavaScriptFrame, u8),
    pub get_expression_address: unsafe fn(*const JavaScriptFrame, i32) -> usize,
    pub function: unsafe fn(*const JavaScriptFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const JavaScriptFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const JavaScriptFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const JavaScriptFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const JavaScriptFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut JavaScriptFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const JavaScriptFrame) -> bool,
    pub get_functions: unsafe fn(*const JavaScriptFrame, *mut VectorSharedFunctionInfoTaggedAllocator),
    pub print_frame_kind: unsafe fn(*const JavaScriptFrame, *mut StringStream),
}

pub static JAVA_SCRIPT_FRAME_VTABLE: rt::Const<(rt::VTable<JavaScriptFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JavaScriptFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: JavaScriptFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: JavaScriptFrame::get_caller_stack_pointer,
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: JavaScriptFrame::context,
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        function: JavaScriptFrame::function,
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: |p0| unsafe {
            CommonFrameWithJSLinkage::compute_parameters_count(p0 as *const CommonFrameWithJSLinkage)
        },
        get_actual_argument_count: JavaScriptFrame::get_actual_argument_count,
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::lookup_exception_handler_in_table(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        is_constructor: JavaScriptFrame::is_constructor,
        get_functions: JavaScriptFrame::get_functions,
        print_frame_kind: JavaScriptFrame::print_frame_kind,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFrame {
    pub base: TypedFrame,
}

impl NativeFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::NATIVE }

    /// Garbage collection support.
    #[inline]
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFrameVtable {
    pub type_: unsafe fn(*const NativeFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const NativeFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const NativeFrame, *mut RootVisitor),
    pub print: unsafe fn(*const NativeFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const NativeFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const NativeFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const NativeFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const NativeFrame) -> TaggedObject,
    pub position: unsafe fn(*const NativeFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const NativeFrame, u8),
    pub get_expression_address: unsafe fn(*const NativeFrame, i32) -> usize,
}

pub static NATIVE_FRAME_VTABLE: rt::Const<(rt::VTable<NativeFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NativeFrameVtable {
        type_: NativeFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: NativeFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: NativeFrame::compute_caller_state,
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

/// Entry frames are used to enter JavaScript execution from C.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryFrame {
    pub base: TypedFrame,
}

impl EntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::ENTRY }

    /// The caller stack pointer for entry frames is always zero. The
    /// real information about the caller frame is available through the
    /// link to the top exit frame.
    #[inline]
    pub unsafe fn get_caller_stack_pointer(this: *const Self) -> usize { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryFrameVtable {
    pub type_: unsafe fn(*const EntryFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const EntryFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const EntryFrame, *mut RootVisitor),
    pub print: unsafe fn(*const EntryFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const EntryFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const EntryFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const EntryFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const EntryFrame) -> TaggedObject,
    pub position: unsafe fn(*const EntryFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const EntryFrame, u8),
    pub get_expression_address: unsafe fn(*const EntryFrame, i32) -> usize,
}

pub static ENTRY_FRAME_VTABLE: rt::Const<(rt::VTable<EntryFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EntryFrameVtable {
        type_: EntryFrame::type_,
        unchecked_code: EntryFrame::unchecked_code,
        iterate: EntryFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: EntryFrame::get_caller_stack_pointer,
        compute_caller_state: EntryFrame::compute_caller_state,
        get_caller_state: EntryFrame::get_caller_state,
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructEntryFrame {
    pub base: EntryFrame,
}

impl ConstructEntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::CONSTRUCT_ENTRY }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructEntryFrameVtable {
    pub type_: unsafe fn(*const ConstructEntryFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ConstructEntryFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ConstructEntryFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ConstructEntryFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ConstructEntryFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ConstructEntryFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ConstructEntryFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ConstructEntryFrame) -> TaggedObject,
    pub position: unsafe fn(*const ConstructEntryFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ConstructEntryFrame, u8),
    pub get_expression_address: unsafe fn(*const ConstructEntryFrame, i32) -> usize,
}

pub static CONSTRUCT_ENTRY_FRAME_VTABLE: rt::Const<(rt::VTable<ConstructEntryFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConstructEntryFrameVtable {
            type_: ConstructEntryFrame::type_,
            unchecked_code: ConstructEntryFrame::unchecked_code,
            iterate: |p0, p1| unsafe { EntryFrame::iterate(p0 as *const EntryFrame, p1) },
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { EntryFrame::get_caller_stack_pointer(p0 as *const EntryFrame) },
            compute_caller_state: |p0, p1| unsafe { EntryFrame::compute_caller_state(p0 as *const EntryFrame, p1) },
            get_caller_state: |p0, p1| unsafe { EntryFrame::get_caller_state(p0 as *const EntryFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

/// Exit frames are used to exit JavaScript execution and go to C, or to switch
/// out of the current stack for wasm stack-switching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitFrame {
    pub base: TypedFrame,
}

impl ExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::EXIT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitFrameVtable {
    pub type_: unsafe fn(*const ExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const ExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ExitFrame, u8),
    pub get_expression_address: unsafe fn(*const ExitFrame, i32) -> usize,
}

pub static EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<ExitFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExitFrameVtable {
        type_: ExitFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: ExitFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: ExitFrame::compute_caller_state,
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

/// Builtin exit frames are a special case of exit frames, which are used
/// whenever C++ builtins (e.g., Math.acos) are called. Their main purpose is
/// to allow such builtins to appear in stack traces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExitFrame {
    pub base: ExitFrame,
}

impl BuiltinExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::BUILTIN_EXIT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExitFrameVtable {
    pub type_: unsafe fn(*const BuiltinExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const BuiltinExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const BuiltinExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const BuiltinExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const BuiltinExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const BuiltinExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const BuiltinExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const BuiltinExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const BuiltinExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const BuiltinExitFrame, u8),
    pub get_expression_address: unsafe fn(*const BuiltinExitFrame, i32) -> usize,
}

pub static BUILTIN_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<BuiltinExitFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BuiltinExitFrameVtable {
        type_: BuiltinExitFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: |p0, p1| unsafe { ExitFrame::iterate(p0 as *const ExitFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            BuiltinExitFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { ExitFrame::compute_caller_state(p0 as *const ExitFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { BuiltinExitFrame::summarize(p0, p1, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

/// Api callback exit frames are a special case of exit frames, which are used
/// whenever an Api functions (such as v8::Function or v8::FunctionTemplate) are
/// called. Their main purpose is to support preprocessing of exceptions thrown
/// from Api functions and as a bonus it allows these functions to appear in
/// stack traces (see v8_flags.experimental_stack_trace_frames).
/// TODO(ishell, http://crbug.com/326505377): Rename the class and frame type
/// to ApiCallExitFrame and API_CALL_EXIT.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiCallbackExitFrame {
    pub base: ExitFrame,
}

impl ApiCallbackExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::API_CALLBACK_EXIT }

    /// Summarize Frame
    #[inline]
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        Self::summarize_api_frame(ret, this, false, allow_allocation);
    }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiCallbackExitFrameVtable {
    pub type_: unsafe fn(*const ApiCallbackExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ApiCallbackExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ApiCallbackExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ApiCallbackExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ApiCallbackExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ApiCallbackExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ApiCallbackExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ApiCallbackExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const ApiCallbackExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ApiCallbackExitFrame, u8),
    pub get_expression_address: unsafe fn(*const ApiCallbackExitFrame, i32) -> usize,
}

pub static API_CALLBACK_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<ApiCallbackExitFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiCallbackExitFrameVtable {
            type_: ApiCallbackExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: |p0, p1| unsafe { ExitFrame::iterate(p0 as *const ExitFrame, p1) },
            print: |p0, p1, p2, p3, p4| unsafe {
                ApiCallbackExitFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { ExitFrame::compute_caller_state(p0 as *const ExitFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: ApiCallbackExitFrame::context,
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { ApiCallbackExitFrame::summarize(p0, p1, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiConstructExitFrame {
    pub base: ApiCallbackExitFrame,
}

impl ApiConstructExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::API_CONSTRUCT_EXIT }

    /// Summarize Frame
    #[inline]
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        ApiCallbackExitFrame::summarize_api_frame(ret, this as *const ApiCallbackExitFrame, true, allow_allocation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiConstructExitFrameVtable {
    pub type_: unsafe fn(*const ApiConstructExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ApiConstructExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ApiConstructExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ApiConstructExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ApiConstructExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ApiConstructExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ApiConstructExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ApiConstructExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const ApiConstructExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ApiConstructExitFrame, u8),
    pub get_expression_address: unsafe fn(*const ApiConstructExitFrame, i32) -> usize,
}

pub static API_CONSTRUCT_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<ApiConstructExitFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiConstructExitFrameVtable {
            type_: ApiConstructExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: ApiConstructExitFrame::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                ApiConstructExitFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { ExitFrame::compute_caller_state(p0 as *const ExitFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { ApiCallbackExitFrame::context(p0 as *const ApiCallbackExitFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { ApiConstructExitFrame::summarize(p0, p1, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

/// Api accessor exit frames are a special case of exit frames, which are used
/// whenever an Api property accessor callbacks (v8::AccessorGetterCallback or
/// v8::AccessorSetterCallback) are called. Their main purpose is to support
/// preprocessing of exceptions thrown from these callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiAccessorExitFrame {
    pub base: ExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiAccessorExitFrameVtable {
    pub type_: unsafe fn(*const ApiAccessorExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ApiAccessorExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ApiAccessorExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ApiAccessorExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ApiAccessorExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ApiAccessorExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ApiAccessorExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ApiAccessorExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const ApiAccessorExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ApiAccessorExitFrame, u8),
    pub get_expression_address: unsafe fn(*const ApiAccessorExitFrame, i32) -> usize,
}

pub static API_ACCESSOR_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<ApiAccessorExitFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiAccessorExitFrameVtable {
            type_: |p0| unsafe { ExitFrame::type_(p0 as *const ExitFrame) },
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: |p0, p1| unsafe { ExitFrame::iterate(p0 as *const ExitFrame, p1) },
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { ExitFrame::compute_caller_state(p0 as *const ExitFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { ApiAccessorExitFrame::summarize(p0, p1, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

/// Exit frame used for calling named Api accessor/interceptor callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiNamedAccessorExitFrame {
    pub base: ApiAccessorExitFrame,
}

impl ApiNamedAccessorExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::API_NAMED_ACCESSOR_EXIT }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiNamedAccessorExitFrameVtable {
    pub type_: unsafe fn(*const ApiNamedAccessorExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ApiNamedAccessorExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ApiNamedAccessorExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ApiNamedAccessorExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ApiNamedAccessorExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ApiNamedAccessorExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ApiNamedAccessorExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ApiNamedAccessorExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const ApiNamedAccessorExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ApiNamedAccessorExitFrame, u8),
    pub get_expression_address: unsafe fn(*const ApiNamedAccessorExitFrame, i32) -> usize,
}

pub static API_NAMED_ACCESSOR_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<ApiNamedAccessorExitFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiNamedAccessorExitFrameVtable {
            type_: ApiNamedAccessorExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: ApiNamedAccessorExitFrame::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                ApiNamedAccessorExitFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { ExitFrame::compute_caller_state(p0 as *const ExitFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe {
                ApiAccessorExitFrame::summarize(p0, p1 as *const ApiAccessorExitFrame, rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

/// Exit frame used for calling indexed Api interceptor callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIndexedAccessorExitFrame {
    pub base: ApiAccessorExitFrame,
}

impl ApiIndexedAccessorExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::API_INDEXED_ACCESSOR_EXIT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIndexedAccessorExitFrameVtable {
    pub type_: unsafe fn(*const ApiIndexedAccessorExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ApiIndexedAccessorExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ApiIndexedAccessorExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ApiIndexedAccessorExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const ApiIndexedAccessorExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ApiIndexedAccessorExitFrame, u8),
    pub get_expression_address: unsafe fn(*const ApiIndexedAccessorExitFrame, i32) -> usize,
}

pub static API_INDEXED_ACCESSOR_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<ApiIndexedAccessorExitFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiIndexedAccessorExitFrameVtable {
            type_: ApiIndexedAccessorExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: |p0, p1| unsafe { ExitFrame::iterate(p0 as *const ExitFrame, p1) },
            print: |p0, p1, p2, p3, p4| unsafe {
                ApiIndexedAccessorExitFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { ExitFrame::compute_caller_state(p0 as *const ExitFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe {
                ApiAccessorExitFrame::summarize(p0, p1 as *const ApiAccessorExitFrame, rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubFrame {
    pub base: TypedFrame,
}

impl StubFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::STUB }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubFrameVtable {
    pub type_: unsafe fn(*const StubFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const StubFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const StubFrame, *mut RootVisitor),
    pub print: unsafe fn(*const StubFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const StubFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const StubFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const StubFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const StubFrame) -> TaggedObject,
    pub position: unsafe fn(*const StubFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const StubFrame, u8),
    pub get_expression_address: unsafe fn(*const StubFrame, i32) -> usize,
}

pub static STUB_FRAME_VTABLE: rt::Const<(rt::VTable<StubFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StubFrameVtable {
        type_: StubFrame::type_,
        unchecked_code: StubFrame::unchecked_code,
        iterate: |p0, p1| unsafe { TypedFrame::iterate(p0 as *const TypedFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { StubFrame::summarize(p0, p1, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedJSFrame {
    pub base: JavaScriptFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedJSFrameVtable {
    pub type_: unsafe fn(*const OptimizedJSFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const OptimizedJSFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const OptimizedJSFrame, *mut RootVisitor),
    pub print: unsafe fn(*const OptimizedJSFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const OptimizedJSFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const OptimizedJSFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const OptimizedJSFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const OptimizedJSFrame) -> TaggedObject,
    pub position: unsafe fn(*const OptimizedJSFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const OptimizedJSFrame, u8),
    pub get_expression_address: unsafe fn(*const OptimizedJSFrame, i32) -> usize,
    pub function: unsafe fn(*const OptimizedJSFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const OptimizedJSFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const OptimizedJSFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const OptimizedJSFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const OptimizedJSFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut OptimizedJSFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const OptimizedJSFrame) -> bool,
    pub get_functions: unsafe fn(*const OptimizedJSFrame, *mut VectorSharedFunctionInfoTaggedAllocator),
    pub print_frame_kind: unsafe fn(*const OptimizedJSFrame, *mut StringStream),
    pub find_return_pc_for_trampoline: unsafe fn(*const OptimizedJSFrame, usize, i32) -> i32,
}

pub static OPTIMIZED_JS_FRAME_VTABLE: rt::Const<(rt::VTable<OptimizedJSFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizedJSFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: |p0, p1| unsafe { JavaScriptFrame::iterate(p0 as *const JavaScriptFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::print(
                p0 as *const JavaScriptFrame,
                p1,
                StackFramePrintMode::print_mode(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe {
            JavaScriptFrame::get_caller_stack_pointer(p0 as *const JavaScriptFrame)
        },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { OptimizedJSFrame::summarize(p0, p1, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: |p0| unsafe {
            CommonFrameWithJSLinkage::compute_parameters_count(p0 as *const CommonFrameWithJSLinkage)
        },
        get_actual_argument_count: |p0| unsafe {
            JavaScriptFrame::get_actual_argument_count(p0 as *const JavaScriptFrame)
        },
        lookup_exception_handler_in_table: OptimizedJSFrame::lookup_exception_handler_in_table,
        is_constructor: |p0| unsafe { JavaScriptFrame::is_constructor(p0 as *const JavaScriptFrame) },
        get_functions: OptimizedJSFrame::get_functions,
        print_frame_kind: |p0, p1| unsafe { JavaScriptFrame::print_frame_kind(p0 as *const JavaScriptFrame, p1) },
        find_return_pc_for_trampoline: |p0, p1, p2| rt::pure_virtual(),
    },
},));

/// An unoptimized frame is a JavaScript frame that is executing bytecode. It
/// may be executing it using the interpreter, or via baseline code compiled from
/// the bytecode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedJSFrame {
    pub base: JavaScriptFrame,
}

impl UnoptimizedJSFrame {
    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn cast_2(frame: *const StackFrame) -> *const Self { frame as *const Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedJSFrameVtable {
    pub type_: unsafe fn(*const UnoptimizedJSFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const UnoptimizedJSFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const UnoptimizedJSFrame, *mut RootVisitor),
    pub print: unsafe fn(*const UnoptimizedJSFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const UnoptimizedJSFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const UnoptimizedJSFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const UnoptimizedJSFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const UnoptimizedJSFrame) -> TaggedObject,
    pub position: unsafe fn(*const UnoptimizedJSFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const UnoptimizedJSFrame, u8),
    pub get_expression_address: unsafe fn(*const UnoptimizedJSFrame, i32) -> usize,
    pub function: unsafe fn(*const UnoptimizedJSFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const UnoptimizedJSFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const UnoptimizedJSFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const UnoptimizedJSFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const UnoptimizedJSFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut UnoptimizedJSFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const UnoptimizedJSFrame) -> bool,
    pub get_functions: unsafe fn(*const UnoptimizedJSFrame, *mut VectorSharedFunctionInfoTaggedAllocator),
    pub print_frame_kind: unsafe fn(*const UnoptimizedJSFrame, *mut StringStream),
    pub get_bytecode_offset: unsafe fn(*const UnoptimizedJSFrame) -> i32,
}

pub static UNOPTIMIZED_JS_FRAME_VTABLE: rt::Const<(rt::VTable<UnoptimizedJSFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnoptimizedJSFrameVtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: |p0| unsafe {
                CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage)
            },
            iterate: |p0, p1| unsafe { JavaScriptFrame::iterate(p0 as *const JavaScriptFrame, p1) },
            print: |p0, p1, p2, p3, p4| unsafe {
                JavaScriptFrame::print(
                    p0 as *const JavaScriptFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe {
                JavaScriptFrame::get_caller_stack_pointer(p0 as *const JavaScriptFrame)
            },
            compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
            position: UnoptimizedJSFrame::position,
            summarize: |p0, p1, p2| unsafe { UnoptimizedJSFrame::summarize(p0, p1, rt::same_bytes(p2)) },
            get_expression_address: UnoptimizedJSFrame::get_expression_address,
            function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
            receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
            get_parameter: |p0, p1| unsafe {
                CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
            },
            compute_parameters_count: |p0| unsafe {
                CommonFrameWithJSLinkage::compute_parameters_count(p0 as *const CommonFrameWithJSLinkage)
            },
            get_actual_argument_count: |p0| unsafe {
                JavaScriptFrame::get_actual_argument_count(p0 as *const JavaScriptFrame)
            },
            lookup_exception_handler_in_table: UnoptimizedJSFrame::lookup_exception_handler_in_table,
            is_constructor: |p0| unsafe { JavaScriptFrame::is_constructor(p0 as *const JavaScriptFrame) },
            get_functions: |p0, p1| unsafe { JavaScriptFrame::get_functions(p0 as *const JavaScriptFrame, p1) },
            print_frame_kind: |p0, p1| unsafe { JavaScriptFrame::print_frame_kind(p0 as *const JavaScriptFrame, p1) },
            get_bytecode_offset: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpretedFrame {
    pub base: UnoptimizedJSFrame,
}

impl InterpretedFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::INTERPRETED }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn cast_2(frame: *const StackFrame) -> *const Self { frame as *const Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpretedFrameVtable {
    pub type_: unsafe fn(*const InterpretedFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const InterpretedFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const InterpretedFrame, *mut RootVisitor),
    pub print: unsafe fn(*const InterpretedFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const InterpretedFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const InterpretedFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const InterpretedFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const InterpretedFrame) -> TaggedObject,
    pub position: unsafe fn(*const InterpretedFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const InterpretedFrame, u8),
    pub get_expression_address: unsafe fn(*const InterpretedFrame, i32) -> usize,
    pub function: unsafe fn(*const InterpretedFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const InterpretedFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const InterpretedFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const InterpretedFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const InterpretedFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut InterpretedFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const InterpretedFrame) -> bool,
    pub get_functions: unsafe fn(*const InterpretedFrame, *mut VectorSharedFunctionInfoTaggedAllocator),
    pub print_frame_kind: unsafe fn(*const InterpretedFrame, *mut StringStream),
    pub get_bytecode_offset: unsafe fn(*const InterpretedFrame) -> i32,
}

pub static INTERPRETED_FRAME_VTABLE: rt::Const<(rt::VTable<InterpretedFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpretedFrameVtable {
        type_: InterpretedFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: |p0, p1| unsafe { JavaScriptFrame::iterate(p0 as *const JavaScriptFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::print(
                p0 as *const JavaScriptFrame,
                p1,
                StackFramePrintMode::print_mode(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe {
            JavaScriptFrame::get_caller_stack_pointer(p0 as *const JavaScriptFrame)
        },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { UnoptimizedJSFrame::position(p0 as *const UnoptimizedJSFrame) },
        summarize: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::summarize(p0, p1 as *const UnoptimizedJSFrame, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe {
            UnoptimizedJSFrame::get_expression_address(p0 as *const UnoptimizedJSFrame, p1)
        },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: |p0| unsafe {
            CommonFrameWithJSLinkage::compute_parameters_count(p0 as *const CommonFrameWithJSLinkage)
        },
        get_actual_argument_count: |p0| unsafe {
            JavaScriptFrame::get_actual_argument_count(p0 as *const JavaScriptFrame)
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::lookup_exception_handler_in_table(p0 as *mut UnoptimizedJSFrame, p1, p2)
        },
        is_constructor: |p0| unsafe { JavaScriptFrame::is_constructor(p0 as *const JavaScriptFrame) },
        get_functions: |p0, p1| unsafe { JavaScriptFrame::get_functions(p0 as *const JavaScriptFrame, p1) },
        print_frame_kind: |p0, p1| unsafe { JavaScriptFrame::print_frame_kind(p0 as *const JavaScriptFrame, p1) },
        get_bytecode_offset: InterpretedFrame::get_bytecode_offset,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineFrame {
    pub base: UnoptimizedJSFrame,
}

impl BaselineFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::BASELINE }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn cast_2(frame: *const StackFrame) -> *const Self { frame as *const Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineFrameVtable {
    pub type_: unsafe fn(*const BaselineFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const BaselineFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const BaselineFrame, *mut RootVisitor),
    pub print: unsafe fn(*const BaselineFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const BaselineFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const BaselineFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const BaselineFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const BaselineFrame) -> TaggedObject,
    pub position: unsafe fn(*const BaselineFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const BaselineFrame, u8),
    pub get_expression_address: unsafe fn(*const BaselineFrame, i32) -> usize,
    pub function: unsafe fn(*const BaselineFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const BaselineFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const BaselineFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const BaselineFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const BaselineFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut BaselineFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const BaselineFrame) -> bool,
    pub get_functions: unsafe fn(*const BaselineFrame, *mut VectorSharedFunctionInfoTaggedAllocator),
    pub print_frame_kind: unsafe fn(*const BaselineFrame, *mut StringStream),
    pub get_bytecode_offset: unsafe fn(*const BaselineFrame) -> i32,
}

pub static BASELINE_FRAME_VTABLE: rt::Const<(rt::VTable<BaselineFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaselineFrameVtable {
        type_: BaselineFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: |p0, p1| unsafe { JavaScriptFrame::iterate(p0 as *const JavaScriptFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::print(
                p0 as *const JavaScriptFrame,
                p1,
                StackFramePrintMode::print_mode(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe {
            JavaScriptFrame::get_caller_stack_pointer(p0 as *const JavaScriptFrame)
        },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { UnoptimizedJSFrame::position(p0 as *const UnoptimizedJSFrame) },
        summarize: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::summarize(p0, p1 as *const UnoptimizedJSFrame, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe {
            UnoptimizedJSFrame::get_expression_address(p0 as *const UnoptimizedJSFrame, p1)
        },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: |p0| unsafe {
            CommonFrameWithJSLinkage::compute_parameters_count(p0 as *const CommonFrameWithJSLinkage)
        },
        get_actual_argument_count: |p0| unsafe {
            JavaScriptFrame::get_actual_argument_count(p0 as *const JavaScriptFrame)
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::lookup_exception_handler_in_table(p0 as *mut UnoptimizedJSFrame, p1, p2)
        },
        is_constructor: |p0| unsafe { JavaScriptFrame::is_constructor(p0 as *const JavaScriptFrame) },
        get_functions: |p0, p1| unsafe { JavaScriptFrame::get_functions(p0 as *const JavaScriptFrame, p1) },
        print_frame_kind: |p0, p1| unsafe { JavaScriptFrame::print_frame_kind(p0 as *const JavaScriptFrame, p1) },
        get_bytecode_offset: BaselineFrame::get_bytecode_offset,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevFrame {
    pub base: OptimizedJSFrame,
}

impl MaglevFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::MAGLEV }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevFrameVtable {
    pub type_: unsafe fn(*const MaglevFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const MaglevFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const MaglevFrame, *mut RootVisitor),
    pub print: unsafe fn(*const MaglevFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const MaglevFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const MaglevFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const MaglevFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const MaglevFrame) -> TaggedObject,
    pub position: unsafe fn(*const MaglevFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const MaglevFrame, u8),
    pub get_expression_address: unsafe fn(*const MaglevFrame, i32) -> usize,
    pub function: unsafe fn(*const MaglevFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const MaglevFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const MaglevFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const MaglevFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const MaglevFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut MaglevFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const MaglevFrame) -> bool,
    pub get_functions: unsafe fn(*const MaglevFrame, *mut VectorSharedFunctionInfoTaggedAllocator),
    pub print_frame_kind: unsafe fn(*const MaglevFrame, *mut StringStream),
    pub find_return_pc_for_trampoline: unsafe fn(*const MaglevFrame, usize, i32) -> i32,
}

pub static MAGLEV_FRAME_VTABLE: rt::Const<(rt::VTable<MaglevFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevFrameVtable {
        type_: MaglevFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: MaglevFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::print(
                p0 as *const JavaScriptFrame,
                p1,
                StackFramePrintMode::print_mode(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe {
            JavaScriptFrame::get_caller_stack_pointer(p0 as *const JavaScriptFrame)
        },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe {
            OptimizedJSFrame::summarize(p0, p1 as *const OptimizedJSFrame, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: |p0| unsafe {
            CommonFrameWithJSLinkage::compute_parameters_count(p0 as *const CommonFrameWithJSLinkage)
        },
        get_actual_argument_count: |p0| unsafe {
            JavaScriptFrame::get_actual_argument_count(p0 as *const JavaScriptFrame)
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            OptimizedJSFrame::lookup_exception_handler_in_table(p0 as *mut OptimizedJSFrame, p1, p2)
        },
        is_constructor: |p0| unsafe { JavaScriptFrame::is_constructor(p0 as *const JavaScriptFrame) },
        get_functions: |p0, p1| unsafe { OptimizedJSFrame::get_functions(p0 as *const OptimizedJSFrame, p1) },
        print_frame_kind: |p0, p1| unsafe { JavaScriptFrame::print_frame_kind(p0 as *const JavaScriptFrame, p1) },
        find_return_pc_for_trampoline: |p0, p1, p2| unsafe {
            MaglevFrame::find_return_pc_for_trampoline(p0, rt::same_bytes(p1), p2)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanJSFrame {
    pub base: OptimizedJSFrame,
}

impl TurbofanJSFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::TURBOFAN_JS }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanJSFrameVtable {
    pub type_: unsafe fn(*const TurbofanJSFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const TurbofanJSFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const TurbofanJSFrame, *mut RootVisitor),
    pub print: unsafe fn(*const TurbofanJSFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const TurbofanJSFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const TurbofanJSFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const TurbofanJSFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const TurbofanJSFrame) -> TaggedObject,
    pub position: unsafe fn(*const TurbofanJSFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const TurbofanJSFrame, u8),
    pub get_expression_address: unsafe fn(*const TurbofanJSFrame, i32) -> usize,
    pub function: unsafe fn(*const TurbofanJSFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const TurbofanJSFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const TurbofanJSFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const TurbofanJSFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const TurbofanJSFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut TurbofanJSFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const TurbofanJSFrame) -> bool,
    pub get_functions: unsafe fn(*const TurbofanJSFrame, *mut VectorSharedFunctionInfoTaggedAllocator),
    pub print_frame_kind: unsafe fn(*const TurbofanJSFrame, *mut StringStream),
    pub find_return_pc_for_trampoline: unsafe fn(*const TurbofanJSFrame, usize, i32) -> i32,
}

pub static TURBOFAN_JS_FRAME_VTABLE: rt::Const<(rt::VTable<TurbofanJSFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurbofanJSFrameVtable {
        type_: TurbofanJSFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: TurbofanJSFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::print(
                p0 as *const JavaScriptFrame,
                p1,
                StackFramePrintMode::print_mode(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe {
            JavaScriptFrame::get_caller_stack_pointer(p0 as *const JavaScriptFrame)
        },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe {
            OptimizedJSFrame::summarize(p0, p1 as *const OptimizedJSFrame, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: TurbofanJSFrame::compute_parameters_count,
        get_actual_argument_count: |p0| unsafe {
            JavaScriptFrame::get_actual_argument_count(p0 as *const JavaScriptFrame)
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            OptimizedJSFrame::lookup_exception_handler_in_table(p0 as *mut OptimizedJSFrame, p1, p2)
        },
        is_constructor: |p0| unsafe { JavaScriptFrame::is_constructor(p0 as *const JavaScriptFrame) },
        get_functions: |p0, p1| unsafe { OptimizedJSFrame::get_functions(p0 as *const OptimizedJSFrame, p1) },
        print_frame_kind: |p0, p1| unsafe { JavaScriptFrame::print_frame_kind(p0 as *const JavaScriptFrame, p1) },
        find_return_pc_for_trampoline: |p0, p1, p2| unsafe {
            TurbofanJSFrame::find_return_pc_for_trampoline(p0, rt::same_bytes(p1), p2)
        },
    },
},));

/// Builtin frames are built for builtins with JavaScript linkage, such as
/// various standard library functions (i.e. Math.asin, Math.floor, etc.).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrame {
    pub base: TypedFrameWithJSLinkage,
}

impl BuiltinFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::BUILTIN }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrameVtable {
    pub type_: unsafe fn(*const BuiltinFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const BuiltinFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const BuiltinFrame, *mut RootVisitor),
    pub print: unsafe fn(*const BuiltinFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const BuiltinFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const BuiltinFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const BuiltinFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const BuiltinFrame) -> TaggedObject,
    pub position: unsafe fn(*const BuiltinFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const BuiltinFrame, u8),
    pub get_expression_address: unsafe fn(*const BuiltinFrame, i32) -> usize,
    pub function: unsafe fn(*const BuiltinFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const BuiltinFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const BuiltinFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const BuiltinFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const BuiltinFrame) -> u32,
    pub lookup_exception_handler_in_table: unsafe fn(*mut BuiltinFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const BuiltinFrame) -> bool,
}

pub static BUILTIN_FRAME_VTABLE: rt::Const<(rt::VTable<BuiltinFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BuiltinFrameVtable {
        type_: BuiltinFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: |p0, p1| unsafe { TypedFrameWithJSLinkage::iterate(p0 as *const TypedFrameWithJSLinkage, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        function: BuiltinFrame::function,
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: BuiltinFrame::compute_parameters_count,
        get_actual_argument_count: |p0| unsafe {
            CommonFrameWithJSLinkage::get_actual_argument_count(p0 as *const CommonFrameWithJSLinkage)
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::lookup_exception_handler_in_table(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        is_constructor: |p0| unsafe { CommonFrameWithJSLinkage::is_constructor(p0 as *const CommonFrameWithJSLinkage) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrame {
    pub base: TypedFrame,
}

impl WasmFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrameVtable {
    pub type_: unsafe fn(*const WasmFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmFrame, i32) -> usize,
    pub wasm_instance: unsafe fn(*const WasmFrame) -> Tagged<WasmInstanceObject>,
    pub trusted_instance_data: unsafe fn(*const WasmFrame) -> Tagged<WasmTrustedInstanceData>,
    pub wasm_code: unsafe fn(*const WasmFrame) -> *mut WasmCode,
}

pub static WASM_FRAME_VTABLE: rt::Const<(rt::VTable<WasmFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmFrameVtable {
        type_: WasmFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: WasmFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            WasmFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: WasmFrame::context,
        position: WasmFrame::position,
        summarize: |p0, p1, p2| unsafe { WasmFrame::summarize(p0, p1, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        wasm_instance: WasmFrame::wasm_instance,
        trusted_instance_data: WasmFrame::trusted_instance_data,
        wasm_code: WasmFrame::wasm_code,
    },
},));

/// Wasm to C-API exit frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExitFrame {
    pub base: WasmFrame,
}

impl WasmExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM_EXIT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExitFrameVtable {
    pub type_: unsafe fn(*const WasmExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmExitFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmExitFrame, i32) -> usize,
    pub wasm_instance: unsafe fn(*const WasmExitFrame) -> Tagged<WasmInstanceObject>,
    pub trusted_instance_data: unsafe fn(*const WasmExitFrame) -> Tagged<WasmTrustedInstanceData>,
    pub wasm_code: unsafe fn(*const WasmExitFrame) -> *mut WasmCode,
}

pub static WASM_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<WasmExitFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmExitFrameVtable {
        type_: WasmExitFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: |p0, p1| unsafe { WasmFrame::iterate(p0 as *const WasmFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            WasmFrame::print(p0 as *const WasmFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { WasmFrame::context(p0 as *const WasmFrame) },
        position: |p0| unsafe { WasmFrame::position(p0 as *const WasmFrame) },
        summarize: |p0, p1, p2| unsafe { WasmFrame::summarize(p0, p1 as *const WasmFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        wasm_instance: |p0| unsafe { WasmFrame::wasm_instance(p0 as *const WasmFrame) },
        trusted_instance_data: |p0| unsafe { WasmFrame::trusted_instance_data(p0 as *const WasmFrame) },
        wasm_code: |p0| unsafe { WasmFrame::wasm_code(p0 as *const WasmFrame) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugBreakFrame {
    pub base: TypedFrame,
}

impl WasmDebugBreakFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM_DEBUG_BREAK }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugBreakFrameVtable {
    pub type_: unsafe fn(*const WasmDebugBreakFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmDebugBreakFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmDebugBreakFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmDebugBreakFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmDebugBreakFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmDebugBreakFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmDebugBreakFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmDebugBreakFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmDebugBreakFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmDebugBreakFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmDebugBreakFrame, i32) -> usize,
}

pub static WASM_DEBUG_BREAK_FRAME_VTABLE: rt::Const<(rt::VTable<WasmDebugBreakFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDebugBreakFrameVtable {
            type_: WasmDebugBreakFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: WasmDebugBreakFrame::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                WasmDebugBreakFrame::print(p0, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsFrame {
    pub base: WasmFrame,
}

impl WasmToJsFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM_TO_JS }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsFrameVtable {
    pub type_: unsafe fn(*const WasmToJsFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmToJsFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmToJsFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmToJsFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmToJsFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmToJsFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmToJsFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmToJsFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmToJsFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmToJsFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmToJsFrame, i32) -> usize,
    pub wasm_instance: unsafe fn(*const WasmToJsFrame) -> Tagged<WasmInstanceObject>,
    pub trusted_instance_data: unsafe fn(*const WasmToJsFrame) -> Tagged<WasmTrustedInstanceData>,
    pub wasm_code: unsafe fn(*const WasmToJsFrame) -> *mut WasmCode,
}

pub static WASM_TO_JS_FRAME_VTABLE: rt::Const<(rt::VTable<WasmToJsFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmToJsFrameVtable {
        type_: WasmToJsFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: |p0, p1| unsafe { WasmFrame::iterate(p0 as *const WasmFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            WasmFrame::print(p0 as *const WasmFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { WasmFrame::context(p0 as *const WasmFrame) },
        position: WasmToJsFrame::position,
        summarize: |p0, p1, p2| unsafe { WasmFrame::summarize(p0, p1 as *const WasmFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        wasm_instance: WasmToJsFrame::wasm_instance,
        trusted_instance_data: WasmToJsFrame::trusted_instance_data,
        wasm_code: |p0| unsafe { WasmFrame::wasm_code(p0 as *const WasmFrame) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsToWasmFrame {
    pub base: StubFrame,
}

impl JsToWasmFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::JS_TO_WASM }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsToWasmFrameVtable {
    pub type_: unsafe fn(*const JsToWasmFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const JsToWasmFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const JsToWasmFrame, *mut RootVisitor),
    pub print: unsafe fn(*const JsToWasmFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const JsToWasmFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const JsToWasmFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const JsToWasmFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const JsToWasmFrame) -> TaggedObject,
    pub position: unsafe fn(*const JsToWasmFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const JsToWasmFrame, u8),
    pub get_expression_address: unsafe fn(*const JsToWasmFrame, i32) -> usize,
}

pub static JS_TO_WASM_FRAME_VTABLE: rt::Const<(rt::VTable<JsToWasmFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsToWasmFrameVtable {
        type_: JsToWasmFrame::type_,
        unchecked_code: |p0| unsafe { StubFrame::unchecked_code(p0 as *const StubFrame) },
        iterate: JsToWasmFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { StubFrame::summarize(p0, p1 as *const StubFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJspiFrame {
    pub base: ExitFrame,
}

impl WasmJspiFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM_JSPI }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJspiFrameVtable {
    pub type_: unsafe fn(*const WasmJspiFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmJspiFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmJspiFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmJspiFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmJspiFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmJspiFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmJspiFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmJspiFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmJspiFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmJspiFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmJspiFrame, i32) -> usize,
}

pub static WASM_JSPI_FRAME_VTABLE: rt::Const<(rt::VTable<WasmJspiFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmJspiFrameVtable {
        type_: WasmJspiFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: WasmJspiFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { ExitFrame::compute_caller_state(p0 as *const ExitFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryFrame {
    pub base: TypedFrame,
}

impl WasmStackEntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM_STACK_ENTRY }

    #[inline]
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryFrameVtable {
    pub type_: unsafe fn(*const WasmStackEntryFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmStackEntryFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmStackEntryFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmStackEntryFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmStackEntryFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmStackEntryFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmStackEntryFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmStackEntryFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmStackEntryFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmStackEntryFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmStackEntryFrame, i32) -> usize,
}

pub static WASM_STACK_ENTRY_FRAME_VTABLE: rt::Const<(rt::VTable<WasmStackEntryFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmStackEntryFrameVtable {
            type_: WasmStackEntryFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: WasmStackEntryFrame::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackExitFrame {
    pub base: TypedFrame,
}

impl WasmStackExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM_STACK_EXIT }

    #[inline]
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackExitFrameVtable {
    pub type_: unsafe fn(*const WasmStackExitFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmStackExitFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmStackExitFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmStackExitFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmStackExitFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmStackExitFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmStackExitFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmStackExitFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmStackExitFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmStackExitFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmStackExitFrame, i32) -> usize,
}

pub static WASM_STACK_EXIT_FRAME_VTABLE: rt::Const<(rt::VTable<WasmStackExitFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmStackExitFrameVtable {
            type_: WasmStackExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: WasmStackExitFrame::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryFrame {
    pub base: StubFrame,
}

impl CWasmEntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::C_WASM_ENTRY }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryFrameVtable {
    pub type_: unsafe fn(*const CWasmEntryFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const CWasmEntryFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const CWasmEntryFrame, *mut RootVisitor),
    pub print: unsafe fn(*const CWasmEntryFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const CWasmEntryFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const CWasmEntryFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const CWasmEntryFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const CWasmEntryFrame) -> TaggedObject,
    pub position: unsafe fn(*const CWasmEntryFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const CWasmEntryFrame, u8),
    pub get_expression_address: unsafe fn(*const CWasmEntryFrame, i32) -> usize,
}

pub static C_WASM_ENTRY_FRAME_VTABLE: rt::Const<(rt::VTable<CWasmEntryFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryFrameVtable {
        type_: CWasmEntryFrame::type_,
        unchecked_code: |p0| unsafe { StubFrame::unchecked_code(p0 as *const StubFrame) },
        iterate: |p0, p1| unsafe { TypedFrame::iterate(p0 as *const TypedFrame, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: CWasmEntryFrame::get_caller_state,
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { StubFrame::summarize(p0, p1 as *const StubFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffSetupFrame {
    pub base: TypedFrame,
}

impl WasmLiftoffSetupFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::WASM_LIFTOFF_SETUP }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffSetupFrameVtable {
    pub type_: unsafe fn(*const WasmLiftoffSetupFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const WasmLiftoffSetupFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const WasmLiftoffSetupFrame, *mut RootVisitor),
    pub print: unsafe fn(*const WasmLiftoffSetupFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const WasmLiftoffSetupFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const WasmLiftoffSetupFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const WasmLiftoffSetupFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const WasmLiftoffSetupFrame) -> TaggedObject,
    pub position: unsafe fn(*const WasmLiftoffSetupFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const WasmLiftoffSetupFrame, u8),
    pub get_expression_address: unsafe fn(*const WasmLiftoffSetupFrame, i32) -> usize,
}

pub static WASM_LIFTOFF_SETUP_FRAME_VTABLE: rt::Const<(rt::VTable<WasmLiftoffSetupFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLiftoffSetupFrameVtable {
            type_: WasmLiftoffSetupFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: WasmLiftoffSetupFrame::iterate,
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: WasmLiftoffSetupFrame::compute_caller_state,
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalFrame {
    pub base: TypedFrame,
}

impl InternalFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::INTERNAL }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalFrameVtable {
    pub type_: unsafe fn(*const InternalFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const InternalFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const InternalFrame, *mut RootVisitor),
    pub print: unsafe fn(*const InternalFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const InternalFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const InternalFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const InternalFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const InternalFrame) -> TaggedObject,
    pub position: unsafe fn(*const InternalFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const InternalFrame, u8),
    pub get_expression_address: unsafe fn(*const InternalFrame, i32) -> usize,
}

pub static INTERNAL_FRAME_VTABLE: rt::Const<(rt::VTable<InternalFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InternalFrameVtable {
        type_: InternalFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: InternalFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

/// Construct frames are special trampoline frames introduced to handle
/// function invocations through 'new'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructFrame {
    pub base: InternalFrame,
}

impl ConstructFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::CONSTRUCT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructFrameVtable {
    pub type_: unsafe fn(*const ConstructFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const ConstructFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const ConstructFrame, *mut RootVisitor),
    pub print: unsafe fn(*const ConstructFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const ConstructFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const ConstructFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const ConstructFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const ConstructFrame) -> TaggedObject,
    pub position: unsafe fn(*const ConstructFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const ConstructFrame, u8),
    pub get_expression_address: unsafe fn(*const ConstructFrame, i32) -> usize,
}

pub static CONSTRUCT_FRAME_VTABLE: rt::Const<(rt::VTable<ConstructFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstructFrameVtable {
        type_: ConstructFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: ConstructFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

/// Fast construct frames are special construct trampoline frames that avoid
/// pushing arguments to the stack twice.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructFrame {
    pub base: InternalFrame,
}

impl FastConstructFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::FAST_CONSTRUCT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructFrameVtable {
    pub type_: unsafe fn(*const FastConstructFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const FastConstructFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const FastConstructFrame, *mut RootVisitor),
    pub print: unsafe fn(*const FastConstructFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const FastConstructFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const FastConstructFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const FastConstructFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const FastConstructFrame) -> TaggedObject,
    pub position: unsafe fn(*const FastConstructFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const FastConstructFrame, u8),
    pub get_expression_address: unsafe fn(*const FastConstructFrame, i32) -> usize,
}

pub static FAST_CONSTRUCT_FRAME_VTABLE: rt::Const<(rt::VTable<FastConstructFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FastConstructFrameVtable {
            type_: FastConstructFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: |p0, p1| unsafe { InternalFrame::iterate(p0 as *const InternalFrame, p1) },
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrame {
    pub base: InternalFrame,
}

impl BuiltinContinuationFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::BUILTIN_CONTINUATION }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrameVtable {
    pub type_: unsafe fn(*const BuiltinContinuationFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const BuiltinContinuationFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const BuiltinContinuationFrame, *mut RootVisitor),
    pub print: unsafe fn(*const BuiltinContinuationFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const BuiltinContinuationFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const BuiltinContinuationFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const BuiltinContinuationFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const BuiltinContinuationFrame) -> TaggedObject,
    pub position: unsafe fn(*const BuiltinContinuationFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const BuiltinContinuationFrame, u8),
    pub get_expression_address: unsafe fn(*const BuiltinContinuationFrame, i32) -> usize,
}

pub static BUILTIN_CONTINUATION_FRAME_VTABLE: rt::Const<(rt::VTable<BuiltinContinuationFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BuiltinContinuationFrameVtable {
            type_: BuiltinContinuationFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            iterate: |p0, p1| unsafe { InternalFrame::iterate(p0 as *const InternalFrame, p1) },
            print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::print(
                    p0 as *const StackFrame,
                    p1,
                    StackFramePrintMode::print_mode(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
            compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
            get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe {
                CommonFrame::get_expression_address(p0 as *const CommonFrame, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationFrame {
    pub base: TypedFrameWithJSLinkage,
}

impl JavaScriptBuiltinContinuationFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationFrameVtable {
    pub type_: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut RootVisitor),
    pub print: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> TaggedObject,
    pub position: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const JavaScriptBuiltinContinuationFrame, u8),
    pub get_expression_address: unsafe fn(*const JavaScriptBuiltinContinuationFrame, i32) -> usize,
    pub function: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const JavaScriptBuiltinContinuationFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> u32,
    pub lookup_exception_handler_in_table:
        unsafe fn(*mut JavaScriptBuiltinContinuationFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> bool,
}

pub static JAVA_SCRIPT_BUILTIN_CONTINUATION_FRAME_VTABLE: rt::Const<(
    rt::VTable<JavaScriptBuiltinContinuationFrameVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JavaScriptBuiltinContinuationFrameVtable {
        type_: JavaScriptBuiltinContinuationFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: |p0, p1| unsafe { TypedFrameWithJSLinkage::iterate(p0 as *const TypedFrameWithJSLinkage, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: JavaScriptBuiltinContinuationFrame::context,
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        function: JavaScriptBuiltinContinuationFrame::function,
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: JavaScriptBuiltinContinuationFrame::compute_parameters_count,
        get_actual_argument_count: |p0| unsafe {
            CommonFrameWithJSLinkage::get_actual_argument_count(p0 as *const CommonFrameWithJSLinkage)
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::lookup_exception_handler_in_table(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        is_constructor: |p0| unsafe { CommonFrameWithJSLinkage::is_constructor(p0 as *const CommonFrameWithJSLinkage) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationWithCatchFrame {
    pub base: JavaScriptBuiltinContinuationFrame,
}

impl JavaScriptBuiltinContinuationWithCatchFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationWithCatchFrameVtable {
    pub type_: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut RootVisitor),
    pub print: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut StackFrameState),
    pub get_caller_state:
        unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> TaggedObject,
    pub position: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const JavaScriptBuiltinContinuationWithCatchFrame, u8),
    pub get_expression_address: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, i32) -> usize,
    pub function: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> Tagged<JSFunction>,
    pub receiver: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> TaggedObject,
    pub get_parameter: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, i32) -> TaggedObject,
    pub compute_parameters_count: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> u32,
    pub get_actual_argument_count: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> u32,
    pub lookup_exception_handler_in_table:
        unsafe fn(*mut JavaScriptBuiltinContinuationWithCatchFrame, *mut i32, *mut CatchPrediction) -> i32,
    pub is_constructor: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> bool,
}

pub static JAVA_SCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME_VTABLE: rt::Const<(
    rt::VTable<JavaScriptBuiltinContinuationWithCatchFrameVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JavaScriptBuiltinContinuationWithCatchFrameVtable {
        type_: JavaScriptBuiltinContinuationWithCatchFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        iterate: |p0, p1| unsafe { TypedFrameWithJSLinkage::iterate(p0 as *const TypedFrameWithJSLinkage, p1) },
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { CommonFrame::compute_caller_state(p0 as *const CommonFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe {
            JavaScriptBuiltinContinuationFrame::context(p0 as *const JavaScriptBuiltinContinuationFrame)
        },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe {
            JavaScriptBuiltinContinuationFrame::function(p0 as *const JavaScriptBuiltinContinuationFrame)
        },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        get_parameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::get_parameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        compute_parameters_count: |p0| unsafe {
            JavaScriptBuiltinContinuationFrame::compute_parameters_count(
                p0 as *const JavaScriptBuiltinContinuationFrame,
            )
        },
        get_actual_argument_count: |p0| unsafe {
            CommonFrameWithJSLinkage::get_actual_argument_count(p0 as *const CommonFrameWithJSLinkage)
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::lookup_exception_handler_in_table(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        is_constructor: |p0| unsafe { CommonFrameWithJSLinkage::is_constructor(p0 as *const CommonFrameWithJSLinkage) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpFrame {
    pub base: TypedFrame,
}

impl IrregexpFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrameType { StackFrame::IRREGEXP }

    #[inline]
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        // Irregexp frames should not be visited by GC because they are not visible
        // to any stack iterator except StackFrameIteratorForProfiler, which is not
        // used by GC.
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpFrameVtable {
    pub type_: unsafe fn(*const IrregexpFrame) -> StackFrameType,
    pub unchecked_code: unsafe fn(*const IrregexpFrame) -> TaggedHeapObject,
    pub iterate: unsafe fn(*const IrregexpFrame, *mut RootVisitor),
    pub print: unsafe fn(*const IrregexpFrame, *mut StringStream, u32, i32, u8),
    pub get_caller_stack_pointer: unsafe fn(*const IrregexpFrame) -> usize,
    pub compute_caller_state: unsafe fn(*const IrregexpFrame, *mut StackFrameState),
    pub get_caller_state: unsafe fn(*const IrregexpFrame, *mut StackFrameState) -> StackFrameType,
    pub context: unsafe fn(*const IrregexpFrame) -> TaggedObject,
    pub position: unsafe fn(*const IrregexpFrame) -> i32,
    pub summarize: unsafe fn(*mut FrameSummaries, *const IrregexpFrame, u8),
    pub get_expression_address: unsafe fn(*const IrregexpFrame, i32) -> usize,
}

pub static IRREGEXP_FRAME_VTABLE: rt::Const<(rt::VTable<IrregexpFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IrregexpFrameVtable {
        type_: IrregexpFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        iterate: IrregexpFrame::iterate,
        print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::print(p0 as *const StackFrame, p1, StackFramePrintMode::print_mode(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { CommonFrame::get_caller_stack_pointer(p0 as *const CommonFrame) },
        compute_caller_state: |p0, p1| unsafe { TypedFrame::compute_caller_state(p0 as *const TypedFrame, p1) },
        get_caller_state: |p0, p1| unsafe { StackFrame::get_caller_state(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        summarize: |p0, p1, p2| unsafe { CommonFrame::summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { CommonFrame::get_expression_address(p0 as *const CommonFrame, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorBase {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub entry_frame: EntryFrame,
    pub frame: *mut StackFrame,
    pub handler: *mut StackHandler,
    /// Stop at the end of the topmost (wasm) stack.
    pub first_stack_only: bool,
    /// Current wasm stack being iterated.
    pub wasm_stack: *mut StackMemory,
}

impl StackFrameIteratorBase {
    #[inline(always)]
    pub unsafe fn uninitialized(&self) -> *mut i8 { &raw const self.entry_frame as *mut i8 }

    #[inline(always)]
    pub unsafe fn construct_entry_frame(&self) -> *mut ConstructEntryFrame {
        &raw const self.entry_frame as *mut ConstructEntryFrame
    }

    #[inline(always)]
    pub unsafe fn exit_frame(&self) -> *mut ExitFrame { &raw const self.entry_frame as *mut ExitFrame }

    #[inline(always)]
    pub unsafe fn interpreted_frame(&self) -> *mut InterpretedFrame {
        &raw const self.entry_frame as *mut InterpretedFrame
    }

    #[inline(always)]
    pub unsafe fn baseline_frame(&self) -> *mut BaselineFrame { &raw const self.entry_frame as *mut BaselineFrame }

    #[inline(always)]
    pub unsafe fn maglev_frame(&self) -> *mut MaglevFrame { &raw const self.entry_frame as *mut MaglevFrame }

    #[inline(always)]
    pub unsafe fn turbofan_js_frame(&self) -> *mut TurbofanJSFrame {
        &raw const self.entry_frame as *mut TurbofanJSFrame
    }

    #[inline(always)]
    pub unsafe fn stub_frame(&self) -> *mut StubFrame { &raw const self.entry_frame as *mut StubFrame }

    #[inline(always)]
    pub unsafe fn turbofan_stub_with_context_frame(&self) -> *mut TurbofanStubWithContextFrame {
        &raw const self.entry_frame as *mut TurbofanStubWithContextFrame
    }

    #[inline(always)]
    pub unsafe fn builtin_continuation_frame(&self) -> *mut BuiltinContinuationFrame {
        &raw const self.entry_frame as *mut BuiltinContinuationFrame
    }

    #[inline(always)]
    pub unsafe fn java_script_builtin_continuation_frame(&self) -> *mut JavaScriptBuiltinContinuationFrame {
        &raw const self.entry_frame as *mut JavaScriptBuiltinContinuationFrame
    }

    #[inline(always)]
    pub unsafe fn java_script_builtin_continuation_with_catch_frame(
        &self,
    ) -> *mut JavaScriptBuiltinContinuationWithCatchFrame {
        &raw const self.entry_frame as *mut JavaScriptBuiltinContinuationWithCatchFrame
    }

    #[inline(always)]
    pub unsafe fn internal_frame(&self) -> *mut InternalFrame { &raw const self.entry_frame as *mut InternalFrame }

    #[inline(always)]
    pub unsafe fn construct_frame(&self) -> *mut ConstructFrame { &raw const self.entry_frame as *mut ConstructFrame }

    #[inline(always)]
    pub unsafe fn fast_construct_frame(&self) -> *mut FastConstructFrame {
        &raw const self.entry_frame as *mut FastConstructFrame
    }

    #[inline(always)]
    pub unsafe fn builtin_frame(&self) -> *mut BuiltinFrame { &raw const self.entry_frame as *mut BuiltinFrame }

    #[inline(always)]
    pub unsafe fn builtin_exit_frame(&self) -> *mut BuiltinExitFrame {
        &raw const self.entry_frame as *mut BuiltinExitFrame
    }

    #[inline(always)]
    pub unsafe fn api_callback_exit_frame(&self) -> *mut ApiCallbackExitFrame {
        &raw const self.entry_frame as *mut ApiCallbackExitFrame
    }

    #[inline(always)]
    pub unsafe fn api_construct_exit_frame(&self) -> *mut ApiConstructExitFrame {
        &raw const self.entry_frame as *mut ApiConstructExitFrame
    }

    #[inline(always)]
    pub unsafe fn api_named_accessor_exit_frame(&self) -> *mut ApiNamedAccessorExitFrame {
        &raw const self.entry_frame as *mut ApiNamedAccessorExitFrame
    }

    #[inline(always)]
    pub unsafe fn api_indexed_accessor_exit_frame(&self) -> *mut ApiIndexedAccessorExitFrame {
        &raw const self.entry_frame as *mut ApiIndexedAccessorExitFrame
    }

    #[inline(always)]
    pub unsafe fn native_frame(&self) -> *mut NativeFrame { &raw const self.entry_frame as *mut NativeFrame }

    #[inline(always)]
    pub unsafe fn irregexp_frame(&self) -> *mut IrregexpFrame { &raw const self.entry_frame as *mut IrregexpFrame }

    #[inline(always)]
    pub unsafe fn wasm_frame(&self) -> *mut WasmFrame { &raw const self.entry_frame as *mut WasmFrame }

    #[inline(always)]
    pub unsafe fn wasm_to_js_frame(&self) -> *mut WasmToJsFrame { &raw const self.entry_frame as *mut WasmToJsFrame }

    #[inline(always)]
    pub unsafe fn js_to_wasm_frame(&self) -> *mut JsToWasmFrame { &raw const self.entry_frame as *mut JsToWasmFrame }

    #[inline(always)]
    pub unsafe fn wasm_jspi_frame(&self) -> *mut WasmJspiFrame { &raw const self.entry_frame as *mut WasmJspiFrame }

    #[inline(always)]
    pub unsafe fn wasm_debug_break_frame(&self) -> *mut WasmDebugBreakFrame {
        &raw const self.entry_frame as *mut WasmDebugBreakFrame
    }

    #[inline(always)]
    pub unsafe fn c_wasm_entry_frame(&self) -> *mut CWasmEntryFrame {
        &raw const self.entry_frame as *mut CWasmEntryFrame
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_entry_frame(&self) -> *mut WasmStackEntryFrame {
        &raw const self.entry_frame as *mut WasmStackEntryFrame
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_exit_frame(&self) -> *mut WasmStackExitFrame {
        &raw const self.entry_frame as *mut WasmStackExitFrame
    }

    #[inline(always)]
    pub unsafe fn wasm_exit_frame(&self) -> *mut WasmExitFrame { &raw const self.entry_frame as *mut WasmExitFrame }

    #[inline(always)]
    pub unsafe fn wasm_liftoff_setup_frame(&self) -> *mut WasmLiftoffSetupFrame {
        &raw const self.entry_frame as *mut WasmLiftoffSetupFrame
    }
}

impl StackFrameIteratorBase {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn wasm_stack(this: *const Self) -> *mut StackMemory { (*this).wasm_stack }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).frame.is_null() }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> *mut StackHandler { (*this).handler }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorBaseVtable {
    pub compute_stack_frame_type: unsafe fn(*const StackFrameIteratorBase, *mut StackFrameState) -> StackFrameType,
}

pub static STACK_FRAME_ITERATOR_BASE_VTABLE: rt::Const<(rt::VTable<StackFrameIteratorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackFrameIteratorBaseVtable { compute_stack_frame_type: |p0, p1| rt::pure_virtual() },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIterator {
    pub base: StackFrameIteratorBase,
}

/// Depending on the use case, users of the StackFrameIterator should either:
/// - Use the default constructor, which iterates the active stack and its
/// ancestors, but not the suspended stacks.
/// - Or use the constructor below to iterate the topmost stack only, and
/// iterate the {Isolate::wasm_stacks()} list on the side to visit all
/// inactive stacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstStackOnly {
    pub _empty: u8,
}

impl StackFrameIterator {
    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut StackFrame { (*this).base.frame }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorVtable {
    pub compute_stack_frame_type: unsafe fn(*const StackFrameIterator, *mut StackFrameState) -> StackFrameType,
}

pub static STACK_FRAME_ITERATOR_VTABLE: rt::Const<(rt::VTable<StackFrameIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackFrameIteratorVtable { compute_stack_frame_type: StackFrameIterator::compute_stack_frame_type },
    },));

/// A wrapper around StackFrameIterator that skips over all non-JS frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptStackFrameIterator {
    pub iterator: StackFrameIterator,
}

impl JavaScriptStackFrameIterator {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        StackFrameIterator::construct(&raw mut (*this).iterator, isolate);
        if !Self::done(this) {
            Self::advance(this);
        }
    }

    #[inline]
    pub unsafe fn construct_with_top(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        StackFrameIterator::construct_with_t(&raw mut (*this).iterator, isolate, top);
        if !Self::done(this) {
            Self::advance(this);
        }
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast(StackFrameIterator::frame(&raw const (*this).iterator))
    }

    #[inline]
    pub unsafe fn reframe(this: *mut Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast(StackFrameIterator::reframe(&raw mut (*this).iterator))
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { StackFrameIteratorBase::done(&raw const (*this).iterator.base) }
}

/// A wrapper around StackFrameIterator that skips over all non-debuggable
/// frames (i.e. it iterates over Wasm and debuggable JS frames).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggableStackFrameIterator {
    pub iterator: StackFrameIterator,
}

impl DebuggableStackFrameIterator {
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { StackFrameIteratorBase::done(&raw const (*this).iterator.base) }
}

/// Similar to StackFrameIterator, but can be created and used at any time and
/// any stack state. Currently, the only user is the profiler; if this ever
/// changes, find another name for this class.
/// IMPORTANT: Do not mark this class as V8_EXPORT_PRIVATE. The profiler creates
/// instances of this class from a signal handler. If we use V8_EXPORT_PRIVATE
/// "ld" inserts a symbol stub for the constructor call that may crash with
/// a stackoverflow when called from a signal handler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfiler {
    pub base: StackFrameIteratorBase,
    pub low_bound: usize,
    pub high_bound: usize,
    pub top_frame_type: StackFrameType,
    pub external_callback_scope: *mut ExternalCallbackScope,
    pub top_link_register: usize,
}

impl StackFrameIteratorForProfiler {
    #[inline]
    pub unsafe fn top_frame_type(this: *const Self) -> StackFrameType { (*this).top_frame_type }

    #[inline]
    pub unsafe fn is_valid_stack_address(this: *const Self, addr: usize) -> bool {
        (*this).low_bound <= addr && addr <= (*this).high_bound
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfilerVtable {
    pub compute_stack_frame_type:
        unsafe fn(*const StackFrameIteratorForProfiler, *mut StackFrameState) -> StackFrameType,
}

pub static STACK_FRAME_ITERATOR_FOR_PROFILER_VTABLE: rt::Const<(rt::VTable<StackFrameIteratorForProfilerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackFrameIteratorForProfilerVtable {
            compute_stack_frame_type: StackFrameIteratorForProfiler::compute_stack_frame_type,
        },
    },));

/// We cannot export 'StackFrameIteratorForProfiler' for cctests since the
/// linker inserted symbol stub may cause a stack overflow
/// (https://crbug.com/1449195).
/// We subclass it and export the subclass instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfilerForTesting {
    pub base: StackFrameIteratorForProfiler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfilerForTestingVtable {
    pub compute_stack_frame_type:
        unsafe fn(*const StackFrameIteratorForProfilerForTesting, *mut StackFrameState) -> StackFrameType,
}

pub static STACK_FRAME_ITERATOR_FOR_PROFILER_FOR_TESTING_VTABLE: rt::Const<(
    rt::VTable<StackFrameIteratorForProfilerForTestingVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackFrameIteratorForProfilerForTestingVtable {
        compute_stack_frame_type: |p0, p1| unsafe {
            StackFrameIteratorForProfiler::compute_stack_frame_type(p0 as *const StackFrameIteratorForProfiler, p1)
        },
    },
},));

// Frame layout helper classes. Used by the deoptimizer and instruction
// selector.
// -------------------------------------------------------------------------

/// How to calculate the frame layout information. Precise, when all information
/// is available during deoptimization. Conservative, when an overapproximation
/// is fine.
/// TODO(jgruber): Investigate whether the conservative kind can be removed. It
/// seems possible: 1. is_topmost should be known through the outer_state chain
/// of FrameStateDescriptor; 2. the deopt_kind may be a property of the bailout
/// id; 3. for continuation_mode, we only care whether it is a mode with catch,
/// and that is likewise known at compile-time.
/// There is nothing specific blocking this, the investigation just requires time
/// and it is not that important to get the exact frame height at compile-time.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameInfoKind {
    Precise,
    Conservative,
}

/// Used by the deoptimizer. Corresponds to frame kinds:
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinContinuationMode {
    /// BuiltinContinuationFrame
    STUB,
    /// JavaScriptBuiltinContinuationFrame
    JAVASCRIPT,
    /// JavaScriptBuiltinContinuationWithCatchFrame
    JAVASCRIPT_WITH_CATCH,
    /// JavaScriptBuiltinContinuationWithCatchFrame
    JAVASCRIPT_HANDLE_EXCEPTION,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedFrameInfo {
    pub register_stack_slot_count: u32,
    pub frame_size_in_bytes_without_fixed: u32,
    pub frame_size_in_bytes: u32,
}

impl UnoptimizedFrameInfo {
    #[inline]
    pub unsafe fn precise(
        parameters_count_with_receiver: i32,
        translation_height: i32,
        is_topmost: bool,
        pad_arguments: bool,
    ) -> Self {
        rt::local!(
            v = Self::construct(
                parameters_count_with_receiver,
                translation_height,
                is_topmost,
                pad_arguments,
                FrameInfoKind::Precise
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn conservative(parameters_count_with_receiver: i32, locals_count: i32) -> Self {
        rt::local!(
            v = Self::construct(parameters_count_with_receiver, locals_count, false, true, FrameInfoKind::Conservative)
        );
        *v
    }

    #[inline]
    pub unsafe fn register_stack_slot_count(self) -> u32 { self.register_stack_slot_count }

    #[inline]
    pub unsafe fn frame_size_in_bytes_without_fixed(self) -> u32 { self.frame_size_in_bytes_without_fixed }

    #[inline]
    pub unsafe fn frame_size_in_bytes(self) -> u32 { self.frame_size_in_bytes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructStubFrameInfo {
    pub frame_size_in_bytes_without_fixed: u32,
    pub frame_size_in_bytes: u32,
}

impl ConstructStubFrameInfo {
    #[inline]
    pub unsafe fn precise(translation_height: i32, is_topmost: bool) -> Self {
        rt::local!(v = Self::construct(translation_height, is_topmost, FrameInfoKind::Precise));
        *v
    }

    #[inline]
    pub unsafe fn conservative(parameters_count: i32) -> Self {
        rt::local!(v = Self::construct(parameters_count, false, FrameInfoKind::Conservative));
        *v
    }

    #[inline]
    pub unsafe fn frame_size_in_bytes_without_fixed(self) -> u32 { self.frame_size_in_bytes_without_fixed }

    #[inline]
    pub unsafe fn frame_size_in_bytes(self) -> u32 { self.frame_size_in_bytes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructStubFrameInfo {
    pub frame_size_in_bytes_without_fixed: u32,
    pub frame_size_in_bytes: u32,
}

impl FastConstructStubFrameInfo {
    #[inline]
    pub unsafe fn precise(is_topmost: bool) -> Self {
        rt::local!(v = Self::construct(is_topmost));
        *v
    }

    #[inline]
    pub unsafe fn conservative() -> Self {
        // Assume it is the top most frame when conservative.
        rt::local!(v = Self::construct(true));
        *v
    }

    #[inline]
    pub unsafe fn frame_size_in_bytes_without_fixed(self) -> u32 { self.frame_size_in_bytes_without_fixed }

    #[inline]
    pub unsafe fn frame_size_in_bytes(self) -> u32 { self.frame_size_in_bytes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrameInfo {
    pub frame_has_result_stack_slot: bool,
    pub translated_stack_parameter_count: u32,
    pub stack_parameter_count: u32,
    pub frame_size_in_bytes: u32,
    pub frame_size_in_bytes_above_fp: u32,
}

impl BuiltinContinuationFrameInfo {
    #[inline]
    pub unsafe fn precise(
        translation_height: i32,
        continuation_descriptor: *const CallInterfaceDescriptor,
        register_config: *const RegisterConfiguration,
        is_topmost: bool,
        deopt_kind: DeoptimizeKind,
        continuation_mode: BuiltinContinuationMode,
    ) -> Self {
        rt::local!(
            v = Self::construct(
                translation_height,
                continuation_descriptor,
                register_config,
                is_topmost,
                deopt_kind,
                continuation_mode,
                FrameInfoKind::Precise
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn conservative(
        parameters_count: i32,
        continuation_descriptor: *const CallInterfaceDescriptor,
        register_config: *const RegisterConfiguration,
    ) -> Self {
        // It doesn't matter what we pass as is_topmost, deopt_kind and
        // continuation_mode; these values are ignored in conservative mode.
        rt::local!(
            v = Self::construct(
                parameters_count,
                continuation_descriptor,
                register_config,
                false,
                DeoptimizeKind::Eager,
                BuiltinContinuationMode::STUB,
                FrameInfoKind::Conservative
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn frame_has_result_stack_slot(this: *const Self) -> bool { (*this).frame_has_result_stack_slot }

    #[inline]
    pub unsafe fn translated_stack_parameter_count(this: *const Self) -> u32 {
        (*this).translated_stack_parameter_count
    }

    #[inline]
    pub unsafe fn stack_parameter_count(this: *const Self) -> u32 { (*this).stack_parameter_count }

    #[inline]
    pub unsafe fn frame_size_in_bytes(this: *const Self) -> u32 { (*this).frame_size_in_bytes }

    #[inline]
    pub unsafe fn frame_size_in_bytes_above_fp(this: *const Self) -> u32 { (*this).frame_size_in_bytes_above_fp }
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerToCodeCache {
    pub isolate: *mut Isolate,
    pub cache: [InnerPointerToCodeCacheEntry; InnerPointerToCodeCache::INNER_POINTER_TO_CODE_CACHE_SIZE as usize],
}

impl InnerPointerToCodeCache {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::destroy_array(
            &raw mut (*this).cache as *mut InnerPointerToCodeCacheEntry,
            rt::len(&raw const (*this).cache),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerToCodeCacheEntry {
    pub inner_pointer: usize,
    /// TODO(jkummerow): The std::optional needs 8 bytes to store presence of
    /// the value; we could just use Smi::zero() as sentinel instead.
    pub code: optional<Tagged<GcSafeCode>>,
    pub safepoint_kind: InnerPointerToCodeCacheEntryKind,
    pub safepoint_entry: SafepointEntry,
}

impl InnerPointerToCodeCacheEntry {
    #[inline(always)]
    pub unsafe fn maglev_safepoint_entry(&self) -> *mut MaglevSafepointEntry {
        &raw const self.safepoint_entry as *mut MaglevSafepointEntry
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InnerPointerToCodeCacheEntryKind {
    Safepoint,
    MaglevSafepoint,
}

impl InnerPointerToCodeCacheEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            inner_pointer: NULL_ADDRESS,
            code: optional::<Tagged<GcSafeCode>>::new(),
            safepoint_kind: InnerPointerToCodeCacheEntryKind::Safepoint,
            safepoint_entry: SafepointEntry::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if matches!((*this).safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
            SafepointEntry::destroy(&raw mut (*this).safepoint_entry);
        }
    }

    #[inline]
    pub unsafe fn safepoint_is_initialized(this: *const Self) -> bool {
        if matches!((*this).safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
            (*this).safepoint_entry.base.is_initialized()
        } else {
            (*(*this).maglev_safepoint_entry()).base.is_initialized()
        }
    }

    #[inline]
    pub unsafe fn to_safepoint(this: *mut Self) {
        if matches!((*this).safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
            return;
        }
        rt::new_at(&raw mut (*this).safepoint_entry, SafepointEntry::new());
        (*this).safepoint_kind = InnerPointerToCodeCacheEntryKind::Safepoint;
    }

    #[inline]
    pub unsafe fn to_maglev_safepoint(this: *mut Self) {
        if matches!((*this).safepoint_kind, InnerPointerToCodeCacheEntryKind::MaglevSafepoint) {
            return;
        }
        SafepointEntry::destroy(&raw mut (*this).safepoint_entry);
        rt::new_at((*this).maglev_safepoint_entry(), MaglevSafepointEntry::new());
        (*this).safepoint_kind = InnerPointerToCodeCacheEntryKind::MaglevSafepoint;
    }

    #[inline]
    pub unsafe fn reset_safepoint(this: *mut Self) {
        if matches!((*this).safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
            SafepointEntryBase::reset(&raw mut (*this).safepoint_entry.base);
        } else {
            SafepointEntryBase::reset((*this).maglev_safepoint_entry() as *mut SafepointEntryBase);
        }
    }
}

impl rt::Destroy for InnerPointerToCodeCacheEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut InnerPointerToCodeCacheEntry) { InnerPointerToCodeCacheEntry::destroy(this) }
}

impl InnerPointerToCodeCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        rt::construct_array(
            &raw mut (*this).cache as *mut InnerPointerToCodeCacheEntry,
            rt::len(&raw const (*this).cache),
            |e_1| *e_1 = InnerPointerToCodeCacheEntry::new(),
        );
    }

    #[inline]
    pub unsafe fn flush(this: *mut Self) {
        for slot in rt::each_in(&raw mut (*this).cache) {
            if matches!((*slot).safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
                SafepointEntry::release_data(&raw mut (*slot).safepoint_entry);
                SafepointEntryBase::reset(&raw mut (*slot).safepoint_entry.base);
            } else {
                SafepointEntryBase::reset((*slot).maglev_safepoint_entry() as *mut SafepointEntryBase);
            }
            (*slot).inner_pointer = NULL_ADDRESS;
        }
    }

    #[inline]
    pub unsafe fn cache(this: *mut Self, index: i32) -> *mut InnerPointerToCodeCacheEntry {
        (&raw mut (*this).cache as *mut InnerPointerToCodeCacheEntry).offset(index as isize)
    }

    pub const INNER_POINTER_TO_CODE_CACHE_SIZE: i32 = 1024;
}

impl StackHandler {
    /// Get the address of this stack handler.
    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { this as *mut Self as usize }

    /// Get the next stack handler in the chain.
    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self {
        let offset = StackHandlerConstants::NEXT_OFFSET;
        Self::from_address(*memory::<usize>(Self::address(this) + offset as usize))
    }

    /// Get the next stack handler, as an Address. This is safe to use even
    /// when the next handler is null.
    #[inline]
    pub unsafe fn next_address(this: *const Self) -> usize {
        *memory::<usize>(Self::address(this) + StackHandlerConstants::NEXT_OFFSET as usize)
    }

    /// Conversion support.
    #[inline]
    pub unsafe fn from_address(address: usize) -> *mut Self { address as *mut Self }
}

impl StackFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self {
            vptr: &raw const STACK_FRAME_VTABLE.0.0.slots as *const rt::Table,
            iterator: iterator,
            isolate: std::ptr::null_mut::<Isolate>(),
            state: rt::room!(StackFrameState),
        };
        this.isolate = StackFrameIteratorBase::isolate(this.iterator);
        this.state = StackFrameState::new();
        this
    }

    /// Get the top handler from the current stack iterator.
    #[inline]
    pub unsafe fn top_handler(this: *const Self) -> *mut StackHandler {
        StackFrameIteratorBase::handler((*this).iterator)
    }

    #[inline]
    pub unsafe fn pc(this: *const Self) -> usize { Self::read_pc(Self::pc_address(this)) }

    /// Skip authentication of the PC, when using CFI. Used in the profiler, where
    /// in certain corner-cases we do not use an address on the stack, which would
    /// be signed, as the PC of the frame.
    #[inline]
    pub unsafe fn unauthenticated_pc(this: *const Self) -> usize {
        Self::unauthenticated_pc_with_pc_address(Self::pc_address(this))
    }

    #[inline]
    pub unsafe fn unauthenticated_pc_with_pc_address(pc_address: *mut usize) -> usize { *pc_address }

    /// Conditionally calls either pc() or unauthenticated_pc() based on whether
    /// this is fast C call stack frame.
    #[inline]
    pub unsafe fn maybe_unauthenticated_pc(this: *const Self) -> usize {
        if !Self::in_fast_c_call(this) && !Self::is_profiler_entry_frame(this) && !Self::is_stack_exit_frame(this) {
            // Here the pc_address() is on the stack and properly authenticated.
            Self::pc(this)
        } else {
            // For fast C calls pc_address() points into IsolateData and the pc in there
            // is unauthenticated. For the profiler, the pc_address of the first visited
            // frame is also not written by a call instruction.
            // For wasm stacks, the exit frame's pc is stored in the jump buffer
            // unsigned.
            Self::unauthenticated_pc_with_pc_address(Self::pc_address(this))
        }
    }

    #[inline]
    pub unsafe fn read_pc(pc_address: *mut usize) -> usize {
        PointerAuthentication::authenticate_pc(pc_address, SYSTEM_POINTER_SIZE as u32)
    }

    /// Resolves pc_address through the resolution address function if one is set.
    #[inline]
    pub unsafe fn resolve_return_address_location(pc_address: *mut usize) -> *mut usize {
        if (*RETURN_ADDRESS_LOCATION_RESOLVER.p()).is_none() {
            pc_address
        } else {
            rt::known(*RETURN_ADDRESS_LOCATION_RESOLVER.p())(pc_address as usize) as *mut usize
        }
    }
}

impl TypedFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.base.base.vptr = &raw const TYPED_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CommonFrameWithJSLinkage {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.base.base.vptr = &raw const COMMON_FRAME_WITH_JS_LINKAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl TypedFrameWithJSLinkage {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const TYPED_FRAME_WITH_JS_LINKAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl NativeFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const NATIVE_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl EntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const ENTRY_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ConstructEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: EntryFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const CONSTRUCT_ENTRY_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BuiltinExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const BUILTIN_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn receiver_slot_object(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(BuiltinExitFrameConstants::RECEIVER_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn argc_slot_object(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(BuiltinExitFrameConstants::ARGC_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn target_slot_object(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(BuiltinExitFrameConstants::TARGET_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn new_target_slot_object(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(BuiltinExitFrameConstants::NEW_TARGET_OFFSET as usize),
        ))
    }
}

impl ApiCallbackExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const API_CALLBACK_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::CONTEXT_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn target_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::TARGET_OFFSET as usize),
        )
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::RECEIVER_OFFSET as usize),
        ))
    }

    /// ApiCallbackExitFrame might contain either FunctionTemplateInfo or
    /// JSFunction in the function slot.
    #[inline]
    pub unsafe fn target(this: *const Self) -> TaggedHeapObject {
        let function = Self::target_slot(this).deref();
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(function)
    }

    #[inline]
    pub unsafe fn set_target(this: *const Self, function: TaggedHeapObject) {
        Self::target_slot(this).store(TaggedObject::from_tagged_impl(function.base));
    }

    #[inline]
    pub unsafe fn compute_parameters_count(this: *const Self) -> u32 {
        let argc = *memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::FCI_ARGC_OFFSET as usize),
        ) as i32;
        argc as u32
    }

    #[inline]
    pub unsafe fn get_parameter(this: *const Self, i: i32) -> TaggedObject {
        let offset =
            ApiCallbackExitFrameConstants::FIRST_JS_ARGUMENT_OFFSET.wrapping_add(i.wrapping_mul(SYSTEM_POINTER_SIZE));
        TaggedObject::with_o(*memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize)))
    }
}

impl ApiConstructExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ApiCallbackExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const API_CONSTRUCT_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_target_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiConstructExitFrameConstants::FCI_NEW_TARGET_OFFSET as usize),
        )
    }
}

impl ApiAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const API_ACCESSOR_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn property_key_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiAccessorExitFrameConstants::PROPERTY_KEY_OFFSET as usize),
        )
    }

    #[inline]
    pub unsafe fn holder_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiAccessorExitFrameConstants::HOLDER_OFFSET as usize),
        )
    }

    #[inline]
    pub unsafe fn holder(this: *const Self) -> TaggedObject { Self::holder_slot(this).deref() }
}

impl ApiNamedAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ApiAccessorExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const API_NAMED_ACCESSOR_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn property_name(this: *const Self) -> Tagged<Name> {
        cast::<TaggedObject, Tagged<Name>, Name, Object>(
            ApiAccessorExitFrame::property_key_slot(this as *const ApiAccessorExitFrame).deref(),
        )
    }
}

impl ApiIndexedAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ApiAccessorExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const API_INDEXED_ACCESSOR_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CommonFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: StackFrame::new(iterator) };
        this.base.vptr = &raw const COMMON_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Access the expressions in the stack frame including locals.
    #[inline]
    pub unsafe fn get_expression(this: *const Self, index: i32) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(((**(this as *const *const CommonFrameVtable)).get_expression_address)(
            this, index,
        )))
    }

    #[inline]
    pub unsafe fn set_expression(this: *mut Self, index: i32, value: TaggedObject) {
        *memory::<usize>(((**(this as *const *const CommonFrameVtable)).get_expression_address)(this, index)) =
            value.base.ptr();
    }

    /// Accessors.
    #[inline]
    pub unsafe fn caller_fp(this: *const Self) -> usize {
        *memory::<usize>(StackFrame::fp(this as *const StackFrame) + CommonFrameConstants::CALLER_FP_OFFSET as usize)
    }

    #[inline]
    pub unsafe fn caller_pc(this: *const Self) -> usize {
        StackFrame::read_pc(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize)
                as *mut usize,
        )
    }
}

impl CommonFrameWithJSLinkage {
    /// Determines if the standard frame for the given frame pointer is a
    /// construct frame.
    #[inline]
    pub unsafe fn is_construct_frame(fp: usize) -> bool {
        let frame_type = *memory::<isize>(fp.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET as usize));
        frame_type == StackFrame::type_to_marker(StackFrame::CONSTRUCT) as isize
            || frame_type == StackFrame::type_to_marker(StackFrame::FAST_CONSTRUCT) as isize
    }
}

impl JavaScriptFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const JAVA_SCRIPT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CommonFrameWithJSLinkage {
    #[inline]
    pub unsafe fn get_parameter_slot(this: *const Self, index: i32) -> usize {
        let parameter_offset = index.wrapping_add(1).wrapping_mul(SYSTEM_POINTER_SIZE);
        StackFrame::caller_sp(this as *const StackFrame).wrapping_add(parameter_offset as usize)
    }

    #[inline]
    pub unsafe fn get_actual_argument_count(this: *const Self) -> u32 { 0 }
}

impl JavaScriptFrame {
    #[inline]
    pub unsafe fn function_slot_object(this: *const Self) -> TaggedObject {
        let offset = StandardFrameConstants::FUNCTION_OFFSET;
        TaggedObject::with_o(*memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize)))
    }
}

impl TurbofanStubWithContextFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.base.base.vptr = &raw const TURBOFAN_STUB_WITH_CONTEXT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl StubFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const STUB_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl OptimizedJSFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: JavaScriptFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const OPTIMIZED_JS_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl UnoptimizedJSFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: JavaScriptFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const UNOPTIMIZED_JS_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl InterpretedFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: UnoptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const INTERPRETED_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BaselineFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: UnoptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const BASELINE_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MaglevFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: OptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const MAGLEV_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl TurbofanJSFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: OptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const TURBOFAN_JS_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BuiltinFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const BUILTIN_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WASM_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: WasmFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WASM_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmDebugBreakFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const WASM_DEBUG_BREAK_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmToJsFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: WasmFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WASM_TO_JS_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JsToWasmFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: StubFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const JS_TO_WASM_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmJspiFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WASM_JSPI_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmStackEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const WASM_STACK_ENTRY_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmStackExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const WASM_STACK_EXIT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CWasmEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: StubFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const C_WASM_ENTRY_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmLiftoffSetupFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const WASM_LIFTOFF_SETUP_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl InternalFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const INTERNAL_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ConstructFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const CONSTRUCT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl FastConstructFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const FAST_CONSTRUCT_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BuiltinContinuationFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const BUILTIN_CONTINUATION_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JavaScriptBuiltinContinuationFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const JAVA_SCRIPT_BUILTIN_CONTINUATION_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JavaScriptBuiltinContinuationWithCatchFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: JavaScriptBuiltinContinuationFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const JAVA_SCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IrregexpFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const IRREGEXP_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl DebuggableStackFrameIterator {
    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut CommonFrame {
        let frame = StackFrameIterator::frame(&raw const (*this).iterator);
        frame as *mut CommonFrame
    }

    #[inline]
    pub unsafe fn reframe(this: *mut Self) -> *mut CommonFrame {
        StackFrameIterator::reframe(&raw mut (*this).iterator);
        Self::frame(this)
    }

    #[inline]
    pub unsafe fn is_javascript(this: *const Self) -> bool {
        StackFrame::is_javascript(Self::frame(this) as *const StackFrame)
    }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool { StackFrame::is_wasm(Self::frame(this) as *const StackFrame) }

    #[inline]
    pub unsafe fn javascript_frame(this: *const Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast(Self::frame(this) as *mut StackFrame)
    }
}

impl StackFrameIteratorForProfiler {
    #[inline]
    pub unsafe fn is_valid_frame_type(type_: StackFrameType) -> bool {
        // V8_ENABLE_DRUMBRAKE
        // V8_ENABLE_WEBASSEMBLY
        StackFrame::is_java_script(type_)
            || type_ == StackFrame::EXIT
            || type_ == StackFrame::BUILTIN_EXIT
            || type_ == StackFrame::API_NAMED_ACCESSOR_EXIT
            || type_ == StackFrame::API_CALLBACK_EXIT
            || type_ == StackFrame::WASM
            || type_ == StackFrame::WASM_TO_JS
            || type_ == StackFrame::JS_TO_WASM
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut StackFrame { (*this).base.frame }
}

const _: () = assert!(CommonFrameConstants::CP_SLOT_SIZE == Internals::FRAME_CP_SLOT_COUNT * SYSTEM_POINTER_SIZE);

const _: () = assert!(Internals::FRAME_TYPE_API_CONSTRUCT_EXIT == StackFrame::API_CONSTRUCT_EXIT as i32);

const _: () = assert!(Internals::FRAME_TYPE_API_NAMED_ACCESSOR_EXIT == StackFrame::API_NAMED_ACCESSOR_EXIT as i32);

pub static RETURN_ADDRESS_LOCATION_RESOLVER: rt::Global<Option<unsafe fn(usize) -> usize>> = rt::Global::new(None);

pub unsafe fn address_of(handler: *const StackHandler) -> usize {
    let raw = StackHandler::address(handler);
    raw
}

pub unsafe fn is_wasm_to_js_wrapper_csa(pc: usize) -> bool {
    // The WasmToJsWrapper can also be called from the embedded data directly.
    let builtin_size =
        EmbeddedData::instruction_size_of(&EmbeddedData::from_blob(), builtin::WasmToJsWrapperCSA) as usize;
    let wrapper_addr = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperCSA);
    if pc >= wrapper_addr && pc < wrapper_addr.wrapping_add(builtin_size) {
        return true;
    }
    false
}

/// Iterator that supports traversing the stack handlers of a
/// particular frame. Needs to know the top of the handler chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandlerIterator {
    pub limit: usize,
    pub handler: *mut StackHandler,
}

impl StackHandlerIterator {
    #[inline]
    pub unsafe fn new(frame: *const StackFrame, handler: *mut StackHandler) -> Self {
        let mut this = Self { limit: StackFrame::fp(frame), handler };
        // Make sure the handler has already been unwound to this frame. With stack
        // switching this is not equivalent to the inequality below, because the
        // frame and the handler could be in different stacks.
        // For CWasmEntry frames, the handler was registered by the last C++
        // frame (Execution::call_wasm), so even though its address is already
        // beyond the limit, we know we always want to unwind one handler.
        if StackFrame::is_c_wasm_entry(frame) {
            this.handler = StackHandler::next(this.handler);
        }
        this
    }

    #[inline]
    pub unsafe fn handler(self) -> *mut StackHandler { self.handler }

    #[inline]
    pub unsafe fn done(this: *mut Self) -> bool {
        (*this).handler.is_null() || address_of((*this).handler) > (*this).limit
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) { (*this).handler = StackHandler::next((*this).handler); }
}

impl StackFrameIteratorBase {
    // -------------------------------------------------------------------------

    /// An iterator that iterates over a given thread's stack.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const STACK_FRAME_ITERATOR_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).frame = std::ptr::null_mut::<StackFrame>();
        (*this).handler = std::ptr::null_mut::<StackHandler>();
        (*this).first_stack_only = false;
        (*this).wasm_stack = IsolateData::active_stack(Isolate::isolate_data_mut(isolate));
    }
}

impl StackFrameIterator {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Self::construct_with_t(this, isolate, Isolate::thread_local_top(isolate));
    }

    pub unsafe fn construct_with_t(this: *mut Self, isolate: *mut Isolate, t: *mut ThreadLocalTop) {
        StackFrameIteratorBase::construct(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const STACK_FRAME_ITERATOR_VTABLE.0.0.slots as *const rt::Table;
        Self::reset(this, t);
    }

    pub unsafe fn construct_with_t_and_first_stack_only(
        this: *mut Self,
        isolate: *mut Isolate,
        t: *mut ThreadLocalTop,
        p3: FirstStackOnly,
    ) {
        StackFrameIteratorBase::construct(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const STACK_FRAME_ITERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.first_stack_only = true;
        Self::reset(this, t);
    }

    pub unsafe fn construct_with_stack(this: *mut Self, isolate: *mut Isolate, stack: *mut StackMemory) {
        StackFrameIteratorBase::construct(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const STACK_FRAME_ITERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.first_stack_only = true;
        Self::reset_with_stack(this, Isolate::thread_local_top(isolate), stack);
    }

    pub unsafe fn advance(this: *mut Self) {
        // Compute the state of the calling frame before restoring
        // callee-saved registers and unwinding handlers. This allows the
        // frame code that computes the caller state to access the top
        // handler and the value of any callee-saved register if needed.
        let mut state = StackFrameState::new();
        let mut type_: StackFrameType = 0;
        state.iteration_depth = StackFrame::iteration_depth((*this).base.frame).wrapping_add(1);
        if ((((**((*this).base.frame as *const *const StackFrameVtable)).type_)((*this).base.frame)
            == StackFrame::WASM_JSPI
            && *memory::<usize>(StackFrame::fp((*this).base.frame) + CommonFrameConstants::CALLER_FP_OFFSET as usize)
                == NULL_ADDRESS)
            || ((**((*this).base.frame as *const *const StackFrameVtable)).type_)((*this).base.frame)
                == StackFrame::WASM_STACK_ENTRY)
            && !(*this).base.first_stack_only
        {
            // Handle stack switches here.
            // For JSPI, both the parent stack exit frame and child stack entry frame
            // have type WASM_JSPI. We only want to process the child frame here, so
            // filter it based on the caller FP.
            (*this).base.wasm_stack =
                (*StackMemory::jmpbuf(StackFrameIteratorBase::wasm_stack(this as *const StackFrameIteratorBase)))
                    .parent;
            check_not_null!((*this).base.wasm_stack, c"(wasm_stack_) != nullptr");
            let _cmp =
                cmp_eq_impl_stack_state((*StackMemory::jmpbuf((*this).base.wasm_stack)).state, StackState::Inactive);
            rt::check!(_cmp, v8_fatal, c"wasm_stack_->jmpbuf()->state == wasm::JumpBuffer::Inactive");
            WasmJspiFrame::get_state_for_jump_buffer(StackMemory::jmpbuf((*this).base.wasm_stack), &raw mut state);
            type_ = StackFrame::marker_to_type(*memory::<isize>(
                (*StackMemory::jmpbuf((*this).base.wasm_stack))
                    .fp
                    .wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
            ));
            StackFrameIteratorBase::set_new_frame_with_state(
                this as *mut StackFrameIteratorBase,
                type_,
                &raw mut state,
            );
            return;
        }
        type_ = ((**((*this).base.frame as *const *const StackFrameVtable)).get_caller_state)(
            (*this).base.frame,
            &raw mut state,
        );
        // {StackHandlerIterator} assumes that frame pointers strictly go from lower
        // to higher addresses as we iterate the stack. This breaks with
        // stack-switching, so only unwind the stack handlers for frames that are
        // known to use them.
        if ((**((*this).base.frame as *const *const StackFrameVtable)).type_)((*this).base.frame) == StackFrame::ENTRY
            || ((**((*this).base.frame as *const *const StackFrameVtable)).type_)((*this).base.frame)
                == StackFrame::CONSTRUCT_ENTRY
            || ((**((*this).base.frame as *const *const StackFrameVtable)).type_)((*this).base.frame)
                == StackFrame::C_WASM_ENTRY
        {
            let mut it = StackHandlerIterator::new((*this).base.frame, (*this).base.handler);
            while !StackHandlerIterator::done(&raw mut it) {
                StackHandlerIterator::advance(&raw mut it);
            }
            (*this).base.handler = it.handler();
        }
        // Advance to the calling frame.
        StackFrameIteratorBase::set_new_frame_with_state(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        // When we're done iterating over the stack frames, the handler
        // chain must have been completely unwound. Except if we are only iterating
        // the first stack of the chain for wasm stack-switching.
    }

    pub unsafe fn reframe(this: *mut Self) -> *mut StackFrame {
        let mut state = (*(*this).base.frame).state;
        let type_: StackFrameType = Self::compute_stack_frame_type(this, &raw mut state);
        StackFrameIteratorBase::set_new_frame_with_state(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        Self::frame(this)
    }
}

pub unsafe fn get_state_for_fast_c_call_caller_fp(
    frame_iter: *const StackFrameIteratorBase,
    fp: usize,
    pc_address: usize,
    state: *mut StackFrameState,
) -> StackFrameType {
    // 'Fast C calls' are a special type of C call where we call directly from
    // JS to C without an exit frame in between. The CEntryStub is responsible
    // for setting Isolate::c_entry_fp, meaning that it won't be set for fast C
    // calls. To keep the stack iterable, we store the FP and PC of the caller
    // of the fast C call on the isolate.
    // We start iterating the stack from this topmost JS frame.
    (*state).fp = fp;
    (*state).sp = NULL_ADDRESS;
    (*state).pc_address = pc_address as *mut usize;
    (*state).callee_pc = NULL_ADDRESS;
    (*state).constant_pool_address = std::ptr::null_mut::<usize>();
    ((**(frame_iter as *const *const StackFrameIteratorBaseVtable)).compute_stack_frame_type)(frame_iter, state)
}

impl StackFrameIterator {
    /// Go back to the first frame.
    pub unsafe fn reset(this: *mut Self, top: *mut ThreadLocalTop) {
        let mut state = StackFrameState::new();
        let fast_c_call_caller_fp = IsolateData::fast_c_call_caller_fp(Isolate::isolate_data_mut((*this).base.isolate));
        let type_: StackFrameType = if fast_c_call_caller_fp != NULL_ADDRESS {
            let caller_pc_address =
                IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data_mut((*this).base.isolate));
            get_state_for_fast_c_call_caller_fp(
                this as *const StackFrameIteratorBase,
                fast_c_call_caller_fp,
                caller_pc_address,
                &raw mut state,
            )
        } else {
            ExitFrame::get_state_for_frame_pointer(Isolate::c_entry_fp(top), &raw mut state)
        };
        (*this).base.wasm_stack = IsolateData::active_stack(Isolate::isolate_data_mut((*this).base.isolate));
        (*this).base.handler = StackHandler::from_address(Isolate::handler(top));
        StackFrameIteratorBase::set_new_frame_with_state(this as *mut StackFrameIteratorBase, type_, &raw mut state);
    }

    /// Go to the first frame of this stack.
    pub unsafe fn reset_with_stack(this: *mut Self, top: *mut ThreadLocalTop, stack: *mut StackMemory) {
        if !StackMemory::has_frames(stack) {
            // The stack has not been started yet or has already retired.
            return;
        }
        let mut state = StackFrameState::new();
        WasmJspiFrame::get_state_for_jump_buffer(StackMemory::jmpbuf(stack), &raw mut state);
        (*this).base.handler = StackHandler::from_address(Isolate::handler(top));
        (*this).base.wasm_stack = stack;
        let type_ = StackFrame::marker_to_type(*memory::<isize>(
            (*StackMemory::jmpbuf((*this).base.wasm_stack))
                .fp
                .wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
        ));
        StackFrameIteratorBase::set_new_frame_with_state(this as *mut StackFrameIteratorBase, type_, &raw mut state);
    }
}

impl StackFrameIteratorBase {
    /// Update the current frame to the given state.
    pub unsafe fn set_new_frame_with_state(this: *mut Self, type_: StackFrameType, state: *mut StackFrameState) {
        Self::set_new_frame(this, type_);
        if !(*this).frame.is_null() {
            (*(*this).frame).state = *state;
        }
    }

    /// A helper function, can set the frame to nullptr.
    pub unsafe fn set_new_frame(this: *mut Self, type_: StackFrameType) {
        match type_ {
            StackFrame::ENTRY => {
                (*this).frame = rt::new_at(&raw mut (*this).entry_frame, EntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::CONSTRUCT_ENTRY => {
                (*this).frame =
                    rt::new_at((*this).construct_entry_frame(), ConstructEntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::EXIT => {
                (*this).frame = rt::new_at((*this).exit_frame(), ExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::INTERPRETED => {
                (*this).frame = rt::new_at((*this).interpreted_frame(), InterpretedFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::BASELINE => {
                (*this).frame = rt::new_at((*this).baseline_frame(), BaselineFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::MAGLEV => {
                (*this).frame = rt::new_at((*this).maglev_frame(), MaglevFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::TURBOFAN_JS => {
                (*this).frame = rt::new_at((*this).turbofan_js_frame(), TurbofanJSFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::STUB => {
                (*this).frame = rt::new_at((*this).stub_frame(), StubFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::TURBOFAN_STUB_WITH_CONTEXT => {
                (*this).frame =
                    rt::new_at((*this).turbofan_stub_with_context_frame(), TurbofanStubWithContextFrame::new(this))
                        as *mut StackFrame;
                return;
            }
            StackFrame::BUILTIN_CONTINUATION => {
                (*this).frame = rt::new_at((*this).builtin_continuation_frame(), BuiltinContinuationFrame::new(this))
                    as *mut StackFrame;
                return;
            }
            StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION => {
                (*this).frame = rt::new_at(
                    (*this).java_script_builtin_continuation_frame(),
                    JavaScriptBuiltinContinuationFrame::new(this),
                ) as *mut StackFrame;
                return;
            }
            StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
                (*this).frame = rt::new_at(
                    (*this).java_script_builtin_continuation_with_catch_frame(),
                    JavaScriptBuiltinContinuationWithCatchFrame::new(this),
                ) as *mut StackFrame;
                return;
            }
            StackFrame::INTERNAL => {
                (*this).frame = rt::new_at((*this).internal_frame(), InternalFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::CONSTRUCT => {
                (*this).frame = rt::new_at((*this).construct_frame(), ConstructFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::FAST_CONSTRUCT => {
                (*this).frame =
                    rt::new_at((*this).fast_construct_frame(), FastConstructFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::BUILTIN => {
                (*this).frame = rt::new_at((*this).builtin_frame(), BuiltinFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::BUILTIN_EXIT => {
                (*this).frame =
                    rt::new_at((*this).builtin_exit_frame(), BuiltinExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::API_CALLBACK_EXIT => {
                (*this).frame =
                    rt::new_at((*this).api_callback_exit_frame(), ApiCallbackExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::API_CONSTRUCT_EXIT => {
                (*this).frame =
                    rt::new_at((*this).api_construct_exit_frame(), ApiConstructExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::API_NAMED_ACCESSOR_EXIT => {
                (*this).frame =
                    rt::new_at((*this).api_named_accessor_exit_frame(), ApiNamedAccessorExitFrame::new(this))
                        as *mut StackFrame;
                return;
            }
            StackFrame::API_INDEXED_ACCESSOR_EXIT => {
                (*this).frame =
                    rt::new_at((*this).api_indexed_accessor_exit_frame(), ApiIndexedAccessorExitFrame::new(this))
                        as *mut StackFrame;
                return;
            }
            StackFrame::NATIVE => {
                (*this).frame = rt::new_at((*this).native_frame(), NativeFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::IRREGEXP => {
                (*this).frame = rt::new_at((*this).irregexp_frame(), IrregexpFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM => {
                (*this).frame = rt::new_at((*this).wasm_frame(), WasmFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_TO_JS => {
                (*this).frame = rt::new_at((*this).wasm_to_js_frame(), WasmToJsFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::JS_TO_WASM => {
                (*this).frame = rt::new_at((*this).js_to_wasm_frame(), JsToWasmFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_JSPI => {
                (*this).frame = rt::new_at((*this).wasm_jspi_frame(), WasmJspiFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_DEBUG_BREAK => {
                (*this).frame =
                    rt::new_at((*this).wasm_debug_break_frame(), WasmDebugBreakFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::C_WASM_ENTRY => {
                (*this).frame = rt::new_at((*this).c_wasm_entry_frame(), CWasmEntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_STACK_ENTRY => {
                (*this).frame =
                    rt::new_at((*this).wasm_stack_entry_frame(), WasmStackEntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_STACK_EXIT => {
                (*this).frame =
                    rt::new_at((*this).wasm_stack_exit_frame(), WasmStackExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_EXIT => {
                (*this).frame = rt::new_at((*this).wasm_exit_frame(), WasmExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_LIFTOFF_SETUP => {
                (*this).frame =
                    rt::new_at((*this).wasm_liftoff_setup_frame(), WasmLiftoffSetupFrame::new(this)) as *mut StackFrame;
                return;
            }
            // We don't expect to see NUMBER_OF_TYPES or MANUAL, but stay robust against
            // them rather than being UNREACHABLE in case stack frame iteration gets
            // wonky.
            StackFrame::NO_FRAME_TYPE | StackFrame::NUMBER_OF_TYPES | StackFrame::MANUAL => {}
            _ => {}
        }
        (*this).frame = std::ptr::null_mut::<StackFrame>();
    }
}

impl TypedFrameWithJSLinkage {
    // -------------------------------------------------------------------------

    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        CommonFrame::iterate_expressions(this as *const CommonFrame, v);
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::gc_safe_lookup_code(this as *const StackFrame),
        );
    }
}

impl ConstructFrame {
    // -------------------------------------------------------------------------

    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        // The frame contains the actual argument count (intptr) that should not
        // be visited.
        let argc = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(ConstructFrameConstants::LENGTH_OFFSET as usize),
        ));
        let last_object_offset = ConstructFrameConstants::LAST_OBJECT_OFFSET;
        let base = FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let limit = FullObjectSlot::with_ptr_ptr(
            memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(last_object_offset as usize)).add(1),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(base),
            rt::same_bytes(argc),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(argc.base.add_u32(1)),
            rt::same_bytes(limit),
        );
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::gc_safe_lookup_code(this as *const StackFrame),
        );
    }
}

impl JavaScriptStackFrameIterator {
    // -------------------------------------------------------------------------

    pub unsafe fn advance(this: *mut Self) {
        loop {
            StackFrameIterator::advance(&raw mut (*this).iterator);
            if !(!StackFrameIteratorBase::done(&raw const (*this).iterator.base)
                && !StackFrame::is_javascript(StackFrameIterator::frame(&raw const (*this).iterator)))
            {
                break;
            }
        }
    }
}

impl DebuggableStackFrameIterator {
    // -------------------------------------------------------------------------

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        StackFrameIterator::construct(&raw mut (*this).iterator, isolate);
        if !Self::done(this) && !Self::is_valid_frame(StackFrameIterator::frame(&raw const (*this).iterator)) {
            Self::advance(this);
        }
    }

    /// Skip frames until the frame with the given id is reached.
    pub unsafe fn construct_with_id(this: *mut Self, isolate: *mut Isolate, id: StackFrameId) {
        Self::construct(this, isolate);
        while !Self::done(this) && StackFrame::id(Self::frame(this) as *const StackFrame) != id {
            Self::advance(this);
        }
    }

    pub unsafe fn advance(this: *mut Self) {
        loop {
            StackFrameIterator::advance(&raw mut (*this).iterator);
            if !(!Self::done(this) && !Self::is_valid_frame(StackFrameIterator::frame(&raw const (*this).iterator))) {
                break;
            }
        }
    }

    pub unsafe fn frame_function_count(this: *const Self) -> i32 {
        if !StackFrame::is_optimized_js(StackFrameIterator::frame(&raw const (*this).iterator)) {
            return 1;
        }
        rt::scoped!(VectorSharedFunctionInfoTaggedAllocator, infos = VectorSharedFunctionInfoTaggedAllocator::new());
        let object =
            JavaScriptFrame::cast(StackFrameIterator::frame(&raw const (*this).iterator)) as *const JavaScriptFrame;
        ((**(object as *const *const JavaScriptFrameVtable)).get_functions)(object, &raw mut infos);
        VectorSharedFunctionInfoTaggedAllocator::size(&raw const infos) as i32
    }

    /// Use this instead of FrameSummary::get_innermost(javascript_frame) to keep
    /// filtering behavior consistent with the rest of
    /// DebuggableStackFrameIterator.
    pub unsafe fn get_top_valid_frame(ret: *mut FrameSummary, this: *const Self) {
        // Like FrameSummary::get_innermost, but additionally observes
        // DebuggableStackFrameIterator filtering semantics.
        rt::local!(summaries, FrameSummaries);
        let object = Self::frame(this) as *const CommonFrame;
        ((**(object as *const *const CommonFrameVtable)).summarize)(
            summaries,
            object,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::from_move(true)),
        );
        let _summaries = rt::guard(summaries);
        if Self::is_javascript(this) {
            let mut i = FrameSummaries::size(summaries).wrapping_sub(1);
            while i >= 0 {
                let summary = <SmallVector<FrameSummary, 3>>::index(&raw mut (*summaries).frames, i as usize)
                    as *const FrameSummary;
                if FrameSummary::is_subject_to_debugging(summary) {
                    *ret = *summary;
                    return;
                }
                i -= 1;
            }
            unreachable!();
        }
        if Self::is_wasm(this) {
            *ret = *<SmallVector<FrameSummary, 3>>::back(&raw mut (*summaries).frames);
            return;
        }
        unreachable!()
    }

    pub unsafe fn is_valid_frame(frame: *mut StackFrame) -> bool {
        if StackFrame::is_javascript(frame) {
            let function: Tagged<JSFunction> = JavaScriptFrame::function(frame as *const JavaScriptFrame);
            return SharedFunctionInfo::is_subject_to_debugging(JSFunction::shared(function.arrow()).arrow());
        }
        if StackFrame::is_wasm(frame) {
            return true;
        }
        false
    }
}

// -------------------------------------------------------------------------

pub unsafe fn is_interpreter_frame_pc(isolate: *mut Isolate, pc: usize, state: *mut StackFrameState) -> optional<bool> {
    let builtin = OffHeapInstructionStream::try_lookup_code(isolate, pc);
    if builtin != builtin::NoBuiltinId
        && (builtin == builtin::InterpreterEntryTrampoline
            || builtin == builtin::InterpreterEnterAtBytecode
            || builtin == builtin::InterpreterEnterAtNextBytecode)
    {
        optional::<bool>::from_v(true)
    } else if Isolate::interpreted_frames_native_stack(isolate) {
        let marker =
            *memory::<isize>((*state).fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize));
        let maybe_function = TaggedObject::with_o(*memory::<usize>(
            (*state).fp.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize),
        ));
        // There's no need to run a full contains_slow if we know the frame can't be
        // an InterpretedFrame,  so we do these fast checks first
        if StackFrame::is_type_marker(marker as usize) || is_smi_object(maybe_function) {
            return optional::from_v(false);
        } else if !Heap::in_space_slow(Isolate::heap(isolate), pc, AllocationSpace::CODE_SPACE) {
            return optional::from_v(false);
        }
        let mut istream_address =
            ThreadIsolation::try_lookup_start_of_jit_allocation_at(pc, JitAllocationType::InstructionStream);
        if !istream_address.base.base.base.base.base.has_value() {
            return optional::<bool>::new_bool();
        }
        let istream =
            unchecked_cast_heap_object::<Tagged<InstructionStream>>(HeapObject::from_address(
                *optional::<usize>::deref_mut(&raw mut istream_address),
            ));
        let mut interpreter_entry_trampoline = <Tagged<Code>>::new();
        if !InstructionStream::try_get_code_unchecked(
            istream.arrow(),
            &raw mut interpreter_entry_trampoline,
            ACQUIRE_LOAD,
        ) {
            return optional::<bool>::new_bool();
        }
        optional::<bool>::from_v(Code::is_interpreter_trampoline_builtin(interpreter_entry_trampoline.arrow()))
    } else {
        optional::<bool>::from_v(false)
    }
}

impl StackFrameIteratorForProfiler {
    /// Returns true if the pc points to a bytecode handler and the frame pointer
    /// doesn't seem to be a bytecode handler's frame, which implies that the
    /// bytecode handler has an elided frame. This is not precise and might give
    /// false negatives since it relies on checks to the frame's type marker,
    /// which might be uninitialized.
    pub unsafe fn is_no_frame_bytecode_handler_pc(
        this: *const Self,
        isolate: *mut Isolate,
        pc: usize,
        fp: usize,
    ) -> bool {
        let d = EmbeddedData::from_blob_with_isolate(isolate);
        if pc < EmbeddedData::instruction_start_of_bytecode_handlers(&raw const d)
            || pc >= EmbeddedData::instruction_end_of_bytecode_handlers(&raw const d)
        {
            return false;
        }
        let frame_type_address = fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize);
        if !Self::is_valid_stack_address(this, frame_type_address) {
            return false;
        }
        // Check if top stack frame is a bytecode handler stub frame.
        let marker = *memory::<isize>(frame_type_address);
        if StackFrame::is_type_marker(marker as usize) && StackFrame::marker_to_type(marker) == StackFrame::STUB {
            // Bytecode handler built a frame.
            return false;
        }
        true
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        fp: usize,
        sp: usize,
        lr: usize,
        js_entry_sp: usize,
    ) {
        StackFrameIteratorBase::construct(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const STACK_FRAME_ITERATOR_FOR_PROFILER_VTABLE.0.0.slots as *const rt::Table;
        (*this).low_bound = sp;
        (*this).high_bound = js_entry_sp;
        (*this).top_frame_type = StackFrame::NO_FRAME_TYPE;
        (*this).external_callback_scope = Isolate::external_callback_scope(isolate);
        (*this).top_link_register = lr;
        if !IsolateData::stack_is_iterable(Isolate::isolate_data_mut(isolate)) {
            // The stack is not iterable in a short time interval during deoptimization.
            // See also: ExternalReference::stack_is_iterable_address.
            return;
        }
        // For Advance below, we need frame to be set; and that only happens if the
        // type is not NO_FRAME_TYPE.
        // TODO(jgruber): Clean this up.
        let mut state = StackFrameState::new();
        state.is_profiler_entry_frame = true;
        let top = Isolate::thread_local_top(isolate);
        let mut advance_frame = true;
        let fast_c_fp = IsolateData::fast_c_call_caller_fp(Isolate::isolate_data_mut(isolate));
        let type_: StackFrameType;
        if fast_c_fp != NULL_ADDRESS {
            // 'Fast C calls' are a special type of C call where we call directly from
            // JS to C without an exit frame in between. The CEntryStub is responsible
            // for setting Isolate::c_entry_fp, meaning that it won't be set for fast C
            // calls. To keep the stack iterable, we store the FP and PC of the caller
            // of the fast C call on the isolate. This is guaranteed to be the topmost
            // JS frame, because fast C calls cannot call back into JS. We start
            // iterating the stack from this topmost JS frame.
            state.fp = fast_c_fp;
            state.sp = sp;
            state.pc_address =
                IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data_mut(isolate)) as *mut usize;
            // compute_stack_frame_type will read both CONTEXT_OFFSET and
            // FUNCTION_OFFSET, we check only that FUNCTION_OFFSET is within the stack
            // bounds and do a compile time check that CONTEXT_OFFSET slot is pushed on
            // the stack before FUNCTION_OFFSET.
            const { assert!(StandardFrameConstants::FUNCTION_OFFSET < StandardFrameConstants::CONTEXT_OFFSET) };
            if Self::is_valid_frame_pointer(this, state.fp)
                && Self::is_valid_stack_address(
                    this,
                    state.fp.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize),
                )
            {
                type_ = Self::compute_stack_frame_type(this, &raw mut state);
                if Self::is_valid_frame_type(type_) {
                    (*this).top_frame_type = type_;
                    advance_frame = false;
                }
            } else {
                // Cannot determine the actual type; the frame will be skipped below.
                type_ = TYPE_FOR_ADVANCE;
            }
        } else if Self::is_valid_top(this, top) {
            type_ = ExitFrame::get_state_for_frame_pointer(Isolate::c_entry_fp(top), &raw mut state);
            (*this).top_frame_type = type_;
        } else if Self::is_valid_frame_pointer(this, fp) {
            state.fp = fp;
            state.sp = sp;
            state.pc_address = StackFrame::resolve_return_address_location(
                fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
            );
            // Ensure frame structure is not broken, otherwise it doesn't make
            // sense to try to detect a frame type.
            // Ensure there is a context/frame type value in the frame.
            let mut can_lookup_frame_type =
                sp < fp && fp.wrapping_sub(sp) >= TypedFrameConstants::FIXED_FRAME_SIZE_FROM_FP as usize;
            // If the current PC is in a bytecode handler, the top stack frame isn't
            // the bytecode handler's frame and the top of stack or link register is a
            // return address into the interpreter entry trampoline, then we are likely
            // in a bytecode handler with elided frame. In that case, set the PC
            // properly and make sure we do not drop the frame.
            let mut is_no_frame_bytecode_handler = false;
            if can_lookup_frame_type && Self::is_no_frame_bytecode_handler_pc(this, isolate, pc, fp) {
                let mut top_location: *mut usize = std::ptr::null_mut::<usize>();
                if (*this).top_link_register != 0 {
                    top_location = &raw mut (*this).top_link_register;
                } else if Self::is_valid_stack_address(this, sp) && is_aligned_usize_i32(sp, SYSTEM_POINTER_SIZE) {
                    top_location = sp as *mut usize;
                }
                let mut is_interpreter_frame_pc: optional<bool> = if top_location.is_null() {
                    optional::<bool>::from_nullopt_t_bool(NULLOPT)
                } else {
                    self::is_interpreter_frame_pc(isolate, *top_location, &raw mut state)
                };
                // Since we're in a signal handler, the pc lookup might not be possible
                // since the required locks are taken by the same thread.
                if !is_interpreter_frame_pc.base.base.base.base.base.has_value() {
                    can_lookup_frame_type = false;
                } else if *optional::<bool>::value_mut(&raw mut is_interpreter_frame_pc) {
                    state.pc_address = top_location;
                    is_no_frame_bytecode_handler = true;
                    advance_frame = false;
                }
            }
            // compute_stack_frame_type will read both CONTEXT_OFFSET and
            // FUNCTION_OFFSET, we check only that FUNCTION_OFFSET is within the stack
            // bounds and do a compile time check that CONTEXT_OFFSET slot is pushed on
            // the stack before FUNCTION_OFFSET.
            const { assert!(StandardFrameConstants::FUNCTION_OFFSET < StandardFrameConstants::CONTEXT_OFFSET) };
            let function_slot = fp.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize);
            if !can_lookup_frame_type {
                type_ = StackFrame::NO_FRAME_TYPE;
            } else if Self::is_valid_stack_address(this, function_slot) {
                if is_no_frame_bytecode_handler {
                    type_ = StackFrame::INTERPRETED;
                } else {
                    type_ = Self::compute_stack_frame_type(this, &raw mut state);
                }
                (*this).top_frame_type = type_;
            } else {
                // Cannot determine the actual type; the frame will be skipped below.
                type_ = TYPE_FOR_ADVANCE;
            }
        } else {
            // Not iterable.
            return;
        }
        StackFrameIteratorBase::set_new_frame_with_state(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        if advance_frame && !StackFrameIteratorBase::done(this as *const StackFrameIteratorBase) {
            Self::advance(this);
        }
    }
}

/// For Advance below, we need frame to be set; and that only happens if the
/// type is not NO_FRAME_TYPE.
/// TODO(jgruber): Clean this up.
pub const TYPE_FOR_ADVANCE: StackFrameType = StackFrame::TURBOFAN_JS;

impl StackFrameIteratorForProfiler {
    pub unsafe fn is_valid_top(this: *const Self, top: *mut ThreadLocalTop) -> bool {
        let c_entry_fp = Isolate::c_entry_fp(top);
        Self::is_valid_exit_frame(this, c_entry_fp)
    }

    pub unsafe fn advance_one_frame(this: *mut Self) {
        let last_frame = (*this).base.frame;
        let last_sp = StackFrame::sp(last_frame);
        let last_fp = StackFrame::fp(last_frame);
        // Before advancing to the next stack frame, perform pointer validity tests.
        if !Self::is_valid_state(this, &raw const (*last_frame).state)
            || !Self::has_valid_exit_if_entry_frame(this, last_frame)
        {
            (*this).base.frame = std::ptr::null_mut::<StackFrame>();
            return;
        }
        // Advance to the previous frame, and perform pointer validity tests there
        // too.
        let mut state = StackFrameState::new();
        ((**(last_frame as *const *const StackFrameVtable)).compute_caller_state)(last_frame, &raw mut state);
        if !Self::is_valid_state(this, &raw const state) {
            (*this).base.frame = std::ptr::null_mut::<StackFrame>();
            return;
        }
        let type_: StackFrameType = Self::compute_stack_frame_type(this, &raw mut state);
        StackFrameIteratorBase::set_new_frame_with_state(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        if (*this).base.frame.is_null() {
            return;
        }
        // Check that we have actually moved to the previous frame in the stack.
        if StackFrame::sp((*this).base.frame) <= last_sp || StackFrame::fp((*this).base.frame) <= last_fp {
            (*this).base.frame = std::ptr::null_mut::<StackFrame>();
        }
    }

    pub unsafe fn is_valid_frame_pointer(this: *const Self, fp: usize) -> bool {
        is_aligned_usize_i32(fp, SYSTEM_POINTER_SIZE) && Self::is_valid_stack_address(this, fp)
    }

    pub unsafe fn is_valid_state(this: *const Self, state: *const StackFrameState) -> bool {
        Self::is_valid_stack_address(this, (*state).sp) && Self::is_valid_frame_pointer(this, (*state).fp)
    }

    pub unsafe fn has_valid_exit_if_entry_frame(this: *const Self, frame: *const StackFrame) -> bool {
        if !StackFrame::is_entry(frame) && !StackFrame::is_construct_entry(frame) {
            return true;
        }
        // See EntryFrame::get_caller_state. It checks the fast C call caller FP
        // and if it's not null, it uses it. We need to be sure that caller FP
        // address is valid to avoid an unaligned read in
        // get_state_for_fast_c_call_caller_fp.
        let next_fast_c_call_fp_address =
            StackFrame::fp(frame).wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize);
        let next_fast_c_call_fp = *memory::<usize>(next_fast_c_call_fp_address);
        if next_fast_c_call_fp != NULL_ADDRESS {
            if !Self::is_valid_frame_pointer(this, next_fast_c_call_fp) {
                return false;
            }
            // EntryFrame::get_caller_state will use this FP and won't read the
            // next_exit_frame_fp, so we don't need to validate it.
            return true;
        }
        // See EntryFrame::get_caller_state. It computes the caller FP address
        // and calls ExitFrame::get_state_for_frame_pointer on it. We need to be
        // sure that caller FP address is valid.
        let next_exit_frame_fp_address =
            StackFrame::fp(frame).wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize);
        // Profiling tick might be triggered in the middle of js_entry builtin
        // before the next_exit_frame_fp value is initialized. is_valid_exit_frame()
        // is able to deal with such a case, so just suppress the MSan warning.
        let next_exit_frame_fp = *memory::<usize>(next_exit_frame_fp_address);
        Self::is_valid_exit_frame(this, next_exit_frame_fp)
    }

    pub unsafe fn is_valid_exit_frame(this: *const Self, fp: usize) -> bool {
        if !Self::is_valid_frame_pointer(this, fp) {
            return false;
        }
        let sp = ExitFrame::compute_stack_pointer(fp);
        if !is_aligned_usize_i32(sp, SYSTEM_POINTER_SIZE) || !Self::is_valid_stack_address(this, sp) {
            return false;
        }
        let mut state = StackFrameState::new();
        ExitFrame::fill_state(fp, sp, &raw mut state);
        *state.pc_address != NULL_ADDRESS
    }

    pub unsafe fn advance(this: *mut Self) {
        loop {
            Self::advance_one_frame(this);
            if StackFrameIteratorBase::done(this as *const StackFrameIteratorBase) {
                break;
            }
            let mut last_callback_scope: *mut ExternalCallbackScope = std::ptr::null_mut::<ExternalCallbackScope>();
            while !(*this).external_callback_scope.is_null()
                && ExternalCallbackScope::js_stack_comparable_address((*this).external_callback_scope)
                    < StackFrame::fp((*this).base.frame)
            {
                // As long as the setup of a frame is not atomic, we may happen to be
                // in an interval where an ExternalCallbackScope is already created,
                // but the frame is not yet entered. So we are actually observing
                // the previous frame.
                // Skip all the ExternalCallbackScope's that are below the current fp.
                last_callback_scope = (*this).external_callback_scope;
                (*this).external_callback_scope = ExternalCallbackScope::previous((*this).external_callback_scope);
            }
            if StackFrame::is_javascript((*this).base.frame) {
                break;
            }
            if StackFrame::is_wasm((*this).base.frame)
                || StackFrame::is_wasm_to_js((*this).base.frame)
                || StackFrame::is_js_to_wasm((*this).base.frame)
            {
                break;
            }
            if StackFrame::is_exit((*this).base.frame)
                || StackFrame::is_builtin_exit((*this).base.frame)
                || StackFrame::is_api_named_accessor_exit((*this).base.frame)
                || StackFrame::is_api_indexed_accessor_exit((*this).base.frame)
                || StackFrame::is_api_callback_exit((*this).base.frame)
            {
                // Some of the EXIT frames may have ExternalCallbackScope allocated on
                // top of them. In that case the scope corresponds to the first EXIT
                // frame beneath it. There may be other EXIT frames on top of the
                // ExternalCallbackScope, just skip them as we cannot collect any useful
                // information about them.
                if !last_callback_scope.is_null() {
                    (*(*this).base.frame).state.pc_address =
                        ExternalCallbackScope::callback_entrypoint_address(last_callback_scope);
                }
                break;
            }
        }
    }
}

impl StackFrameIteratorForProfilerForTesting {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        fp: usize,
        sp: usize,
        lr: usize,
        js_entry_sp: usize,
    ) {
        StackFrameIteratorForProfiler::construct(
            this as *mut StackFrameIteratorForProfiler,
            isolate,
            pc,
            fp,
            sp,
            lr,
            js_entry_sp,
        );
        (*this).base.base.vptr =
            &raw const STACK_FRAME_ITERATOR_FOR_PROFILER_FOR_TESTING_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Redeclare methods needed by the test. Otherwise we'd have to
    /// export individual methods on the base class (which we don't want to risk).
    pub unsafe fn advance(this: *mut Self) {
        StackFrameIteratorForProfiler::advance(this as *mut StackFrameIteratorForProfiler);
    }
}

// -------------------------------------------------------------------------

pub unsafe fn get_containing_code(isolate: *mut Isolate, pc: usize) -> optional<Tagged<GcSafeCode>> {
    (*InnerPointerToCodeCache::get_cache_entry(Isolate::inner_pointer_to_code_cache(isolate), pc)).code
}

impl StackFrame {
    pub unsafe fn gc_safe_lookup_code(this: *const Self) -> Tagged<GcSafeCode> {
        Self::gc_safe_lookup_code_and_offset(this).first
    }

    pub unsafe fn gc_safe_lookup_code_and_offset(this: *const Self) -> PairGcSafeCode {
        let pc = Self::maybe_unauthenticated_pc(this);
        let mut result = get_containing_code(Self::isolate(this), pc);
        let p = optional::<Tagged<GcSafeCode>>::value_mut(&raw mut result);
        let a = GcSafeCode::get_offset_from_instruction_start(
            (*optional::<Tagged<GcSafeCode>>::value_mut(&raw mut result)).arrow(),
            Self::isolate(this),
            pc,
        );
        PairGcSafeCode::with_u1(*p, a)
    }

    pub unsafe fn lookup_code(this: *const Self) -> Tagged<Code> {
        trusted_cast::<Tagged<GcSafeCode>, Tagged<Code>, Code, GcSafeCode>(Self::gc_safe_lookup_code(this))
    }

    pub unsafe fn lookup_code_and_offset(this: *const Self) -> PairCodeTagged {
        let gc_safe_pair = Self::gc_safe_lookup_code_and_offset(this);
        PairCodeTagged::with_u1(
            trusted_cast::<Tagged<GcSafeCode>, Tagged<Code>, Code, GcSafeCode>(gc_safe_pair.first),
            gc_safe_pair.second,
        )
    }

    pub unsafe fn iterate_pc(
        this: *const Self,
        v: *mut RootVisitor,
        constant_pool_address: *mut usize,
        holder: Tagged<GcSafeCode>,
    ) {
        // Visit.
        let mut visited_holder = holder;
        let old_istream = GcSafeCode::raw_instruction_stream(holder.arrow());
        let mut visited_istream = old_istream;
        ((**(v as *const *const RootVisitorVtable)).visit_running_code)(
            v,
            rt::same_bytes(FullObjectSlot::with_object(&raw mut visited_holder.base.base)),
            rt::same_bytes(FullObjectSlot::with_object(
                &raw mut visited_istream as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            )),
        );
        // Note this covers two important cases:
        // 1. the associated InstructionStream object did not move, and
        // 2. `holder` is an embedded builtin and has no InstructionStream.
        let _cmp = cmp_eq_impl_object(visited_istream, old_istream);
        rt::check!(_cmp, v8_fatal, c"visited_istream == old_istream");
    }

    /// Sets a callback function for return-address rewriting profilers
    /// to resolve the location of a return address to the location of the
    /// profiler's stashed return address.
    pub unsafe fn set_return_address_location_resolver(resolver: Option<unsafe fn(usize) -> usize>) {
        *RETURN_ADDRESS_LOCATION_RESOLVER.p() = resolver;
    }
}

pub unsafe fn compute_builtin_frame_type(code: Tagged<GcSafeCode>) -> StackFrameType {
    if GcSafeCode::is_interpreter_trampoline_builtin(code.arrow())
        || GcSafeCode::is_baseline_trampoline_builtin(code.arrow())
    {
        // Frames for baseline entry trampolines on the stack are still interpreted
        // frames.
        return StackFrame::INTERPRETED;
    } else if GcSafeCode::is_baseline_leave_frame_builtin(code.arrow()) {
        return StackFrame::BASELINE;
    } else if GcSafeCode::is_turbofanned(code.arrow()) {
        // TODO(bmeurer): We treat frames for BUILTIN Code objects as
        // OptimizedJSFrame for now (all the builtins with JavaScript linkage are
        // actually generated with TurboFan currently, so this is sound).
        return StackFrame::TURBOFAN_JS;
    }
    StackFrame::BUILTIN
}

pub unsafe fn safe_stack_frame_type(candidate: StackFrameType) -> StackFrameType {
    match candidate {
        StackFrame::API_NAMED_ACCESSOR_EXIT
        | StackFrame::API_INDEXED_ACCESSOR_EXIT
        | StackFrame::API_CALLBACK_EXIT
        | StackFrame::API_CONSTRUCT_EXIT
        | StackFrame::BUILTIN_CONTINUATION
        | StackFrame::BUILTIN_EXIT
        | StackFrame::CONSTRUCT
        | StackFrame::FAST_CONSTRUCT
        | StackFrame::CONSTRUCT_ENTRY
        | StackFrame::ENTRY
        | StackFrame::EXIT
        | StackFrame::INTERNAL
        | StackFrame::IRREGEXP
        | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
        | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
        | StackFrame::STUB => return candidate,
        StackFrame::JS_TO_WASM
        | StackFrame::WASM_JSPI
        | StackFrame::WASM
        | StackFrame::WASM_DEBUG_BREAK
        | StackFrame::WASM_EXIT
        | StackFrame::WASM_LIFTOFF_SETUP
        | StackFrame::WASM_TO_JS
        | StackFrame::WASM_STACK_ENTRY
        | StackFrame::WASM_STACK_EXIT => return candidate,
        // Any other marker value is likely to be a bogus stack frame when being
        // called from the profiler (in particular, JavaScript frames, including
        // interpreted frames, should never have a StackFrame::Type marker).
        // Consider these frames "native".
        // TODO(jgruber): For the StackFrameIterator, I'm not sure this fallback
        // makes sense. Shouldn't we know how to handle all frames we encounter
        // there?
        StackFrame::BASELINE
        | StackFrame::BUILTIN
        | StackFrame::INTERPRETED
        | StackFrame::MAGLEV
        | StackFrame::MANUAL
        | StackFrame::NATIVE
        | StackFrame::NO_FRAME_TYPE
        | StackFrame::NUMBER_OF_TYPES
        | StackFrame::TURBOFAN_JS
        | StackFrame::TURBOFAN_STUB_WITH_CONTEXT
        | StackFrame::C_WASM_ENTRY => return StackFrame::NATIVE,
        _ => {}
    }
    unreachable!()
}

impl StackFrameIterator {
    pub unsafe fn compute_stack_frame_type(this: *const Self, state: *mut StackFrameState) -> StackFrameType {
        if (*state).fp == NULL_ADDRESS && (*this).base.first_stack_only {
            return StackFrame::NO_FRAME_TYPE;
        }
        // We use unauthenticated_pc because it may come from
        // fast_c_call_caller_pc_address, for which authentication does not work.
        let pc = StackFrame::unauthenticated_pc_with_pc_address((*state).pc_address);
        // If the {pc} does not point into WebAssembly code we can rely on the
        // returned {wasm_code} to be null and fall back to {get_containing_code}.
        let wasm_code = WasmCodeManager::lookup_code_isolate(
            get_wasm_code_manager(),
            StackFrameIteratorBase::isolate(this as *const StackFrameIteratorBase),
            pc,
        );
        if !wasm_code.is_null() {
            match WasmCode::kind(wasm_code) {
                WasmCodeKind::WasmFunction => return StackFrame::WASM,
                WasmCodeKind::WasmToCapiWrapper => return StackFrame::WASM_EXIT,
                WasmCodeKind::WasmToJsWrapper => return StackFrame::WASM_TO_JS,
                WasmCodeKind::WasmStackEntryWrapper => return StackFrame::WASM_STACK_ENTRY,
                _ => {
                    unreachable!();
                }
            }
        }
        // Look up the code object to figure out the type of the stack frame.
        let mut lookup_result =
            get_containing_code(StackFrameIteratorBase::isolate(this as *const StackFrameIteratorBase), pc);
        if !lookup_result.base.base.base.base.base.has_value() {
            return StackFrame::NATIVE;
        }
        let marker =
            *memory::<isize>((*state).fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize));
        match GcSafeCode::kind((*optional::<Tagged<GcSafeCode>>::value_mut(&raw mut lookup_result)).arrow()) {
            CodeKind::BUILTIN | CodeKind::FOR_TESTING | CodeKind::FOR_TESTING_JS => 'switch: {
                if StackFrame::is_type_marker(marker as usize) {
                    break 'switch;
                }
                return compute_builtin_frame_type(*optional::<Tagged<GcSafeCode>>::value_mut(&raw mut lookup_result));
            }
            CodeKind::BASELINE => {
                // Baseline code can be deoptimized by DiscardBaselineCodeVisitor.
                if GcSafeCode::marked_for_deoptimization(
                    (*optional::<Tagged<GcSafeCode>>::value_mut(&raw mut lookup_result)).arrow(),
                ) {
                    return StackFrame::INTERPRETED;
                }
                return StackFrame::BASELINE;
            }
            CodeKind::MAGLEV => {
                if StackFrame::is_type_marker(marker as usize) {
                    // An INTERNAL frame can be set up with an associated Maglev code
                    // object when calling into runtime to handle tiering. In this case,
                    // all stack slots are tagged pointers and should be visited through
                    // the usual logic.
                    return StackFrame::INTERNAL;
                }
                return StackFrame::MAGLEV;
            }
            CodeKind::TURBOFAN_JS => return StackFrame::TURBOFAN_JS,
            CodeKind::JS_TO_WASM_FUNCTION => {
                if GcSafeCode::builtin_id((*optional::<Tagged<GcSafeCode>>::value_mut(&raw mut lookup_result)).arrow())
                    == builtin::JSToWasmWrapperAsm
                {
                    return StackFrame::JS_TO_WASM;
                }
                return StackFrame::TURBOFAN_STUB_WITH_CONTEXT;
            }
            CodeKind::C_WASM_ENTRY => return StackFrame::C_WASM_ENTRY,
            CodeKind::WASM_TO_JS_FUNCTION | CodeKind::WASM_STACK_ENTRY => {
                // Should have been found by the WasmCode lookup above.
                unreachable!();
            }
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_CAPI_FUNCTION => {
                // These never appear as on-heap Code objects.
                unreachable!();
            }
            CodeKind::BYTECODE_HANDLER | CodeKind::REGEXP | CodeKind::INTERPRETED_FUNCTION => {
                // Fall back to the marker.
            }
        }
        safe_stack_frame_type(StackFrame::marker_to_type(marker))
    }
}

impl StackFrameIteratorForProfiler {
    pub unsafe fn compute_stack_frame_type(this: *const Self, state: *mut StackFrameState) -> StackFrameType {
        if (*state).fp == NULL_ADDRESS {
            return StackFrame::NO_FRAME_TYPE;
        }
        // We use unauthenticated_pc because it may come from
        // fast_c_call_caller_pc_address, for which authentication does not work.
        let pc = StackFrame::unauthenticated_pc_with_pc_address((*state).pc_address);
        if is_wasm_to_js_wrapper_csa(pc) {
            return StackFrame::WASM_TO_JS;
        }
        let marker =
            *memory::<isize>((*state).fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize));
        if StackFrame::is_type_marker(marker as usize) {
            return safe_stack_frame_type(StackFrame::marker_to_type(marker));
        }
        let maybe_function = TaggedObject::with_o(*memory::<usize>(
            (*state).fp.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize),
        ));
        if is_smi_object(maybe_function) {
            return StackFrame::NATIVE;
        }
        let mut is_interpreter_frame =
            is_interpreter_frame_pc(StackFrameIteratorBase::isolate(this as *const StackFrameIteratorBase), pc, state);
        // We might not be able to lookup the frame type since we're inside a signal
        // handler and the required locks are taken.
        if !is_interpreter_frame.base.base.base.base.base.has_value() {
            return StackFrame::NO_FRAME_TYPE;
        }
        if *optional::<bool>::value_mut(&raw mut is_interpreter_frame) {
            return StackFrame::INTERPRETED;
        }
        StackFrame::TURBOFAN_JS
    }
}

impl StackFrame {
    /// Get the type and the state of the calling frame.
    pub unsafe fn get_caller_state(this: *const Self, state: *mut StackFrameState) -> StackFrameType {
        ((**(this as *const *const StackFrameVtable)).compute_caller_state)(this, state);
        ((**((*this).iterator as *const *const StackFrameIteratorBaseVtable)).compute_stack_frame_type)(
            (*this).iterator,
            state,
        )
    }
}

impl CommonFrame {
    pub unsafe fn get_caller_stack_pointer(this: *const Self) -> usize {
        StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize)
    }
}

impl NativeFrame {
    pub unsafe fn compute_caller_state(this: *const Self, state: *mut StackFrameState) {
        (*state).sp = StackFrame::caller_sp(this as *const StackFrame);
        (*state).fp = *memory::<usize>(
            StackFrame::fp(this as *const StackFrame) + CommonFrameConstants::CALLER_FP_OFFSET as usize,
        );
        (*state).pc_address = StackFrame::resolve_return_address_location(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize)
                as *mut usize,
        );
        (*state).callee_pc = NULL_ADDRESS;
        (*state).constant_pool_address = std::ptr::null_mut::<usize>();
    }
}

impl EntryFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> TaggedHeapObject {
        Builtins::code(Isolate::builtins(StackFrame::isolate(this as *const StackFrame)), builtin::JSEntry).base
    }

    pub unsafe fn compute_caller_state(this: *const Self, state: *mut StackFrameState) {
        Self::get_caller_state(this, state);
    }

    pub unsafe fn get_caller_state(this: *const Self, state: *mut StackFrameState) -> StackFrameType {
        let fast_c_call_caller_fp = *memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize),
        );
        if fast_c_call_caller_fp != NULL_ADDRESS {
            let caller_pc_address = StackFrame::fp(this as *const StackFrame)
                .wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_PC_OFFSET as usize);
            return get_state_for_fast_c_call_caller_fp(
                (*(this as *const StackFrame)).iterator,
                fast_c_call_caller_fp,
                caller_pc_address,
                state,
            );
        }
        let next_exit_frame_fp = *memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize),
        );
        ExitFrame::get_state_for_frame_pointer(next_exit_frame_fp, state)
    }
}

impl CWasmEntryFrame {
    pub unsafe fn get_caller_state(this: *const Self, state: *mut StackFrameState) -> StackFrameType {
        let offset = CWasmEntryFrameConstants::C_ENTRY_FP_OFFSET;
        let fp = *memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize));
        ExitFrame::get_state_for_frame_pointer(fp, state)
    }
}

impl ConstructEntryFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> TaggedHeapObject {
        Builtins::code(Isolate::builtins(StackFrame::isolate(this as *const StackFrame)), builtin::JSConstructEntry)
            .base
    }
}

impl ExitFrame {
    pub unsafe fn compute_caller_state(this: *const Self, state: *mut StackFrameState) {
        // Set up the caller state.
        (*state).sp = StackFrame::caller_sp(this as *const StackFrame);
        (*state).fp = *memory::<usize>(
            StackFrame::fp(this as *const StackFrame) + CommonFrameConstants::CALLER_FP_OFFSET as usize,
        );
        (*state).pc_address = StackFrame::resolve_return_address_location(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize)
                as *mut usize,
        );
        (*state).callee_pc = NULL_ADDRESS;
    }

    /// Garbage collection support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        // The arguments are traversed as part of the expression stack of
        // the calling frame.
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::gc_safe_lookup_code(this as *const StackFrame),
        );
    }
}

impl ApiNamedAccessorExitFrame {
    /// GC support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(ApiAccessorExitFrame::property_key_slot(this as *const ApiAccessorExitFrame)),
        );
        ExitFrame::iterate(this as *const ExitFrame, v);
    }
}

impl ExitFrame {
    /// Compute the state and type of an exit frame given a frame
    /// pointer. Used when constructing the first stack frame seen by an
    /// iterator and the frames following entry frames.
    pub unsafe fn get_state_for_frame_pointer(fp: usize, state: *mut StackFrameState) -> StackFrameType {
        if fp == 0 {
            return StackFrame::NO_FRAME_TYPE;
        }
        let type_ = Self::compute_frame_type(fp);
        let sp: usize = if type_ == StackFrame::WASM_EXIT {
            WasmExitFrame::compute_stack_pointer(fp)
        } else {
            Self::compute_stack_pointer(fp)
        };
        Self::fill_state(fp, sp, state);
        type_
    }

    pub unsafe fn compute_frame_type(fp: usize) -> StackFrameType {
        // Distinguish between different exit frame types.
        // Default to EXIT in all hairy cases (e.g., when called from profiler).
        let offset = TypedFrameConstants::FRAME_TYPE_OFFSET;
        let marker = TaggedObject::with_o(*memory::<usize>(fp.wrapping_add(offset as usize)));
        if !is_smi_object(marker) {
            return StackFrame::EXIT;
        }
        let marker_int = bit_cast::<TaggedObject, isize>(&raw const marker);
        let frame_type = (marker_int >> 1) as StackFrameType;
        match frame_type {
            StackFrame::BUILTIN_EXIT
            | StackFrame::API_NAMED_ACCESSOR_EXIT
            | StackFrame::API_INDEXED_ACCESSOR_EXIT
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::WASM_EXIT
            | StackFrame::WASM_JSPI
            | StackFrame::WASM_STACK_EXIT => frame_type,
            _ => StackFrame::EXIT,
        }
    }

    pub unsafe fn compute_stack_pointer(fp: usize) -> usize {
        *memory::<usize>(fp.wrapping_add(ExitFrameConstants::SP_OFFSET as usize))
    }
}

impl WasmExitFrame {
    pub unsafe fn compute_stack_pointer(fp: usize) -> usize {
        // For WASM_EXIT frames, {sp} is only needed for finding the PC slot,
        // everything else is handled via safepoint information.
        let sp = fp.wrapping_add(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize);
        sp
    }
}

impl ExitFrame {
    pub unsafe fn fill_state(fp: usize, sp: usize, state: *mut StackFrameState) {
        (*state).sp = sp;
        (*state).fp = fp;
        (*state).pc_address =
            StackFrame::resolve_return_address_location(sp.wrapping_sub((1 * PC_ON_STACK_SIZE) as usize) as *mut usize);
        (*state).callee_pc = NULL_ADDRESS;
        // The constant pool recorded in the exit frame is not associated
        // with the pc in this state (the return address into a C entry
        // stub).  compute_caller_state will retrieve the constant pool
        // together with the associated caller pc.
        (*state).constant_pool_address = std::ptr::null_mut::<usize>();
    }
}

impl BuiltinExitFrame {
    /// Summarize Frame
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let PairCodeTagged { first: code, second: code_offset } =
            StackFrame::lookup_code_and_offset(this as *const StackFrame);
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                StackFrame::isolate(this as *const StackFrame),
                Self::receiver(this),
                Self::function(this),
                cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(code),
                code_offset,
                Self::is_constructor(this)
            )
        );
        FrameSummaries::construct_with_summary(
            ret,
            &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
        );
    }

    pub unsafe fn function(this: *const Self) -> Tagged<JSFunction> {
        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(Self::target_slot_object(this))
    }

    pub unsafe fn receiver(this: *const Self) -> TaggedObject { Self::receiver_slot_object(this) }

    pub unsafe fn get_parameter(this: *const Self, i: i32) -> TaggedObject {
        let offset = BuiltinExitFrameConstants::FIRST_ARGUMENT_OFFSET.wrapping_add(i.wrapping_mul(SYSTEM_POINTER_SIZE));
        TaggedObject::with_o(*memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize)))
    }

    pub unsafe fn compute_parameters_count(this: *const Self) -> u32 {
        let argc_slot = Self::argc_slot_object(this);
        // Argc also counts the receiver and extra arguments for BuiltinExitFrame
        // (target, new target and argc itself), therefore the real argument count
        // has to be adjusted.
        let argc = Smi::to_uint(argc_slot);
        argc.wrapping_sub(BuiltinExitFrameConstants::NUM_EXTRA_ARGS_WITH_RECEIVER as u32)
    }

    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn is_constructor(this: *const Self) -> bool { !is_undefined_object(Self::new_target_slot_object(this)) }
}

impl ApiCallbackExitFrame {
    /// In case function slot contains FunctionTemplateInfo, instantiate the
    /// function, stores it in the function slot and returns JSFunction handle.
    /// Returns an empty handle if instantiation would be required and either
    /// allow_allocation is false or interrupt-handler side effects are disallowed.
    pub unsafe fn get_function(
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> DirectHandle<JSFunction> {
        let maybe_function = Self::target(this);
        if is_js_function_heap_object(maybe_function) {
            return DirectHandle::from_slot(Self::target_slot(this).base.location());
        }
        if !*StrongAlias::<AllowAllocationTag, bool>::to_bool(&raw const allow_allocation)
            || !AllowSideEffectsInInterruptHandler::is_allowed(StackFrame::isolate(this as *const StackFrame))
        {
            // Instantiation would allocate and mutate JSObjects, return empty handle.
            return DirectHandle::new();
        }
        let function_template_info = DirectHandle::<FunctionTemplateInfo>::with_object(
            cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(maybe_function),
            StackFrame::isolate(this as *const StackFrame),
        );
        // Instantiate function for the correct context.
        let native_context = DirectHandle::<NativeContext>::with_object(
            Context::native_context(
                cast::<TaggedObject, Tagged<Context>, Context, Object>(Self::context(this)).arrow(),
            ),
            StackFrame::isolate(this as *const StackFrame),
        );
        let function = DirectHandle::<JSFunction>::from_handle(
            ApiNatives::instantiate_function_native_context(
                StackFrame::isolate(this as *const StackFrame),
                native_context,
                function_template_info,
                MaybeDirectHandle::<Name>::new(),
            )
            .to_handle_checked(),
        );
        Self::set_target(this, function.deref().base);
        function
    }

    pub unsafe fn get_function_template_info(this: *const Self) -> DirectHandle<FunctionTemplateInfo> {
        let maybe_function = Self::target(this);
        if is_js_function_heap_object(maybe_function) {
            let shared_info = JSFunction::shared(
                cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(maybe_function).arrow(),
            );
            return direct_handle_tagged::<Tagged<FunctionTemplateInfo>, FunctionTemplateInfo>(
                SharedFunctionInfo::api_func_data(shared_info.arrow()),
                StackFrame::isolate(this as *const StackFrame),
            );
        }
        direct_handle_tagged::<Tagged<FunctionTemplateInfo>, FunctionTemplateInfo>(
            cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(maybe_function),
            StackFrame::isolate(this as *const StackFrame),
        )
    }

    pub unsafe fn summarize_api_frame(
        ret: *mut FrameSummaries,
        this: *const Self,
        is_constructor: bool,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let function = Self::get_function(this, allow_allocation);
        if function.is_null() {
            // get_function() would need to instantiate the function, skip this frame.
            *ret = rt::zeroed!(FrameSummaries);
            FrameSummaries::construct(ret);
            return;
        }
        let PairCodeTagged { first: code, second: code_offset } =
            StackFrame::lookup_code_and_offset(this as *const StackFrame);
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                StackFrame::isolate(this as *const StackFrame),
                Self::receiver(this),
                function.deref(),
                cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(code),
                code_offset,
                is_constructor
            )
        );
        FrameSummaries::construct_with_summary(
            ret,
            &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
        );
    }
}

impl ApiConstructExitFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        // New.target slot is located in the frame, so it has to be visited
        // explicitly.
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::new_target_slot(this)),
        );
        ExitFrame::iterate(this as *const ExitFrame, v);
    }
}

impl ApiAccessorExitFrame {
    /// Summarize Frame
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        // Theses kinds of frames are not supposed to appear in exception stack
        // traces.
        *ret = rt::zeroed!(FrameSummaries);
        FrameSummaries::construct(ret);
    }
}

pub unsafe fn print_index(accumulator: *mut StringStream, mode: StackFramePrintMode, index: i32) {
    StringStream::add_with_args::<i32>(
        accumulator,
        if matches!(mode, StackFramePrintMode::OVERVIEW) {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"%5d: ".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"[%d]: ".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            }
        },
        index,
    );
}

pub unsafe fn string_for_stack_frame_type(type_: StackFrameType) -> *const i8 {
    match type_ {
        StackFrame::ENTRY => c"EntryFrame".as_ptr(),
        StackFrame::CONSTRUCT_ENTRY => c"ConstructEntryFrame".as_ptr(),
        StackFrame::EXIT => c"ExitFrame".as_ptr(),
        StackFrame::INTERPRETED => c"InterpretedFrame".as_ptr(),
        StackFrame::BASELINE => c"BaselineFrame".as_ptr(),
        StackFrame::MAGLEV => c"MaglevFrame".as_ptr(),
        StackFrame::TURBOFAN_JS => c"TurbofanJSFrame".as_ptr(),
        StackFrame::STUB => c"StubFrame".as_ptr(),
        StackFrame::TURBOFAN_STUB_WITH_CONTEXT => c"TurbofanStubWithContextFrame".as_ptr(),
        StackFrame::BUILTIN_CONTINUATION => c"BuiltinContinuationFrame".as_ptr(),
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION => c"JavaScriptBuiltinContinuationFrame".as_ptr(),
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
            c"JavaScriptBuiltinContinuationWithCatchFrame".as_ptr()
        }
        StackFrame::INTERNAL => c"InternalFrame".as_ptr(),
        StackFrame::CONSTRUCT => c"ConstructFrame".as_ptr(),
        StackFrame::FAST_CONSTRUCT => c"FastConstructFrame".as_ptr(),
        StackFrame::BUILTIN => c"BuiltinFrame".as_ptr(),
        StackFrame::BUILTIN_EXIT => c"BuiltinExitFrame".as_ptr(),
        StackFrame::API_CALLBACK_EXIT => c"ApiCallbackExitFrame".as_ptr(),
        StackFrame::API_CONSTRUCT_EXIT => c"ApiConstructExitFrame".as_ptr(),
        StackFrame::API_NAMED_ACCESSOR_EXIT => c"ApiNamedAccessorExitFrame".as_ptr(),
        StackFrame::API_INDEXED_ACCESSOR_EXIT => c"ApiIndexedAccessorExitFrame".as_ptr(),
        StackFrame::NATIVE => c"NativeFrame".as_ptr(),
        StackFrame::IRREGEXP => c"IrregexpFrame".as_ptr(),
        StackFrame::WASM => c"WasmFrame".as_ptr(),
        StackFrame::WASM_TO_JS => c"WasmToJsFrame".as_ptr(),
        StackFrame::JS_TO_WASM => c"JsToWasmFrame".as_ptr(),
        StackFrame::WASM_JSPI => c"WasmJspiFrame".as_ptr(),
        StackFrame::WASM_DEBUG_BREAK => c"WasmDebugBreakFrame".as_ptr(),
        StackFrame::C_WASM_ENTRY => c"CWasmEntryFrame".as_ptr(),
        StackFrame::WASM_STACK_ENTRY => c"WasmStackEntryFrame".as_ptr(),
        StackFrame::WASM_STACK_EXIT => c"WasmStackExitFrame".as_ptr(),
        StackFrame::WASM_EXIT => c"WasmExitFrame".as_ptr(),
        StackFrame::WASM_LIFTOFF_SETUP => c"WasmLiftoffSetupFrame".as_ptr(),
        StackFrame::NO_FRAME_TYPE => c"NoFrameType".as_ptr(),
        _ => unreachable!(),
    }
}

impl StackFrame {
    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        print_index(accumulator, mode, index);
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8>::from_s(string_for_stack_frame_type(((**(this
                as *const *const StackFrameVtable))
                .type_)(this))),
        );
        StringStream::add_with_args::<*mut rt::c_void>(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c" [pc: %p]\n".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            Self::maybe_unauthenticated_pc(this) as *mut rt::c_void,
        );
    }
}

impl BuiltinExitFrame {
    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let receiver = Self::receiver(this);
        let function = Self::function(this);
        let sfi = JSFunction::shared(function.arrow());
        StringStream::print_security_token_if_changed(
            accumulator,
            StackFrame::isolate(this as *const StackFrame),
            function,
        );
        print_index(accumulator, mode, index);
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"BuiltinExitFrame ".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
        );
        if SharedFunctionInfo::has_builtin_id(sfi.arrow()) {
            // API functions have builtin code but not builtin SFIs, so don't print the
            // builtins for those.
            StringStream::add_with_args::<*const i8>(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"[builtin: %s] ".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                Builtins::name(SharedFunctionInfo::builtin_id(sfi.arrow())),
            );
        }
        if Self::is_constructor(this) {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"new ".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
        StringStream::print_function(accumulator, StackFrame::isolate(this as *const StackFrame), function, receiver);
        StringStream::add_with_args_string_view_tagged::<TaggedObject, Object>(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(this=%o".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            receiver,
        );
        // Print the parameters.
        let parameters_count = Self::compute_parameters_count(this);
        for i in 0..parameters_count {
            StringStream::add_with_args_string_view_tagged::<TaggedObject, Object>(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c",%o".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                Self::get_parameter(this, i as i32),
            );
        }
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> { __data: c")\n".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        );
    }
}

impl ApiCallbackExitFrame {
    pub unsafe fn print_api_frame(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        is_constructor: bool,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let function = Self::get_function(this, allow_allocation);
        if !function.is_null() {
            StringStream::print_security_token_if_changed(
                accumulator,
                StackFrame::isolate(this as *const StackFrame),
                function.deref(),
            );
        }
        print_index(accumulator, mode, index);
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ApiCallbackExitFrame ".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
        );
        if is_constructor {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"new ".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
        let receiver = Self::receiver(this);
        if function.is_null() {
            let ft_info = Self::get_function_template_info(this);
            StringStream::add_with_args::<*mut rt::c_void>(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"<uninstantiated FunctionTemplateInfo: %p".as_ptr(),
                    __size: 40,
                    _of: std::marker::PhantomData,
                },
                HeapObject::ptr(ft_info.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
            );
            let class_name = TaggedObject::from_tagged_impl(
                FunctionTemplateInfo::class_name(ft_info.arrow().arrow().arrow()).base.base,
            );
            if is_string(class_name) {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" class_name=".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                );
                StringStream::print_name(accumulator, class_name);
            }
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c">".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            StringStream::print_function(
                accumulator,
                StackFrame::isolate(this as *const StackFrame),
                function.deref(),
                receiver,
            );
        }
        StringStream::add_with_args_string_view_tagged::<TaggedObject, Object>(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(this=%o".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            receiver,
        );
        // Print the parameters.
        let parameters_count = Self::compute_parameters_count(this);
        for i in 0..parameters_count {
            StringStream::add_with_args_string_view_tagged::<TaggedObject, Object>(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c",%o".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                Self::get_parameter(this, i as i32),
            );
        }
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c")\n\n".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        Self::print_api_frame(this, accumulator, mode, index, false, allow_allocation);
    }
}

impl ApiConstructExitFrame {
    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        ApiCallbackExitFrame::print_api_frame(
            this as *const ApiCallbackExitFrame,
            accumulator,
            mode,
            index,
            true,
            allow_allocation,
        );
    }
}

impl ApiNamedAccessorExitFrame {
    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        print_index(accumulator, mode, index);
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"api accessor exit frame: ".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
        );
        let name = Self::property_name(this);
        let holder = ApiAccessorExitFrame::holder(this as *const ApiAccessorExitFrame);
        StringStream::add_with_args_name(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(holder=%o, name=%o)\n".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            holder,
            name,
        );
    }
}

impl ApiIndexedAccessorExitFrame {
    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        // These frames are not created yet.
        unreachable!()
    }
}

impl CommonFrame {
    /// Returns the address of the n'th expression stack element.
    pub unsafe fn get_expression_address(this: *const Self, n: i32) -> usize {
        let offset = StandardFrameConstants::EXPRESSIONS_OFFSET;
        StackFrame::fp(this as *const StackFrame)
            .wrapping_add(offset as usize)
            .wrapping_sub(n.wrapping_mul(SYSTEM_POINTER_SIZE) as usize)
    }
}

impl UnoptimizedJSFrame {
    pub unsafe fn get_expression_address(this: *const Self, n: i32) -> usize {
        let offset = UnoptimizedFrameConstants::EXPRESSIONS_OFFSET;
        StackFrame::fp(this as *const StackFrame)
            .wrapping_add(offset as usize)
            .wrapping_sub(n.wrapping_mul(SYSTEM_POINTER_SIZE) as usize)
    }
}

impl CommonFrame {
    /// Accessors.
    /// TODO(victorgomes): CommonFrames don't have context.
    pub unsafe fn context(this: *const Self) -> TaggedObject {
        TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(StackFrame::isolate(this as *const StackFrame))
                .undefined_value()
                .base
                .base
                .base,
        )
    }

    pub unsafe fn position(this: *const Self) -> i32 {
        let PairCodeTagged { first: code, second: code_offset } =
            StackFrame::lookup_code_and_offset(this as *const StackFrame);
        Code::source_position(code.arrow(), code_offset)
    }

    pub unsafe fn compute_expressions_count(this: *const Self) -> i32 {
        let base: usize = ((**(this as *const *const CommonFrameVtable)).get_expression_address)(this, 0);
        let limit = StackFrame::sp(this as *const StackFrame).wrapping_sub(SYSTEM_POINTER_SIZE as usize);
        // Include register-allocated locals in number of expressions.
        (base.wrapping_sub(limit) / SYSTEM_POINTER_SIZE as usize) as i32
    }

    pub unsafe fn compute_caller_state(this: *const Self, state: *mut StackFrameState) {
        (*state).fp = Self::caller_fp(this);
        if (*state).fp == NULL_ADDRESS {
            // An empty FP signals the first frame of a stack segment. The caller is
            // on a different stack, or is unbound (suspended stack).
            // DCHECK(isolate->wasm_stacks() != nullptr); // I.e., JSPI active
            return;
        }
        (*state).sp = StackFrame::caller_sp(this as *const StackFrame);
        (*state).pc_address = StackFrame::resolve_return_address_location(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize)
                as *mut usize,
        );
        (*state).callee_fp = StackFrame::fp(this as *const StackFrame);
        (*state).callee_pc = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        (*state).constant_pool_address = (StackFrame::fp(this as *const StackFrame)
            + CommonFrameConstants::CONSTANT_POOL_OFFSET as usize)
            as *mut usize;
    }

    /// Build a list with summaries for this frame including all inlined frames.
    /// The functions are ordered bottom-to-top (i.e. summaries.last() is the
    /// top-most activation; caller comes before callee).
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        // This should only be called on frames which override this method.
        unreachable!()
    }
}

pub unsafe fn visit_spill_slot(isolate: *mut Isolate, v: *mut RootVisitor, spill_slot: FullObjectSlot) {
    // Spill slots may contain compressed values in which case the upper
    // 32-bits will contain zeros. In order to simplify handling of such
    // slots in GC we decompress into a local variable, let the visitor
    // update it, and then compress back into the stack slot.
    //
    // When external code space is enabled the spill slot could contain both
    // InstructionStream and non-InstructionStream references, which have
    // different cage bases. So unconditional decompression of the value might
    // corrupt InstructionStream pointers. However, given that 1) the
    // InstructionStream pointers are never compressed by design (because
    //    otherwise we wouldn't know which cage base to apply for
    //    decompression, see respective DCHECKs in
    //    RelocInfo::target_object()),
    // 2) there's no need to update the upper part of the full pointer
    //    because if it was there then it'll stay the same,
    // we can avoid updating upper part of the spill slot if it already
    // contains full value.
    // TODO(v8:11880): Remove this special handling by enforcing builtins
    // to use CodeTs instead of InstructionStream objects.
    let value = *spill_slot.base.location();
    let compressed_value = value as u32;
    let is_compressed = value <= 0xFFFF_FFFF;
    if !has_smi_tag!(compressed_value) && is_compressed {
        let decompressed = V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(compressed_value);
        let local_slot = FullObjectSlot::with_ptr_ptr(&raw const decompressed);
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(local_slot),
        );
        // Restore compression. Generated code should be able to trust that
        // compressed spill slots remain compressed.
        *spill_slot.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(decompressed) as usize;
        return;
    }
    ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
        v,
        Root::StackRoots as i32,
        std::ptr::null::<i8>(),
        rt::same_bytes(spill_slot),
    );
}

pub unsafe fn visit_spill_slots(
    isolate: *mut Isolate,
    v: *mut RootVisitor,
    first_slot_offset: FullObjectSlot,
    tagged_slots: ConstVector<u8>,
) {
    let mut slot_offset = first_slot_offset;
    for mut bits in rt::values(tagged_slots.begin(), tagged_slots.end()) {
        while bits != 0 {
            let bit = count_trailing_zeros_u8(bits) as i32;
            bits &= !1i32.wrapping_shl(bit as u32) as u8;
            let spill_slot = slot_offset.base.add_u32(bit as u32);
            visit_spill_slot(isolate, v, spill_slot);
        }
        SlotBaseFullObjectSlot::add_assign::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut slot_offset.base, BITS_PER_BYTE as u32);
    }
}

pub unsafe fn visit_wasm_parameter_slot(v: *mut RootVisitor, param_slot: FullObjectSlot) {
    // Incoming Wasm parameter slots on the stack (or spilled by
    // WasmLiftoffSetupFrame / GenericWasmToJSWrapper before parameter processing)
    // may contain arbitrary upper 32 bits if an attacker redirected an indirect
    // call or passed an untagged value. Unconditionally treat the lower 32 bits
    // as a compressed tagged value and write back the sanitized 64-bit value.
    let compressed_value = *param_slot.base.location() as u32;
    if has_smi_tag!(compressed_value) {
        *param_slot.base.location() = compressed_value as usize;
        return;
    }
    let decompressed = V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(compressed_value);
    let local_slot = FullObjectSlot::with_ptr_ptr(&raw const decompressed);
    ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
        v,
        Root::StackRoots as i32,
        std::ptr::null::<i8>(),
        rt::same_bytes(local_slot),
    );
    *param_slot.base.location() = decompressed;
}

pub unsafe fn visit_wasm_parameter_slots(v: *mut RootVisitor, start: FullObjectSlot, end: FullObjectSlot) {
    let mut slot = start;
    while slot.base.lt(end.base) {
        visit_wasm_parameter_slot(v, slot);
        SlotBaseFullObjectSlot::inc_2(&raw mut slot.base);
    }
}

pub unsafe fn get_safepoint_entry_from_code_cache(
    isolate: *mut Isolate,
    inner_pointer: usize,
    entry: *mut InnerPointerToCodeCacheEntry,
) -> *mut SafepointEntry {
    if !InnerPointerToCodeCacheEntry::safepoint_is_initialized(entry) {
        rt::object!(
            table = SafepointTable::construct_with_isolate_gc_safe_code(
                isolate,
                inner_pointer,
                *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut (*entry).code)
            )
        );
        InnerPointerToCodeCacheEntry::to_safepoint(entry);
        SafepointEntry::copy_from(&raw mut (*entry).safepoint_entry, SafepointTable::find_entry(table, inner_pointer));
    }
    &raw mut (*entry).safepoint_entry
}

pub unsafe fn get_maglev_safepoint_entry_from_code_cache(
    isolate: *mut Isolate,
    inner_pointer: usize,
    entry: *mut InnerPointerToCodeCacheEntry,
) -> *mut MaglevSafepointEntry {
    if !InnerPointerToCodeCacheEntry::safepoint_is_initialized(entry) {
        InnerPointerToCodeCacheEntry::to_maglev_safepoint(entry);
        *(*entry).maglev_safepoint_entry() = MaglevSafepointTable::find_entry_isolate(
            isolate,
            *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut (*entry).code),
            inner_pointer,
        );
    }
    (*entry).maglev_safepoint_entry()
}

impl WasmFrame {
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        //  ===  WasmFrame ===
        //  +-------------------------+-----------------------------------------
        //  |   out_param n           |  <-- parameters_base / sp
        //  |       ...               |
        //  |   out_param 0           |  (these can be tagged or untagged)
        //  +-------------------------+-----------------------------------------
        //  |   spill_slot n          |  <-- parameters_limit                  ^
        //  |       ...               |                               spill_slot_space
        //  |   spill_slot 0          |                                        v
        //  +-------------------------+-----------------------------------------
        //  | WasmFeedback(*)         |  <-- frame_header_base                 ^
        //  |- - - - - - - - - - - - -|                                        |
        //  | WasmTrustedInstanceData |                                        |
        //  |- - - - - - - - - - - - -|                                        |
        //  |   Type Marker           |                                        |
        //  |- - - - - - - - - - - - -|                              frame_header_size
        //  | [Constant Pool]         |                                        |
        //  |- - - - - - - - - - - - -|                                        |
        //  | saved frame ptr         |  <-- fp                                |
        //  |- - - - - - - - - - - - -|                                        |
        //  |  return addr            |  <-- tagged_parameter_limit            v
        //  +-------------------------+-----------------------------------------
        //  |    in_param n           |
        //  |       ...               |
        //  |    in_param 0           |  <-- first_tagged_parameter_slot
        //  +-------------------------+-----------------------------------------
        //
        // (*) Only if compiled by Liftoff and with --wasm-inlining.

        let pair = WasmCodeManager::lookup_code_and_safepoint(
            get_wasm_code_manager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        );
        let wasm_code = pair.first;
        let safepoint_entry = pair.second;
        // Determine the fixed header and spill slot area size.
        // The last value in the frame header is the calling PC, which should
        // not be visited.
        let mut frame_header_size = WasmFrameConstants::FIXED_FRAME_SIZE_FROM_FP;
        if WasmCode::is_liftoff(wasm_code) && WasmCode::frame_has_feedback_slot(wasm_code) {
            // Frame has Wasm feedback slot.
            frame_header_size = frame_header_size.wrapping_add(SYSTEM_POINTER_SIZE);
        }
        let spill_slot_space = WasmCode::stack_slots(wasm_code)
            .wrapping_mul(SYSTEM_POINTER_SIZE)
            .wrapping_sub(frame_header_size.wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP));
        // Fixed frame slots.
        let frame_header_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(frame_header_size as usize),
        ));
        let frame_header_limit = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame) - CommonFrameConstants::CP_SLOT_SIZE as usize,
        ));
        // Visit parameters passed to the callee.
        // Frame layout without stack switching (stack grows upwards):
        //
        //         | callee      |
        //         | frame       |
        //         |-------------| <- sp()
        //         | out params  |
        //         |-------------| <- frame_header_base - spill_slot_space
        //         | spill slots |
        //         |-------------| <- frame_header_base
        //         | frame header|
        //         |-------------| <- fp()
        //
        // With stack-switching:
        //
        //        Secondary stack:      Central stack:
        //
        //                              | callee     |
        //                              | frame      |
        //                              |------------| <- sp()
        //                              | out params |
        //        |-------------|       |------------| <- maybe_stack_switch.target_sp
        //        | spill slots |
        //        |-------------| <- frame_header_base
        //        | frame header|
        //        |-------------| <- fp()
        //
        // The base (lowest address) of the outgoing stack parameters area is always
        // sp(), and the limit (highest address) is either {frame_header_base -
        // spill_slot_space} or {maybe_stack_switch.target_sp} depending on
        // stack-switching.
        let mut maybe_stack_switch = StackSwitchInfo::new();
        if !StackFrameIteratorBase::wasm_stack((*(this as *const StackFrame)).iterator).is_null() {
            maybe_stack_switch = *StackMemory::stack_switch_info(StackFrameIteratorBase::wasm_stack(
                (*(this as *const StackFrame)).iterator,
            ));
        }
        let parameters_limit = FullObjectSlot::with_ptr(
            if maybe_stack_switch.has_value()
                && maybe_stack_switch.source_fp == StackFrame::fp(this as *const StackFrame)
            {
                maybe_stack_switch.target_sp
            } else {
                frame_header_base.base.address().wrapping_sub(spill_slot_space as usize)
            },
        );
        let spill_space_end =
            FullObjectSlot::with_ptr(frame_header_base.base.address().wrapping_sub(spill_slot_space as usize));
        // Visit the rest of the parameters if they are tagged.
        let has_tagged_outgoing_params = !matches!(WasmCode::kind(wasm_code), WasmCodeKind::WasmFunction)
            && !matches!(WasmCode::kind(wasm_code), WasmCodeKind::WasmToCapiWrapper);
        if !StackFrame::in_fast_c_call(this as *const StackFrame) {
            if has_tagged_outgoing_params {
                let parameters_base =
                    FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
                ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                    v,
                    Root::StackRoots as i32,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(parameters_base),
                    rt::same_bytes(parameters_limit),
                );
            } else if matches!(WasmCode::kind(wasm_code), WasmCodeKind::WasmFunction)
                && StackFrame::callee_pc(this as *const StackFrame) != NULL_ADDRESS
            {
                // If a Wasm function calls a builtin with tagged stack parameters,
                // visit those parameters. (Calls to other Wasm functions or to
                // WasmToJsWrapperCSA have their tagged stack parameters visited by the
                // callee frame instead.)
                let builtin = OffHeapInstructionStream::try_lookup_code(
                    StackFrame::isolate(this as *const StackFrame),
                    StackFrame::callee_pc(this as *const StackFrame),
                );
                if Builtins::IsBuiltinId(builtin) {
                    let descriptor = Builtins::CallInterfaceDescriptorFor(builtin);
                    if bitand_4::<CallInterfaceDescriptorDataFlag, u32>(
                        descriptor.flags(),
                        CallInterfaceDescriptorDataFlag::NoStackScan,
                    )
                    .not_3()
                    {
                        let stack_params = descriptor.get_stack_parameter_count();
                        if stack_params > 0 {
                            let parameters_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(
                                this as *const StackFrame,
                            )));
                            ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                                v,
                                Root::StackRoots as i32,
                                std::ptr::null::<i8>(),
                                rt::same_bytes(parameters_base),
                                rt::same_bytes(parameters_base.base.add_u32(stack_params as u32)),
                            );
                        }
                    }
                }
            }
        }
        // Visit pointer spill slots and locals.
        if (*safepoint_entry).base.is_initialized() {
            visit_spill_slots(
                StackFrame::isolate(this as *const StackFrame),
                v,
                spill_space_end,
                SafepointEntry::tagged_slots(safepoint_entry),
            );
        }
        // Visit tagged parameters that have been passed to the function of this
        // frame. Conceptionally these parameters belong to the parent frame. However,
        // the exact count is only known by this frame (in the presence of tail calls,
        // this information cannot be derived from the call site).
        if WasmCode::num_tagged_parameter_slots(wasm_code) > 0 {
            let mut tagged_parameter_base =
                FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::caller_sp(this as *const StackFrame)));
            SlotBaseFullObjectSlot::add_assign::<{ SLOT_DATA_SIZE_USIZE }>(
                &raw mut tagged_parameter_base.base,
                WasmCode::first_tagged_parameter_slot(wasm_code) as u32,
            );
            let tagged_parameter_limit =
                tagged_parameter_base.base.add_u32(WasmCode::num_tagged_parameter_slots(wasm_code) as u32);
            visit_wasm_parameter_slots(v, tagged_parameter_base, tagged_parameter_limit);
        }
        // Visit the instance object.
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base),
            rt::same_bytes(frame_header_limit),
        );
    }
}

impl TypedFrame {
    pub unsafe fn iterate_params_of_generic_wasm_to_js_wrapper(this: *const Self, v: *mut RootVisitor) {
        let maybe_sig = *memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(WasmToJSWrapperConstants::SIGNATURE_OFFSET),
        );
        if maybe_sig == 0 || maybe_sig == usize::MAX {
            // The signature slot was reset after processing all incoming parameters.
            // We don't have to keep them alive anymore.
            return;
        }
        let sig = maybe_sig as *mut CanonicalSig as *const CanonicalSig;
        let mut allocator = LinkageLocationAllocator::new::<6, 6>(
            GP_PARAM_REGISTERS.p(),
            FP_PARAM_REGISTERS.p(),
            *SIMD128_PARAM_REGISTERS.p(),
            0,
        );
        // The first parameter is the instance data, which we don't have to scan. We
        // have to tell the LinkageLocationAllocator about it though.
        LinkageLocationAllocator::next(&raw mut allocator, MachineRepresentation::TaggedPointer);
        // Parameters are separated into two groups (first all untagged, then all
        // tagged parameters). Therefore we first have to iterate over the signature
        // first to process all untagged parameters, and afterwards we can scan the
        // tagged parameters.
        let mut has_tagged_param = false;
        let range = Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            let param = type_.base.machine_representation();
            // Skip tagged parameters (e.g. any-ref).
            if is_any_tagged(param) {
                has_tagged_param = true;
                continue;
            }
            if SYSTEM_POINTER_SIZE == 8 || !matches!(param, MachineRepresentation::Word64) {
                LinkageLocationAllocator::next(&raw mut allocator, param);
            } else {
                LinkageLocationAllocator::next(&raw mut allocator, MachineRepresentation::Word32);
                LinkageLocationAllocator::next(&raw mut allocator, MachineRepresentation::Word32);
            }
        }
        // End the untagged area, so tagged slots come after. This means, especially,
        // that tagged parameters should not fill holes in the untagged area.
        LinkageLocationAllocator::end_slot_area(&raw mut allocator);
        if !has_tagged_param {
            return;
        }
        let size_of_sig: usize = 1;
        let range_2 = Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            let param = type_.base.machine_representation();
            // Skip untagged parameters.
            if !is_any_tagged(param) {
                continue;
            }
            let l = LinkageLocationAllocator::next(&raw mut allocator, param);
            if l.is_register() {
                // Calculate the slot offset.
                let mut slot_offset: i32 = 0;
                // We have to do a reverse lookup in the kGPParamRegisters array. This
                // can be optimized if necessary.
                for i in 1..rt::len(GP_PARAM_REGISTERS.p()) {
                    if (*(GP_PARAM_REGISTERS.p() as *const Register).add(i)).base.code() as i32 == l.as_register() {
                        // The first register (the instance) does not get spilled.
                        slot_offset = i as i32 - 1;
                        break;
                    }
                }
                // Caller FP + return address + signature.
                let mut param_start_offset: usize = 2 + 1;
                let param_start = FullObjectSlot::with_ptr(
                    StackFrame::fp(this as *const StackFrame)
                        .wrapping_add(param_start_offset * SYSTEM_POINTER_SIZE as usize),
                );
                let tagged_slot = param_start.base.add_u32(slot_offset as u32);
                visit_wasm_parameter_slot(v, tagged_slot);
            } else {
                // Caller frame slots have negative indices and start at -1. Flip it
                // back to a positive offset (to be added to the frame's FP to find the
                // slot).
                let mut slot_offset = l.get_location().wrapping_neg().wrapping_sub(1);
                // Caller FP + return address + signature + spilled registers (without the
                // instance register).
                let slots_per_float64 = (DOUBLE_SIZE / SYSTEM_POINTER_SIZE) as usize;
                let mut param_start_offset: usize = rt::len(GP_PARAM_REGISTERS.p()) - 1
                    + rt::len(FP_PARAM_REGISTERS.p()) * slots_per_float64
                    + 2
                    + size_of_sig;
                // The wasm-to-js wrapper pushes all but the first gp parameter register
                // on the stack, so if the number of gp parameter registers is even, this
                // means that the wrapper pushed an odd number. In that case, and when the
                // size of a double on the stack is two words, then there is an alignment
                // word between the pushed gp registers and the pushed fp registers, so
                // that the whole spill area is double-size aligned.
                if rt::len(GP_PARAM_REGISTERS.p()) % 2 == 0 && SYSTEM_POINTER_SIZE != DOUBLE_SIZE {
                    param_start_offset = param_start_offset.wrapping_add(1);
                }
                let param_start = FullObjectSlot::with_ptr(
                    StackFrame::fp(this as *const StackFrame)
                        .wrapping_add(param_start_offset.wrapping_mul(SYSTEM_POINTER_SIZE as usize)),
                );
                let tagged_slot = param_start.base.add_u32(slot_offset as u32);
                visit_wasm_parameter_slot(v, tagged_slot);
            }
        }
    }

    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        //  ===  TypedFrame ===
        //  +-----------------+-----------------------------------------
        //  |   out_param n   |  <-- parameters_base / sp
        //  |       ...       |
        //  |   out_param 0   |
        //  +-----------------+-----------------------------------------
        //  |   spill_slot n  |  <-- parameters_limit          ^
        //  |       ...       |                          spill_slot_count
        //  |   spill_slot 0  |                                v
        //  +-----------------+-----------------------------------------
        //  |   Type Marker   |  <-- frame_header_base         ^
        //  |- - - - - - - - -|                                |
        //  | [Constant Pool] |                                |
        //  |- - - - - - - - -|                           FIXED_SLOT_COUNT
        //  | saved frame ptr |  <-- fp                        |
        //  |- - - - - - - - -|                                |
        //  |  return addr    |                                v
        //  +-----------------+-----------------------------------------

        // Find the code and compute the safepoint information. The pc is
        // unauthenticated when it comes from IsolateData, i.e. during a fast C call.
        let inner_pointer = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        let entry = InnerPointerToCodeCache::get_cache_entry(
            Isolate::inner_pointer_to_code_cache(StackFrame::isolate(this as *const StackFrame)),
            inner_pointer,
        );
        check!((*entry).code.base.base.base.base.base.has_value(), c"entry->code.has_value()");
        let code = *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut (*entry).code);
        let is_generic_wasm_to_js =
            GcSafeCode::is_builtin(code.arrow()) && GcSafeCode::builtin_id(code.arrow()) == builtin::WasmToJsWrapperCSA;
        // Optimized wasm-to-js frames map to the WasmFrame type.
        if is_generic_wasm_to_js {
            Self::iterate_params_of_generic_wasm_to_js_wrapper(this, v);
        }
        let safepoint_entry =
            get_safepoint_entry_from_code_cache(StackFrame::isolate(this as *const StackFrame), inner_pointer, entry);
        // Determine the fixed header and spill slot area size.
        let frame_header_size = TypedFrameConstants::FIXED_FRAME_SIZE_FROM_FP;
        let spill_slots_size = (GcSafeCode::stack_slots(code.arrow()) as i32)
            .wrapping_mul(SYSTEM_POINTER_SIZE)
            .wrapping_sub(frame_header_size + CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP);
        // Fixed frame slots.
        let frame_header_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(frame_header_size as usize),
        ));
        let frame_header_limit = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame) - CommonFrameConstants::CP_SLOT_SIZE as usize,
        ));
        let spill_slots_end =
            FullObjectSlot::with_ptr(frame_header_base.base.address().wrapping_sub(spill_slots_size as usize));
        // Visit the rest of the parameters. A fast C call has no outgoing parameters
        // to visit, and its sp() is unknown.
        if !StackFrame::in_fast_c_call(this as *const StackFrame)
            && CommonFrame::has_tagged_outgoing_params(this as *const CommonFrame, code)
        {
            // Parameters passed to the callee.

            // Frame layout without stack switching (stack grows upwards):
            //
            //         | callee      |
            //         | frame       |
            //         |-------------| <- sp()
            //         | out params  |
            //         |-------------| <- frame_header_base - spill_slot_space
            //         | spill slots |
            //         |-------------| <- frame_header_base
            //         | frame header|
            //         |-------------| <- fp()
            //
            // With stack-switching:
            //
            //        Secondary stack:      Central stack:
            //
            //                              | callee     |
            //                              | frame      |
            //                              |------------| <- sp()
            //                              | out params |
            //        |-------------|       |------------|
            //        | spill slots |       ^ maybe_stack_switch.target_sp
            //        |-------------| <- frame_header_base
            //        | frame header|
            //        |-------------| <- fp()
            //
            // The base (lowest address) of the outgoing stack parameters area is always
            // sp(), and the limit (highest address) is either {frame_header_base -
            // spill_slot_size} or {maybe_stack_switch.target_sp} depending on
            // stack-switching.
            let mut maybe_stack_switch = StackSwitchInfo::new();
            if !StackFrameIteratorBase::wasm_stack((*this).base.base.iterator).is_null() {
                maybe_stack_switch =
                    *StackMemory::stack_switch_info(StackFrameIteratorBase::wasm_stack((*this).base.base.iterator));
            }
            let parameters_limit = FullObjectSlot::with_ptr(
                if maybe_stack_switch.has_value()
                    && maybe_stack_switch.source_fp == StackFrame::fp(this as *const StackFrame)
                {
                    maybe_stack_switch.target_sp
                } else {
                    frame_header_base.base.address().wrapping_sub(spill_slots_size as usize)
                },
            );
            let parameters_base =
                FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                v,
                Root::StackRoots as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(parameters_base),
                rt::same_bytes(parameters_limit),
            );
        }
        // Visit pointer spill slots and locals.
        visit_spill_slots(
            StackFrame::isolate(this as *const StackFrame),
            v,
            spill_slots_end,
            SafepointEntry::tagged_slots(safepoint_entry),
        );
        // Visit fixed header region.
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base),
            rt::same_bytes(frame_header_limit),
        );
        // Visit the return address in the callee and incoming arguments.
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
    }
}

impl MaglevFrame {
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        //  ===  MaglevFrame ===
        //  +-----------------+-----------------------------------------
        //  |   out_param n   |  <-- parameters_base / sp
        //  |       ...       |
        //  |   out_param 0   |
        //  +-----------------+-----------------------------------------
        //  | pushed_double n |  <-- parameters_limit          ^
        //  |       ...       |                                |
        //  | pushed_double 0 |                                |
        //  +- - - - - - - - -+                     num_extra_spill_slots
        //  |   pushed_reg n  |                                |
        //  |       ...       |                                |
        //  |   pushed_reg 0  |  <-- pushed_register_base      v
        //  +-----------------+-----------------------------------------
        //  | untagged_slot n |                                ^
        //  |       ...       |                                |
        //  | untagged_slot 0 |                                |
        //  +- - - - - - - - -+                         spill_slot_count
        //  |  tagged_slot n  |                                |
        //  |       ...       |                                |
        //  |  tagged_slot 0  |                                v
        //  +-----------------+-----------------------------------------
        //  |      argc       |  <-- frame_header_base         ^
        //  |- - - - - - - - -|                                |
        //  |   JSFunction    |                                |
        //  |- - - - - - - - -|                                |
        //  |    Context      |                                |
        //  |- - - - - - - - -|                          FIXED_SLOT_COUNT
        //  | [Constant Pool] |                                |
        //  |- - - - - - - - -|                                |
        //  | saved frame ptr |  <-- fp                        |
        //  |- - - - - - - - -|                                |
        //  |  return addr    |                                v
        //  +-----------------+-----------------------------------------

        // Find the code and compute the safepoint information.
        let inner_pointer = StackFrame::pc(this as *const StackFrame);
        let entry = InnerPointerToCodeCache::get_cache_entry(
            Isolate::inner_pointer_to_code_cache(StackFrame::isolate(this as *const StackFrame)),
            inner_pointer,
        );
        check!((*entry).code.base.base.base.base.base.has_value(), c"entry->code.has_value()");
        let code = *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut (*entry).code);
        let maglev_safepoint_entry = *get_maglev_safepoint_entry_from_code_cache(
            StackFrame::isolate(this as *const StackFrame),
            inner_pointer,
            entry,
        );
        // Fixed frame slots.
        let mut frame_header_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_sub(StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP as usize),
        ));
        let frame_header_limit = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame) - CommonFrameConstants::CP_SLOT_SIZE as usize,
        ));
        // Determine spill slot area count.
        let tagged_slot_count = MaglevSafepointEntry::num_tagged_slots(&raw const maglev_safepoint_entry);
        let spill_slot_count =
            GcSafeCode::stack_slots(code.arrow()).wrapping_sub(StandardFrameConstants::FIXED_SLOT_COUNT as u32);
        // Visit the outgoing parameters if they are tagged.
        let parameters_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let parameters_limit = SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
            &mut SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
                &raw mut frame_header_base.base,
                spill_slot_count,
            ) as *mut FullObjectSlot as *mut SlotBaseFullObjectSlot,
            MaglevSafepointEntry::num_extra_spill_slots(&raw const maglev_safepoint_entry) as u32,
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(parameters_base),
            rt::same_bytes(parameters_limit),
        );
        // Maglev can also spill registers, tagged and untagged, just before making
        // a call. These are distinct from normal spill slots and live between the
        // normal spill slots and the pushed parameters. Some of these are tagged,
        // as indicated by the tagged register indexes, and should be visited too.
        if MaglevSafepointEntry::num_extra_spill_slots(&raw const maglev_safepoint_entry) > 0 {
            let mut pushed_register_base = SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
                &mut SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
                    &raw mut frame_header_base.base,
                    spill_slot_count,
                ) as *mut FullObjectSlot as *mut SlotBaseFullObjectSlot,
                1,
            );
            let mut tagged_register_indexes =
                MaglevSafepointEntry::tagged_register_indexes(&raw const maglev_safepoint_entry);
            while tagged_register_indexes != 0 {
                let index = count_trailing_zeros_u32(tagged_register_indexes) as i32;
                tagged_register_indexes &= !1i32.wrapping_shl(index as u32) as u32;
                let spill_slot = SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
                    &raw mut pushed_register_base.base,
                    index as u32,
                );
                visit_spill_slot(StackFrame::isolate(this as *const StackFrame), v, spill_slot);
            }
        }
        // Visit tagged spill slots.
        for i in 0..tagged_slot_count {
            let spill_slot = SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
                &mut SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut frame_header_base.base, 1)
                    as *mut FullObjectSlot as *mut SlotBaseFullObjectSlot,
                i,
            );
            visit_spill_slot(StackFrame::isolate(this as *const StackFrame), v, spill_slot);
        }
        // Visit fixed header region (the context and JSFunction), skipping the
        // argument count since it is stored untagged.
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base.base.add_u32(1)),
            rt::same_bytes(frame_header_limit),
        );
        // Visit the return address in the callee and incoming arguments.
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
    }

    pub unsafe fn get_innermost_function(this: *const Self) -> DirectHandle<JSFunction> {
        rt::temp!(t, FrameSummaries);
        OptimizedJSFrame::summarize(
            t.p(),
            this as *const OptimizedJSFrame,
            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
        );
        DirectHandle::from_handle(JavaScriptFrameSummary::function(FrameSummary::as_java_script(<SmallVector<
            FrameSummary,
            3,
        >>::back(
            &raw mut (*t.live()).frames,
        ))))
    }

    pub unsafe fn get_bytecode_offset_for_osr(this: *const Self) -> BytecodeOffset {
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let code = StackFrame::lookup_code(this as *const StackFrame);
        let data =
            OptimizedJSFrame::get_deoptimization_data(this as *const OptimizedJSFrame, code, &raw mut deopt_index);
        if deopt_index == SafepointEntryBase::NO_DEOPT_INDEX {
            check!(data.base.is_null(), c"data.is_null()");
            fatal!(c"Missing deoptimization information for OptimizedJSFrame::Summarize.");
        }
        rt::local!(
            it = DeoptimizationFrameTranslationIterator::construct(
                DeoptimizationData::frame_translation(data.arrow()),
                DeoptimizationData::translation_index(data.arrow(), deopt_index).value()
            )
        );
        // Search the innermost interpreter frame and get its bailout id. The
        // translation stores frames bottom up.
        let mut js_frames =
            DeoptTranslationIterator::enter_begin_opcode(it as *mut DeoptTranslationIterator).js_frame_count;
        let mut offset = BytecodeOffset::none();
        while js_frames > 0 {
            let frame = DeoptTranslationIterator::seek_next_js_frame(it as *mut DeoptTranslationIterator);
            js_frames -= 1;
            if is_translation_interpreter_frame_opcode(frame) {
                offset =
                    BytecodeOffset::new(DeoptTranslationIterator::next_operand(it as *mut DeoptTranslationIterator));
                DeoptTranslationIterator::skip_operands(
                    it as *mut DeoptTranslationIterator,
                    translation_opcode_operand_count(frame).wrapping_sub(1),
                );
            } else {
                DeoptTranslationIterator::skip_operands(
                    it as *mut DeoptTranslationIterator,
                    translation_opcode_operand_count(frame),
                );
            }
        }
        offset
    }
}

impl CommonFrame {
    pub unsafe fn has_tagged_outgoing_params(this: *const Self, code_lookup: Tagged<GcSafeCode>) -> bool {
        // With inlined JS-to-Wasm calls, we can be in an OptimizedJSFrame and
        // directly call a Wasm function from JavaScript. In this case the Wasm frame
        // is responsible for visiting incoming potentially tagged parameters.
        // (This is required for tail-call support: If the direct callee tail-called
        // another function which then caused a GC, the caller would not be able to
        // determine where there might be tagged parameters.)
        let wasm_callee = WasmCodeManager::lookup_code_isolate(
            get_wasm_code_manager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::callee_pc(this as *const StackFrame),
        );
        if !wasm_callee.is_null() {
            return false;
        }
        if is_wasm_to_js_wrapper_csa(StackFrame::callee_pc(this as *const StackFrame)) {
            return false;
        }
        GcSafeCode::has_tagged_outgoing_params(code_lookup.arrow())
    }
}

impl TurbofanStubWithContextFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> TaggedHeapObject {
        let mut code_lookup = Heap::gc_safe_try_find_code_for_inner_pointer(
            Isolate::heap(StackFrame::isolate(this as *const StackFrame)),
            StackFrame::pc(this as *const StackFrame),
        );
        if !code_lookup.base.base.base.base.base.has_value() {
            return TaggedHeapObject::new();
        }
        (*optional::<Tagged<GcSafeCode>>::value_mut(&raw mut code_lookup)).base
    }
}

impl CommonFrame {
    pub unsafe fn iterate_turbofan_js_optimized_frame(this: *const Self, v: *mut RootVisitor) {
        //  ===  TurbofanJSFrame ===
        //  +-----------------+-----------------------------------------
        //  |   out_param n   |  <-- parameters_base / sp
        //  |       ...       |
        //  |   out_param 0   |
        //  +-----------------+-----------------------------------------
        //  |   spill_slot n  | <-- parameters_limit           ^
        //  |       ...       |                          spill_slot_count
        //  |   spill_slot 0  |                                v
        //  +-----------------+-----------------------------------------
        //  |      argc       |  <-- frame_header_base         ^
        //  |- - - - - - - - -|                                |
        //  |   JSFunction    |                                |
        //  |- - - - - - - - -|                                |
        //  |    Context      |                                |
        //  |- - - - - - - - -|                           FIXED_SLOT_COUNT
        //  | [Constant Pool] |                                |
        //  |- - - - - - - - -|                                |
        //  | saved frame ptr |  <-- fp                        |
        //  |- - - - - - - - -|                                |
        //  |  return addr    |                                v
        //  +-----------------+-----------------------------------------

        // Find the code and compute the safepoint information.
        let inner_pointer = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        let entry = InnerPointerToCodeCache::get_cache_entry(
            Isolate::inner_pointer_to_code_cache(StackFrame::isolate(this as *const StackFrame)),
            inner_pointer,
        );
        check!((*entry).code.base.base.base.base.base.has_value(), c"entry->code.has_value()");
        let code = *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut (*entry).code);
        let safepoint_entry =
            get_safepoint_entry_from_code_cache(StackFrame::isolate(this as *const StackFrame), inner_pointer, entry);
        // Determine the fixed header and spill slot area size.
        let frame_header_size = StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP;
        let spill_slot_count =
            (GcSafeCode::stack_slots(code.arrow()) as i32).wrapping_sub(StandardFrameConstants::FIXED_SLOT_COUNT);
        // Fixed frame slots.
        let mut frame_header_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(frame_header_size as usize),
        ));
        let frame_header_limit = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame) - CommonFrameConstants::CP_SLOT_SIZE as usize,
        ));
        let parameters_limit = SlotBaseFullObjectSlot::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
            &raw mut frame_header_base.base,
            spill_slot_count as u32,
        );
        if !StackFrame::in_fast_c_call(this as *const StackFrame) {
            // Parameters passed to the callee.
            let parameters_base =
                FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
            // Visit the outgoing parameters if they are tagged.
            if Self::has_tagged_outgoing_params(this, code) {
                ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                    v,
                    Root::StackRoots as i32,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(parameters_base),
                    rt::same_bytes(parameters_limit),
                );
            }
        } else {
            // There are no outgoing parameters to visit for fast C calls.
        }
        // Spill slots are in the region ]frame_header_base, parameters_limit];
        // Visit pointer spill slots and locals.
        visit_spill_slots(
            StackFrame::isolate(this as *const StackFrame),
            v,
            parameters_limit,
            SafepointEntry::tagged_slots(safepoint_entry),
        );
        // Visit fixed header region (the context and JSFunction), skipping the
        // argument count since it is stored untagged.
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base.base.add_u32(1)),
            rt::same_bytes(frame_header_limit),
        );
        // Visit the return address in the callee and incoming arguments.
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
    }
}

impl TurbofanStubWithContextFrame {
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        CommonFrame::iterate_turbofan_js_optimized_frame(this as *const CommonFrame, v);
    }
}

impl TurbofanJSFrame {
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        CommonFrame::iterate_turbofan_js_optimized_frame(this as *const CommonFrame, v);
    }
}

impl StubFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> TaggedHeapObject {
        let mut code_lookup = Heap::gc_safe_try_find_code_for_inner_pointer(
            Isolate::heap(StackFrame::isolate(this as *const StackFrame)),
            StackFrame::pc(this as *const StackFrame),
        );
        if !code_lookup.base.base.base.base.base.has_value() {
            return TaggedHeapObject::new();
        }
        (*optional::<Tagged<GcSafeCode>>::value_mut(&raw mut code_lookup)).base
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found. Only
    /// TurboFan stub frames are supported.
    pub unsafe fn lookup_exception_handler_in_table(this: *mut Self) -> i32 {
        let PairCodeTagged { first: code, second: pc_offset } =
            StackFrame::lookup_code_and_offset(this as *const StackFrame);
        rt::local!(table = HandlerTable::construct(code));
        HandlerTable::lookup_return(table, pc_offset)
    }

    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        FrameSummaries::construct(ret);
        let _summaries = rt::guard(ret);
        let code = StackFrame::lookup_code(this as *const StackFrame);
        if !matches!(Code::kind(code.arrow()), CodeKind::BUILTIN) {
            core::mem::forget(_summaries);
            return;
        }
        // We skip most stub frames from stack traces, but a few builtins
        // specifically exist to pretend to be another builtin throwing an
        // exception.
        match Code::builtin_id(code.arrow()) {
            builtin::ThrowDataViewTypeError
            | builtin::ThrowDataViewDetachedError
            | builtin::ThrowDataViewOutOfBounds
            | builtin::ThrowIndexOfCalledOnNull
            | builtin::ThrowToLowerCaseCalledOnNull
            | builtin::WasmIntToString => {
                // When adding builtins here, also implement naming support for them.
                rt::local!(
                    summary = BuiltinFrameSummary::construct(
                        StackFrame::isolate(this as *const StackFrame),
                        Code::builtin_id(code.arrow())
                    )
                );
                <SmallVector<FrameSummary, 3>>::push_back_frame_summary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::from_builtin_frame_summary(*summary)).0,
                );
            }
            _ => {}
        }
        core::mem::forget(_summaries);
    }
}

impl JavaScriptFrame {
    /// Debugger access.
    pub unsafe fn set_parameter_value(this: *const Self, index: i32, value: TaggedObject) {
        check_le_2!(-1, index, c"-1 <= index");
        check!(index == -1 || (index as u32) < Self::get_actual_argument_count(this).max(((**(this as *const *const CommonFrameWithJSLinkageVtable)).compute_parameters_count)(this as *const CommonFrameWithJSLinkage)), c"index == -1 || static_cast<uint32_t>(index) < std::max(GetActualArgumentCount(), ComputeParametersCount())");
        *memory::<usize>(CommonFrameWithJSLinkage::get_parameter_slot(
            this as *const CommonFrameWithJSLinkage,
            index,
        )) = value.base.ptr();
    }

    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn is_constructor(this: *const Self) -> bool {
        CommonFrameWithJSLinkage::is_construct_frame(CommonFrame::caller_fp(this as *const CommonFrame))
    }
}

impl CommonFrameWithJSLinkage {
    pub unsafe fn unchecked_code(this: *const Self) -> TaggedHeapObject {
        JSFunction::code(
            ((**(this as *const *const CommonFrameWithJSLinkageVtable)).function)(this).arrow(),
            IsolateForSandbox::new::<Isolate>(StackFrame::isolate(this as *const StackFrame)),
        )
        .base
    }
}

impl TurbofanJSFrame {
    pub unsafe fn compute_parameters_count(this: *const Self) -> u32 {
        if matches!(
            GcSafeCode::kind(StackFrame::gc_safe_lookup_code(this as *const StackFrame).arrow()),
            CodeKind::BUILTIN
        ) {
            let argc = *memory::<isize>(
                StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize),
            ) as u32;
            argc.wrapping_sub(kJSArgcReceiverSlots as u32)
        } else {
            CommonFrameWithJSLinkage::compute_parameters_count(this as *const CommonFrameWithJSLinkage)
        }
    }
}

impl JavaScriptFrame {
    pub unsafe fn get_caller_stack_pointer(this: *const Self) -> usize {
        StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize)
    }

    /// Return a list with {SharedFunctionInfo} objects of this frame.
    pub unsafe fn get_functions(this: *const Self, functions: *mut VectorSharedFunctionInfoTaggedAllocator) {
        VectorSharedFunctionInfoTaggedAllocator::push_back_move_move(
            functions,
            JSFunction::shared(Self::function(this).arrow()),
        );
    }

    pub unsafe fn get_functions_handle(this: *const Self, functions: *mut VectorSharedFunctionInfoHandleAllocator) {
        rt::scoped!(
            VectorSharedFunctionInfoTaggedAllocator,
            raw_functions = VectorSharedFunctionInfoTaggedAllocator::new()
        );
        ((**(this as *const *const JavaScriptFrameVtable)).get_functions)(this, &raw mut raw_functions);
        let isolate = Isolate::Current();
        for raw_function in rt::each(
            VectorSharedFunctionInfoTaggedAllocator::begin(&raw mut raw_functions).__i,
            VectorSharedFunctionInfoTaggedAllocator::end(&raw mut raw_functions).__i,
        ) {
            VectorSharedFunctionInfoHandleAllocator::push_back_move_move(
                functions,
                Handle::<SharedFunctionInfo>::with_object(*raw_function, isolate),
            );
        }
    }

    /// Returns {AbstractCode, code offset} pair for this frame's PC value.
    pub unsafe fn get_active_code_and_offset(this: *const Self) -> TupleI32 {
        let mut code_offset: i32 = 0;
        let abstract_code: Tagged<AbstractCode> = if StackFrame::is_interpreted(this as *const StackFrame) {
            let iframe = InterpretedFrame::cast_2(this as *const StackFrame);
            code_offset = InterpretedFrame::get_bytecode_offset(iframe);
            cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
                UnoptimizedJSFrame::get_bytecode_array(iframe as *const UnoptimizedJSFrame),
            )
        } else if StackFrame::is_baseline(this as *const StackFrame) {
            // TODO(pthier): AbstractCode should fully support Baseline code.
            let baseline_frame = BaselineFrame::cast_2(this as *const StackFrame);
            code_offset = BaselineFrame::get_bytecode_offset(baseline_frame);
            cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
                UnoptimizedJSFrame::get_bytecode_array(baseline_frame as *const UnoptimizedJSFrame),
            )
        } else {
            let PairCodeTagged { first: code, second: pc_offset } =
                StackFrame::lookup_code_and_offset(this as *const StackFrame);
            cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(code)
        };
        TupleI32::with_u(abstract_code, code_offset)
    }
}

impl CommonFrameWithJSLinkage {
    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn is_constructor(this: *const Self) -> bool {
        Self::is_construct_frame(CommonFrame::caller_fp(this as *const CommonFrame))
    }

    /// Summarize Frame
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let PairGcSafeCode { first: gcsafe_code, second: offset } =
            StackFrame::gc_safe_lookup_code_and_offset(this as *const StackFrame);
        let code = DirectHandle::<Code>::with_object(
            trusted_cast::<Tagged<GcSafeCode>, Tagged<Code>, Code, GcSafeCode>(gcsafe_code),
            StackFrame::isolate(this as *const StackFrame),
        );
        if matches!(Code::kind(code.arrow().arrow().arrow()), CodeKind::BUILTIN)
            && Code::builtin_id(code.arrow().arrow().arrow()) == builtin::WasmMethodWrapper
        {
            // Skip generated method wrappers, they are not useful to see in traces.
            *ret = rt::zeroed!(FrameSummaries);
            FrameSummaries::construct(ret);
            return;
        }
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                StackFrame::isolate(this as *const StackFrame),
                Self::receiver(this),
                ((**(this as *const *const CommonFrameWithJSLinkageVtable)).function)(this),
                cast::<DirectHandle<Code>, DirectHandle<AbstractCode>, AbstractCode, Code>(code).deref(),
                offset,
                ((**(this as *const *const CommonFrameWithJSLinkageVtable)).is_constructor)(this)
            )
        );
        FrameSummaries::construct_with_summary(
            ret,
            &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
        );
    }
}

impl JavaScriptFrame {
    /// Accessors.
    pub unsafe fn function(this: *const Self) -> Tagged<JSFunction> {
        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(Self::function_slot_object(this))
    }

    pub unsafe fn unchecked_function(this: *const Self) -> TaggedObject {
        // During deoptimization of an optimized function, we may have yet to
        // materialize some closures on the stack. The arguments marker object
        // marks this case.
        Self::function_slot_object(this)
    }
}

impl CommonFrameWithJSLinkage {
    /// Access the parameters.
    pub unsafe fn receiver(this: *const Self) -> TaggedObject {
        // TODO(cbruni): document this better
        Self::get_parameter(this, -1)
    }
}

impl JavaScriptFrame {
    pub unsafe fn context(this: *const Self) -> TaggedObject {
        let offset = StandardFrameConstants::CONTEXT_OFFSET;
        let maybe_result = TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        ));
        maybe_result
    }

    pub unsafe fn script(this: *const Self) -> Tagged<Script> {
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            JSFunction::shared(Self::function(this).arrow()).arrow(),
        ))
    }
}

impl CommonFrameWithJSLinkage {
    /// Lookup exception handler for current {pc}, returns -1 if none found. Also
    /// returns data associated with the handler site specific to the frame type:
    ///  - OptimizedJSFrame  : Data is not used and will not return a value.
    ///  - UnoptimizedJSFrame: Data is the register index holding the context.
    pub unsafe fn lookup_exception_handler_in_table(
        this: *mut Self,
        stack_depth: *mut i32,
        prediction: *mut CatchPrediction,
    ) -> i32 {
        -1
    }
}

impl JavaScriptFrame {
    pub unsafe fn print_function_and_offset(
        isolate: *mut Isolate,
        function: Tagged<JSFunction>,
        code: Tagged<AbstractCode>,
        code_offset: i32,
        file: *mut IOFILE,
        print_line_number: bool,
    ) {
        print_f_io_file(
            file,
            c"%s".as_ptr(),
            rt::va!(code_kind_to_marker(
                AbstractCode::kind(code.arrow()),
                AbstractCode::is_context_specialized(code.arrow()),
                AbstractCode::osr_offset(code.arrow())
            )),
        );
        JSFunction::print_name(function.arrow(), file);
        print_f_io_file(file, c"+%d".as_ptr(), rt::va!(code_offset));
        if print_line_number {
            let shared = JSFunction::shared(function.arrow());
            let source_pos = AbstractCode::source_position(code.arrow(), isolate, code_offset);
            let maybe_script = TaggedObject::from_tagged_impl(SharedFunctionInfo::script(shared.arrow()).base);
            if is_script(maybe_script) {
                let script = cast::<TaggedObject, Tagged<Script>, Script, Object>(maybe_script);
                let line = Script::get_line_number(script.arrow(), source_pos).wrapping_add(1);
                let script_name_raw = Script::name(script.arrow());
                if is_string(script_name_raw) {
                    let script_name =
                        cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow()));
                    rt::scoped!(
                        UniquePtrI8Array,
                        c_script_name = String::to_c_string(script_name.arrow(), std::ptr::null_mut::<usize>())
                    );
                    print_f_io_file(file, c" at %s:%d".as_ptr(), rt::va!(c_script_name.get(), line));
                } else {
                    print_f_io_file(file, c" at <unknown>:%d".as_ptr(), rt::va!(line));
                }
            } else {
                print_f_io_file(file, c" at <unknown>:<unknown>".as_ptr(), rt::va!());
            }
        }
    }

    pub unsafe fn print_top(isolate: *mut Isolate, file: *mut IOFILE, print_args: bool, print_line_number: bool) {
        // constructor calls
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        while !JavaScriptStackFrameIterator::done(it) {
            if StackFrame::is_javascript(JavaScriptStackFrameIterator::frame(it) as *const StackFrame) {
                let frame = JavaScriptStackFrameIterator::frame(it);
                if Self::is_constructor(frame) {
                    print_f_io_file(file, c"new ".as_ptr(), rt::va!());
                }
                let function: Tagged<JSFunction> = Self::function(frame);
                let (code, code_offset) = Self::get_active_code_and_offset(frame).parts();
                Self::print_function_and_offset(isolate, function, code, code_offset, file, print_line_number);
                if print_args {
                    // function arguments
                    // (we are intentionally only printing the actually
                    // supplied parameters, not all parameters required)
                    print_f_io_file(file, c"(this=".as_ptr(), rt::va!());
                    short_print(CommonFrameWithJSLinkage::receiver(frame as *const CommonFrameWithJSLinkage), file);
                    let length: u32 = ((**(frame as *const *const CommonFrameWithJSLinkageVtable))
                        .compute_parameters_count)(
                        frame as *const CommonFrameWithJSLinkage
                    );
                    for i in 0..length {
                        print_f_io_file(file, c", ".as_ptr(), rt::va!());
                        short_print(
                            CommonFrameWithJSLinkage::get_parameter(frame as *const CommonFrameWithJSLinkage, i as i32),
                            file,
                        );
                    }
                    print_f_io_file(file, c")".as_ptr(), rt::va!());
                }
                break;
            }
            JavaScriptStackFrameIterator::advance(it);
        }
    }

    pub unsafe fn collect_function_and_offset_for_ic_stats(
        isolate: *mut Isolate,
        function: Tagged<JSFunction>,
        code: Tagged<AbstractCode>,
        code_offset: i32,
    ) {
        let ic_stats = ICStats::instance();
        let ic_info = ICStats::current(ic_stats);
        let shared = JSFunction::shared(function.arrow());
        (*ic_info).function_name =
            ICStats::get_or_cache_function_name(ic_stats, IsolateForSandbox::new::<Isolate>(isolate), function);
        (*ic_info).script_offset = code_offset;
        let source_pos = AbstractCode::source_position(code.arrow(), isolate, code_offset);
        let maybe_script = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script_with_acquire_load_tag(shared.arrow(), ACQUIRE_LOAD).base,
        );
        if is_script(maybe_script) {
            let script = cast::<TaggedObject, Tagged<Script>, Script, Object>(maybe_script);
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info(script.arrow(), source_pos, &raw mut info, OffsetFlag::WithOffset);
            (*ic_info).line_num = info.line.wrapping_add(1);
            (*ic_info).column_num = info.column.wrapping_add(1);
            (*ic_info).script_name = ICStats::get_or_cache_script_name(ic_stats, script);
        }
    }
}

impl CommonFrameWithJSLinkage {
    pub unsafe fn get_parameter(this: *const Self, index: i32) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(Self::get_parameter_slot(this, index)))
    }

    pub unsafe fn compute_parameters_count(this: *const Self) -> u32 {
        // Use the (trusted) parameter count from the Bytecode or Code object.
        let parameter_count: u32;
        if StackFrame::is_unoptimized_js(this as *const StackFrame) {
            parameter_count = BytecodeArray::parameter_count_without_receiver(
                UnoptimizedJSFrame::get_bytecode_array(UnoptimizedJSFrame::cast_2(this as *const StackFrame)).arrow(),
            ) as u32;
        } else {
            let code = StackFrame::gc_safe_lookup_code(this as *const StackFrame);
            parameter_count = GcSafeCode::parameter_count_without_receiver(code.arrow()) as u32;
            let _cmp = cmp_ne_impl_u16(GcSafeCode::parameter_count(code.arrow()), kDontAdaptArgumentsSentinel);
            rt::check!(_cmp, v8_fatal, c"code->parameter_count() != kDontAdaptArgumentsSentinel");
        }
        parameter_count
    }
}

impl JavaScriptFrame {
    pub unsafe fn get_actual_argument_count(this: *const Self) -> u32 {
        let argc = *memory::<isize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize),
        ) as u32;
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }
}

impl JavaScriptBuiltinContinuationFrame {
    pub unsafe fn function(this: *const Self) -> Tagged<JSFunction> {
        let offset = BuiltinContinuationFrameConstants::FUNCTION_OFFSET;
        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        )))
    }

    pub unsafe fn compute_parameters_count(this: *const Self) -> u32 {
        // Assert that the first allocatable register is also the argument count
        // register.
        let argc_object = TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(BuiltinContinuationFrameConstants::ARG_C_OFFSET as usize),
        ));
        let argc = Smi::to_uint(argc_object);
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }

    pub unsafe fn get_sp_to_fp_delta(this: *const Self) -> isize {
        let height_slot = StackFrame::fp(this as *const StackFrame)
            .wrapping_add(BuiltinContinuationFrameConstants::FRAME_S_PTO_FP_DELTA_AT_DEOPTIMIZE as usize);
        let height =
            Smi::to_int(TaggedObject::from_tagged_impl(TaggedSmi::with_ptr(*memory::<usize>(height_slot)).base))
                as isize;
        height
    }

    pub unsafe fn context(this: *const Self) -> TaggedObject {
        TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(BuiltinContinuationFrameConstants::BUILTIN_CONTEXT_OFFSET as usize),
        ))
    }
}

impl JavaScriptBuiltinContinuationWithCatchFrame {
    /// Patch in the exception object at the appropriate location into the stack
    /// frame.
    pub unsafe fn set_exception(this: *mut Self, exception: TaggedObject) {
        let argc: u32 = JavaScriptBuiltinContinuationFrame::compute_parameters_count(
            this as *const JavaScriptBuiltinContinuationFrame,
        );
        let exception_argument_slot = StackFrame::fp(this as *const StackFrame)
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
            .wrapping_add((argc as usize).wrapping_sub(1).wrapping_mul(SYSTEM_POINTER_SIZE as usize));
        // Only allow setting exception if previous value was the hole.
        let _cmp = cmp_eq_impl_the_hole(
            ReadOnlyRoots::from_isolate(StackFrame::isolate(this as *const StackFrame)).the_hole_value(),
            TaggedObject::with_o(*memory::<usize>(exception_argument_slot)),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"ReadOnlyRoots(isolate()).the_hole_value() == Tagged<Object>(Memory<Address>(exception_argument_slot))"
        );
        *memory::<usize>(exception_argument_slot) = exception.base.ptr();
    }
}

impl JavaScriptFrameSummary {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: TaggedObject,
        function: Tagged<JSFunction>,
        abstract_code: Tagged<AbstractCode>,
        code_offset: i32,
        is_constructor: bool,
    ) {
        *(this as *mut FrameSummaryBase) = FrameSummaryBase::new(isolate, FrameSummaryKind::JAVASCRIPT);
        (*this).receiver = Handle::<Object>::with_object_object(receiver, isolate);
        (*this).function = Handle::<JSFunction>::with_object(function, isolate);
        (*this).abstract_code = Handle::<AbstractCode>::with_object(abstract_code, isolate);
        (*this).code_offset = code_offset;
        (*this).is_constructor = is_constructor;
    }
}

impl FrameSummary {
    pub unsafe fn ensure_source_positions_available(this: *mut Self) {
        if Self::is_java_script(this) {
            JavaScriptFrameSummary::ensure_source_positions_available((*this).javascript_summary());
        }
    }

    pub unsafe fn are_source_positions_available(this: *const Self) -> bool {
        if Self::is_java_script(this) {
            return JavaScriptFrameSummary::are_source_positions_available((*this).javascript_summary());
        }
        true
    }
}

impl JavaScriptFrameSummary {
    pub unsafe fn ensure_source_positions_available(this: *mut Self) {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(Self::function(this).arrow().arrow()),
            (*this).base.isolate(),
        );
        SharedFunctionInfo::ensure_source_positions_available((*this).base.isolate(), shared);
    }

    pub unsafe fn are_source_positions_available(this: *const Self) -> bool {
        if !(*V8_FLAGS.p()).enable_lazy_source_positions.to_bool() {
            return true;
        }
        let sfi = JSFunction::shared(Self::function(this).arrow().arrow());
        SharedFunctionInfo::has_bytecode_array(sfi.arrow())
            && BytecodeArray::has_source_position_table(
                SharedFunctionInfo::get_bytecode_array_isolate(sfi.arrow(), (*this).base.isolate()).arrow(),
            )
    }

    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool {
        SharedFunctionInfo::is_subject_to_debugging(JSFunction::shared(Self::function(this).arrow().arrow()).arrow())
    }

    pub unsafe fn source_position(this: *const Self) -> i32 {
        AbstractCode::source_position(
            Self::abstract_code(this).arrow().arrow(),
            (*this).base.isolate(),
            Self::code_offset(this),
        )
    }

    pub unsafe fn source_statement_position(this: *const Self) -> i32 {
        AbstractCode::source_statement_position(
            Self::abstract_code(this).arrow().arrow(),
            (*this).base.isolate(),
            Self::code_offset(this),
        )
    }

    pub unsafe fn script(this: *const Self) -> Handle<Object> {
        Handle::from_handle::<HeapObject>(handle::<TaggedHeapObject, HeapObject>(
            SharedFunctionInfo::script(JSFunction::shared((*this).function.arrow().arrow()).arrow()),
            (*this).base.isolate(),
        ))
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
            JSFunction::native_context((*this).function.arrow().arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn create_stack_frame_info(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared((*this).function.arrow().arrow()),
            (*this).base.isolate(),
        );
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared.arrow().arrow().arrow(),
            )),
            (*this).base.isolate(),
        );
        let mut function_name = JSFunction::get_debug_name(
            (*this).base.isolate(),
            DirectHandle::<JSFunction>::from_handle((*this).function),
            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
        );
        if String::length(function_name.arrow().arrow().arrow()) == 0 && Script::is_eval(script.arrow().arrow().arrow())
        {
            function_name = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::eval_string::<Isolate>(
                    Isolate::factory((*this).base.isolate()) as *mut FactoryBase<Factory>
                ),
            );
        }
        let bytecode_offset = Self::code_offset(this);
        if bytecode_offset == FUNCTION_ENTRY_BYTECODE_OFFSET {
            // For the special function entry bytecode offset (-1), which signals
            // that the stack trace was captured while the function entry was
            // executing (i.e. during the interrupt check), we cannot store this
            // sentinel in the bit field, so we just eagerly lookup the source
            // position within the script.
            SharedFunctionInfo::ensure_source_positions_available((*this).base.isolate(), shared);
            let source_position = AbstractCode::source_position(
                Self::abstract_code(this).arrow().arrow(),
                (*this).base.isolate(),
                bytecode_offset,
            );
            return Factory::new_stack_frame_info(
                Isolate::factory((*this).base.isolate()),
                DirectHandleScript::from_direct_handle_script(script),
                source_position,
                function_name,
                Self::is_constructor(this),
            );
        }
        Factory::new_stack_frame_info(
            Isolate::factory((*this).base.isolate()),
            DirectHandleScript::from_direct_handle_shared_function_info(shared),
            bytecode_offset,
            function_name,
            Self::is_constructor(this),
        )
    }
}

impl WasmFrameSummary {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        instance_data: Handle<WasmTrustedInstanceData>,
        code: *mut WasmCode,
        byte_offset: i32,
        function_index: i32,
    ) {
        *(this as *mut FrameSummaryBase) = FrameSummaryBase::new(isolate, FrameSummaryKind::WASM);
        (*this).instance_data = instance_data;
        (*this).code = code;
        (*this).byte_offset = byte_offset;
        (*this).function_index = function_index;
    }

    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        Handle::from_handle::<JSGlobalProxy>(Isolate::global_proxy((*this).base.isolate()))
    }

    pub unsafe fn function_index(this: *const Self) -> u32 { (*this).function_index as u32 }

    pub unsafe fn source_position(this: *const Self) -> i32 {
        let module = WasmTrustedInstanceData::module(Self::wasm_trusted_instance_data(this).arrow().arrow().arrow());
        get_source_position(module, Self::function_index(this), Self::code_offset(this) as u32)
    }

    pub unsafe fn script(this: *const Self) -> Handle<Script> {
        handle::<Tagged<Script>, Script>(
            WasmModuleObject::script(
                WasmInstanceObject::module_object(Self::wasm_instance(this).arrow().arrow().arrow()).arrow(),
            ),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn wasm_instance(this: *const Self) -> DirectHandle<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(
            WasmTrustedInstanceData::has_instance_object((*this).instance_data.arrow().arrow()),
            c"instance_data_->has_instance_object()"
        );
        direct_handle_tagged::<Tagged<WasmInstanceObject>, WasmInstanceObject>(
            WasmTrustedInstanceData::instance_object((*this).instance_data.arrow().arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
            WasmTrustedInstanceData::native_context(Self::wasm_trusted_instance_data(this).arrow().arrow().arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn create_stack_frame_info(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let function_name = get_wasm_function_debug_name(
            (*this).base.isolate(),
            DirectHandle::<WasmTrustedInstanceData>::from_handle((*this).instance_data),
            Self::function_index(this),
        );
        Factory::new_stack_frame_info(
            Isolate::factory((*this).base.isolate()),
            DirectHandleScript::from_handle_script(Self::script(this)),
            Self::source_position(this),
            function_name,
            false,
        )
    }
}

impl WasmInlinedFrameSummary {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        instance_data: Handle<WasmTrustedInstanceData>,
        function_index: i32,
        op_wire_bytes_offset: i32,
    ) {
        *(this as *mut FrameSummaryBase) = FrameSummaryBase::new(isolate, FrameSummaryKind::WASM_INLINED);
        (*this).instance_data = instance_data;
        (*this).function_index = function_index;
        (*this).op_wire_bytes_offset = op_wire_bytes_offset;
    }

    pub unsafe fn wasm_instance(this: *const Self) -> DirectHandle<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(
            WasmTrustedInstanceData::has_instance_object((*this).instance_data.arrow().arrow()),
            c"instance_data_->has_instance_object()"
        );
        direct_handle_tagged::<Tagged<WasmInstanceObject>, WasmInstanceObject>(
            WasmTrustedInstanceData::instance_object((*this).instance_data.arrow().arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        Handle::from_handle::<JSGlobalProxy>(Isolate::global_proxy((*this).base.isolate()))
    }

    pub unsafe fn function_index(this: *const Self) -> u32 { (*this).function_index as u32 }

    pub unsafe fn source_position(this: *const Self) -> i32 {
        let module = WasmTrustedInstanceData::module((*this).instance_data.arrow().arrow());
        get_source_position(module, Self::function_index(this), Self::code_offset(this) as u32)
    }

    pub unsafe fn script(this: *const Self) -> Handle<Script> {
        handle::<Tagged<Script>, Script>(
            WasmModuleObject::script(
                WasmInstanceObject::module_object(Self::wasm_instance(this).arrow().arrow().arrow()).arrow(),
            ),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
            WasmTrustedInstanceData::native_context(Self::wasm_trusted_instance_data(this).arrow().arrow().arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn create_stack_frame_info(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let function_name = get_wasm_function_debug_name(
            (*this).base.isolate(),
            DirectHandle::<WasmTrustedInstanceData>::from_handle((*this).instance_data),
            Self::function_index(this),
        );
        Factory::new_stack_frame_info(
            Isolate::factory((*this).base.isolate()),
            DirectHandleScript::from_handle_script(Self::script(this)),
            Self::source_position(this),
            function_name,
            false,
        )
    }
}

impl BuiltinFrameSummary {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, builtin: Builtin) {
        *(this as *mut FrameSummaryBase) = FrameSummaryBase::new(isolate, FrameSummaryKind::BUILTIN);
        (*this).builtin = builtin;
    }

    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
            (*(this as *const FrameSummaryBase)).isolate(),
        )
            as *mut FactoryBase<Factory>))
    }

    pub unsafe fn script(this: *const Self) -> Handle<Object> {
        Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
            (*(this as *const FrameSummaryBase)).isolate(),
        )
            as *mut FactoryBase<Factory>))
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        DirectHandle::from_handle(Isolate::native_context((*(this as *const FrameSummaryBase)).isolate()))
    }

    pub unsafe fn create_stack_frame_info(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let name_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory((*(this as *const FrameSummaryBase)).isolate()) as *mut FactoryBase<Factory>,
            Builtins::NameForStackTrace((*(this as *const FrameSummaryBase)).isolate(), (*this).builtin),
            AllocationType::Young,
        ));
        Factory::new_stack_frame_info(
            Isolate::factory((*(this as *const FrameSummaryBase)).isolate()),
            DirectHandleScript::from_handle_script(cast::<Handle<Object>, Handle<Script>, Script, Object>(
                Self::script(this),
            )),
            (*this).source_position(),
            name_str,
            false,
        )
    }
}

impl FrameSummary {
    pub unsafe fn destroy(this: *mut Self) {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => {}
            FrameSummaryKind::BUILTIN => {}
            FrameSummaryKind::WASM => {}
            FrameSummaryKind::WASM_INLINED => {}
        }
    }
}

impl Destroy<(), (), (), 0, 0, 0> for FrameSummary {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FrameSummary::destroy(this) }
}

impl FrameSummary {
    pub unsafe fn get_innermost(ret: *mut Self, frame: *const CommonFrame) {
        rt::local!(summaries, FrameSummaries);
        ((**(frame as *const *const CommonFrameVtable)).summarize)(
            summaries,
            frame,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::from_move(true)),
        );
        let _summaries = rt::guard(summaries);
        *ret = *<SmallVector<Self, 3>>::back(&raw mut (*summaries).frames);
    }

    pub unsafe fn get(ret: *mut Self, frame: *const CommonFrame, index: i32) {
        rt::local!(summaries, FrameSummaries);
        ((**(frame as *const *const CommonFrameVtable)).summarize)(
            summaries,
            frame,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::from_move(true)),
        );
        let _summaries = rt::guard(summaries);
        *ret = *<SmallVector<Self, 3>>::index(&raw mut (*summaries).frames, index as usize);
    }

    /// Dispatched accessors.
    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => JavaScriptFrameSummary::receiver((*this).javascript_summary()),
            FrameSummaryKind::WASM => WasmFrameSummary::receiver((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => WasmInlinedFrameSummary::receiver((*this).wasm_inlined_summary()),
            FrameSummaryKind::BUILTIN => BuiltinFrameSummary::receiver((*this).builtin_summary()),
        }
    }

    pub unsafe fn code_offset(this: *const Self) -> i32 {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => JavaScriptFrameSummary::code_offset((*this).javascript_summary()),
            FrameSummaryKind::WASM => WasmFrameSummary::code_offset((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => WasmInlinedFrameSummary::code_offset((*this).wasm_inlined_summary()),
            FrameSummaryKind::BUILTIN => (*(*this).builtin_summary()).code_offset(),
        }
    }

    pub unsafe fn is_constructor(this: *const Self) -> bool {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => JavaScriptFrameSummary::is_constructor((*this).javascript_summary()),
            FrameSummaryKind::WASM => WasmFrameSummary::is_constructor((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => WasmInlinedFrameSummary::is_constructor((*this).wasm_inlined_summary()),
            FrameSummaryKind::BUILTIN => (*(*this).builtin_summary()).is_constructor(),
        }
    }

    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => {
                JavaScriptFrameSummary::is_subject_to_debugging((*this).javascript_summary())
            }
            FrameSummaryKind::WASM => WasmFrameSummary::is_subject_to_debugging((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => {
                WasmInlinedFrameSummary::is_subject_to_debugging((*this).wasm_inlined_summary())
            }
            FrameSummaryKind::BUILTIN => (*(*this).builtin_summary()).is_subject_to_debugging(),
        }
    }

    pub unsafe fn script(this: *const Self) -> Handle<Object> {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => JavaScriptFrameSummary::script((*this).javascript_summary()),
            FrameSummaryKind::WASM => {
                Handle::<Object>::from_handle::<Script>(WasmFrameSummary::script((*this).wasm_summary()))
            }
            FrameSummaryKind::WASM_INLINED => {
                Handle::<Object>::from_handle::<Script>(WasmInlinedFrameSummary::script((*this).wasm_inlined_summary()))
            }
            FrameSummaryKind::BUILTIN => BuiltinFrameSummary::script((*this).builtin_summary()),
        }
    }

    pub unsafe fn source_position(this: *const Self) -> i32 {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => JavaScriptFrameSummary::source_position((*this).javascript_summary()),
            FrameSummaryKind::WASM => WasmFrameSummary::source_position((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => WasmInlinedFrameSummary::source_position((*this).wasm_inlined_summary()),
            FrameSummaryKind::BUILTIN => (*(*this).builtin_summary()).source_position(),
        }
    }

    pub unsafe fn source_statement_position(this: *const Self) -> i32 {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => {
                JavaScriptFrameSummary::source_statement_position((*this).javascript_summary())
            }
            FrameSummaryKind::WASM => WasmFrameSummary::source_statement_position((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => {
                WasmInlinedFrameSummary::source_statement_position((*this).wasm_inlined_summary())
            }
            FrameSummaryKind::BUILTIN => (*(*this).builtin_summary()).source_statement_position(),
        }
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => JavaScriptFrameSummary::native_context((*this).javascript_summary()),
            FrameSummaryKind::WASM => WasmFrameSummary::native_context((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => WasmInlinedFrameSummary::native_context((*this).wasm_inlined_summary()),
            FrameSummaryKind::BUILTIN => BuiltinFrameSummary::native_context((*this).builtin_summary()),
        }
    }

    pub unsafe fn create_stack_frame_info(this: *const Self) -> DirectHandle<StackFrameInfo> {
        match (*(*this).base()).kind() {
            FrameSummaryKind::JAVASCRIPT => {
                JavaScriptFrameSummary::create_stack_frame_info((*this).javascript_summary())
            }
            FrameSummaryKind::WASM => WasmFrameSummary::create_stack_frame_info((*this).wasm_summary()),
            FrameSummaryKind::WASM_INLINED => {
                WasmInlinedFrameSummary::create_stack_frame_info((*this).wasm_inlined_summary())
            }
            FrameSummaryKind::BUILTIN => BuiltinFrameSummary::create_stack_frame_info((*this).builtin_summary()),
        }
    }
}

impl OptimizedJSFrame {
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        rt::object!(summaries = FrameSummaries::construct());
        // Delegate to JS frame in absence of deoptimization info.
        // TODO(turbofan): Revisit once we support deoptimization across the board.
        let code = DirectHandle::<Code>::with_object(
            StackFrame::lookup_code(this as *const StackFrame),
            StackFrame::isolate(this as *const StackFrame),
        );
        if matches!(Code::kind(code.arrow().arrow().arrow()), CodeKind::BUILTIN)
            || matches!(Code::kind(code.arrow().arrow().arrow()), CodeKind::FOR_TESTING_JS)
        {
            CommonFrameWithJSLinkage::summarize(ret, this as *const CommonFrameWithJSLinkage, allow_allocation);
            return;
        }
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let data = Self::get_deoptimization_data(this, code.deref(), &raw mut deopt_index);
        if deopt_index == SafepointEntryBase::NO_DEOPT_INDEX {
            // Hack: For maglevved function entry, we don't emit lazy deopt information,
            // so create an extra special summary here.
            //
            // TODO(leszeks): Remove this hack, by having a maglev-specific frame
            // summary which is a bit more aware of maglev behaviour and can e.g. handle
            // more compact safepointed frame information for both function entry and
            // loop stack checks.
            //
            // Isolate::build_minimal_stack() can trigger this code path from a regular
            // heap allocation site in Turbofan. Heap allocation sites do not have a
            // DeoptimizationEntry in general. Instead of crashing we simply report here
            // just one frame.
            if Code::is_maglevved(code.arrow().arrow().arrow())
                || !*StrongAlias::<AllowAllocationTag, bool>::to_bool(&raw const allow_allocation)
            {
                let mut abstract_code = DirectHandle::<AbstractCode>::with_object(
                    cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
                        SharedFunctionInfo::get_bytecode_array_isolate(
                            JSFunction::shared(JavaScriptFrame::function(this as *const JavaScriptFrame).arrow())
                                .arrow(),
                            StackFrame::isolate(this as *const StackFrame),
                        ),
                    ),
                    StackFrame::isolate(this as *const StackFrame),
                );
                rt::local!(
                    summary = JavaScriptFrameSummary::construct(
                        StackFrame::isolate(this as *const StackFrame),
                        CommonFrameWithJSLinkage::receiver(this as *const CommonFrameWithJSLinkage),
                        JavaScriptFrame::function(this as *const JavaScriptFrame),
                        abstract_code.deref(),
                        FUNCTION_ENTRY_BYTECODE_OFFSET,
                        JavaScriptFrame::is_constructor(this as *const JavaScriptFrame)
                    )
                );
                <SmallVector<FrameSummary, 3>>::push_back_frame_summary(
                    &raw mut (*summaries).frames,
                    &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
                );
                FrameSummaries::construct_move(ret, summaries);
                return;
            }
            check!(data.base.is_null(), c"data.is_null()");
            fatal!(c"Missing deoptimization information for OptimizedJSFrame::Summarize.");
        }
        // Lightweight walk: iterate frame headers only, resolving just the
        // function and receiver from the live frame via ResolveTaggedValue.
        // This avoids the expensive TranslatedState::Init + Prepare path that
        // would parse every value in every inlined frame.

        let literal_array = DeoptimizationData::literal_array(data.arrow());
        // Lightweight walk: resolve function and receiver from live frame headers
        // and build JavaScriptFrameSummary objects directly.
        let mut needs_full_walk = false;
        {
            rt::local!(
                it = DeoptimizationFrameTranslationIterator::construct(
                    DeoptimizationData::frame_translation(data.arrow()),
                    DeoptimizationData::translation_index(data.arrow(), deopt_index).value()
                )
            );
            let mut is_constructor: bool = JavaScriptFrame::is_constructor(this as *const JavaScriptFrame);
            let mut remaining =
                DeoptTranslationIterator::enter_begin_opcode(it as *mut DeoptTranslationIterator).total_frame_count;
            while remaining > 0 {
                let opcode = DeoptTranslationIterator::seek_next_frame(it as *mut DeoptTranslationIterator);
                remaining -= 1;
                if matches!(
                    opcode,
                    TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME | TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME
                ) {
                    is_constructor = true;
                    DeoptTranslationIterator::skip_operands(
                        it as *mut DeoptTranslationIterator,
                        translation_opcode_operand_count(opcode),
                    );
                    continue;
                }
                if !is_translation_js_frame_opcode(opcode) {
                    // Wasm-inlined-into-JS frames need the full TranslatedState
                    // machinery to produce WasmFrameSummary entries.
                    if matches!(opcode, TranslationOpcode::WASM_INLINED_INTO_JS_FRAME) {
                        needs_full_walk = true;
                        break;
                    }
                    DeoptTranslationIterator::skip_operands(
                        it as *mut DeoptTranslationIterator,
                        translation_opcode_operand_count(opcode),
                    );
                    continue;
                }
                let is_builtin_cont = matches!(
                    opcode,
                    TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
                        | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME
                );
                let bytecode_offset = DeoptTranslationIterator::next_operand(it as *mut DeoptTranslationIterator);
                let sfi_id = DeoptTranslationIterator::next_operand(it as *mut DeoptTranslationIterator);
                let sfi = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(literal_array.arrow(), sfi_id),
                );
                // Skip remaining header operands to reach the values.
                DeoptTranslationIterator::skip_operands(
                    it as *mut DeoptTranslationIterator,
                    translation_opcode_operand_count(opcode).wrapping_sub(2),
                );
                // Resolve closure and receiver from the live frame.  The closure is
                // always tagged (LITERAL or TAGGED_STACK_SLOT), but the receiver is
                // just parameter 0 of the (possibly inlined) frame and may be encoded
                // in any representation the optimizer chose (e.g. DOUBLE_STACK_SLOT
                // for an unboxed Float64). Fall back to the full materialization path
                // in that case.
                let mut function_obj = TranslatedState::try_resolve_tagged_value(
                    it as *mut DeoptTranslationIterator,
                    StackFrame::fp(this as *const StackFrame),
                    literal_array,
                );
                let mut receiver_obj = TranslatedState::try_resolve_tagged_value(
                    it as *mut DeoptTranslationIterator,
                    StackFrame::fp(this as *const StackFrame),
                    literal_array,
                );
                if !receiver_obj.base.base.base.base.base.has_value() {
                    needs_full_walk = true;
                    break;
                }
                let abstract_code: Tagged<AbstractCode>;
                let code_offset: i32;
                if is_builtin_cont {
                    code_offset = 0;
                    abstract_code = cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(Builtins::code(
                        Isolate::builtins(StackFrame::isolate(this as *const StackFrame)),
                        Builtins::GetBuiltinFromBytecodeOffset(BytecodeOffset::new(bytecode_offset)),
                    ));
                } else {
                    code_offset = bytecode_offset;
                    abstract_code = cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
                        SharedFunctionInfo::get_bytecode_array_isolate(
                            sfi.arrow(),
                            StackFrame::isolate(this as *const StackFrame),
                        ),
                    );
                }
                rt::local!(
                    summary = JavaScriptFrameSummary::construct(
                        StackFrame::isolate(this as *const StackFrame),
                        *optional::<TaggedObject>::deref_mut(&raw mut receiver_obj),
                        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(
                            *optional::<TaggedObject>::deref_mut(&raw mut function_obj)
                        ),
                        abstract_code,
                        code_offset,
                        is_constructor
                    )
                );
                <SmallVector<FrameSummary, 3>>::push_back_frame_summary(
                    &raw mut (*summaries).frames,
                    &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
                );
                is_constructor = false;
            }
            if !needs_full_walk && is_constructor {
                (*summaries).top_frame_is_construct_call = true;
            }
        }
        if needs_full_walk {
            Self::summarize_full(ret, this, data, deopt_index, allow_allocation);
            return;
        }
        FrameSummaries::construct_move(ret, summaries);
    }

    /// Full TranslatedState-based walk, used as fallback when the lightweight
    /// path in summarize() encounters frames it cannot handle (e.g.
    /// wasm-inlined-into-JS frames).
    pub unsafe fn summarize_full(
        ret: *mut FrameSummaries,
        this: *const Self,
        data: Tagged<DeoptimizationData>,
        deopt_index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        FrameSummaries::construct(ret);
        let _summaries = rt::guard(ret);
        // Prepare iteration over translation.  We must not materialize values here
        // because we do not deoptimize the function.
        rt::object!(translated = TranslatedState::construct_with_frame(this as *const JavaScriptFrame));
        TranslatedState::prepare(translated, StackFrame::fp(this as *const StackFrame));
        // We create the summary in reverse order because the frames
        // in the deoptimization translation are ordered bottom-to-top.
        let mut is_constructor: bool = JavaScriptFrame::is_constructor(this as *const JavaScriptFrame);
        let mut it = TranslatedState::begin(translated);
        while it != TranslatedState::end(translated) {
            if TranslatedFrame::is_java_script_frame(TranslatedFrame::kind(it)) {
                let shared_info = TranslatedFrame::shared_info(it);
                // The translation commands are ordered and the function is always
                // at the first position, and the receiver is next.
                let mut translated_values = TranslatedFrame::begin(it);
                // Get the correct function in the optimized frame.
                check!(
                    !TranslatedValue::is_materialized_object(TranslatedFrameIterator::arrow(
                        &raw mut translated_values
                    )),
                    c"!translated_values->IsMaterializedObject()"
                );
                let function_obj =
                    TranslatedValue::get_raw_value(TranslatedFrameIterator::arrow(&raw mut translated_values));
                check!(is_js_function(function_obj), c"IsJSFunction(function_obj)");
                let function =
                    cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(direct_handle_tagged::<
                        TaggedObject,
                        Object,
                    >(
                        function_obj,
                        StackFrame::isolate(this as *const StackFrame),
                    ));
                TranslatedFrameIterator::post_inc(&raw mut translated_values, 0);
                // Get the correct receiver in the optimized frame.
                check!(
                    !TranslatedValue::is_materialized_object(TranslatedFrameIterator::arrow(
                        &raw mut translated_values
                    )),
                    c"!translated_values->IsMaterializedObject()"
                );
                // Check get_raw_value() against arguments_marker() first to see whether
                // calling GetValue() allocates.
                let receiver_obj =
                    TranslatedValue::get_raw_value(TranslatedFrameIterator::arrow(&raw mut translated_values));
                let receiver: DirectHandle<Object> =
                    if receiver_obj.base.eq(ReadOnlyRoots::from_isolate(StackFrame::isolate(this as *const StackFrame))
                        .arguments_marker()
                        .base
                        .base
                        .base)
                        && !*StrongAlias::<AllowAllocationTag, bool>::to_bool(&raw const allow_allocation)
                    {
                        // Calling GetValue() would definitely trigger allocation but with
                        // `never_allocate` allocations are not allowed. Simply pick `undefined`
                        // as receiver instead even though it is off. `never_allocate` is
                        // currently only used for OOM stacks, where we don't even emit the
                        // receiver but want to see as many stack frames as possible.
                        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(StackFrame::isolate(this as *const StackFrame))
                                as *mut FactoryBase<Factory>,
                        ))
                    } else {
                        DirectHandle::<Object>::from_handle(TranslatedValue::get_value(TranslatedFrameIterator::arrow(
                            &raw mut translated_values,
                        )))
                    };
                TranslatedFrameIterator::post_inc(&raw mut translated_values, 0);
                // Determine the underlying code object and the position within it from
                // the translation corresponding to the frame type in question.
                let abstract_code: DirectHandle<AbstractCode>;
                let code_offset: u32;
                if TranslatedFrame::is_java_script_builtin_continuation_frame(TranslatedFrame::kind(it)) {
                    code_offset = 0;
                    abstract_code =
                        DirectHandle::<AbstractCode>::from_handle(cast::<
                            Handle<Code>,
                            Handle<AbstractCode>,
                            AbstractCode,
                            Code,
                        >(Builtins::code_handle(
                            Isolate::builtins(StackFrame::isolate(this as *const StackFrame)),
                            Builtins::GetBuiltinFromBytecodeOffset(TranslatedFrame::bytecode_offset(it)),
                        )));
                } else {
                    code_offset = TranslatedFrame::bytecode_offset(it).to_int() as u32;
                    abstract_code = direct_handle_tagged::<Tagged<AbstractCode>, AbstractCode>(
                        SharedFunctionInfo::abstract_code(
                            shared_info.arrow().arrow().arrow(),
                            StackFrame::isolate(this as *const StackFrame),
                        ),
                        StackFrame::isolate(this as *const StackFrame),
                    );
                }
                // Append full summary of the encountered JS frame.
                rt::local!(
                    summary = JavaScriptFrameSummary::construct(
                        StackFrame::isolate(this as *const StackFrame),
                        receiver.deref_object(),
                        function.deref(),
                        abstract_code.deref(),
                        code_offset as i32,
                        is_constructor
                    )
                );
                <SmallVector<FrameSummary, 3>>::push_back_frame_summary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
                );
                is_constructor = false;
            } else if matches!(TranslatedFrame::kind(it), TranslatedFrameKind::ConstructCreateStub)
                || matches!(TranslatedFrame::kind(it), TranslatedFrameKind::ConstructInvokeStub)
            {
                // The next encountered JS frame will be marked as a constructor call.
                is_constructor = true;
            } else if matches!(TranslatedFrame::kind(it), TranslatedFrameKind::WasmInlinedIntoJS) {
                let shared_info = TranslatedFrame::shared_info(it);
                let function_data =
                    SharedFunctionInfo::wasm_exported_function_data(shared_info.arrow().arrow().arrow());
                let instance = Handle::<WasmTrustedInstanceData>::with_object(
                    WasmExportedFunctionData::instance_data(function_data.arrow()),
                    StackFrame::isolate(this as *const StackFrame),
                );
                let func_index = WasmExportedFunctionData::function_index(function_data.arrow());
                rt::local!(
                    summary = WasmInlinedFrameSummary::construct(
                        StackFrame::isolate(this as *const StackFrame),
                        instance,
                        func_index,
                        TranslatedFrame::bytecode_offset(it).to_int()
                    )
                );
                <SmallVector<FrameSummary, 3>>::push_back_frame_summary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::from_wasm_inlined_frame_summary(*summary)).0,
                );
            }
            it = it.add(1);
        }
        if is_constructor {
            // If {is_constructor} is true, then we haven't inlined the constructor in
            // the optimized frames and the previous visited frame (top of the inlined
            // frames) is a construct call.
            (*ret).top_frame_is_construct_call = true;
        }
        core::mem::forget(_summaries);
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn lookup_exception_handler_in_table(
        this: *mut Self,
        data: *mut i32,
        prediction: *mut CatchPrediction,
    ) -> i32 {
        // We cannot perform exception prediction on optimized code. Instead, we need
        // to use FrameSummary to find the corresponding code offset in unoptimized
        // code to perform prediction there.
        let PairCodeTagged { first: code, second: mut pc_offset } =
            StackFrame::lookup_code_and_offset(this as *const StackFrame);
        rt::local!(table = HandlerTable::construct(code));
        if HandlerTable::number_of_return_entries(table) == 0 {
            return -1;
        }
        // When the return pc has been replaced by a trampoline there won't be
        // a handler for this trampoline. Thus we need to use the return pc that
        // _used to be on the stack to get the right ExceptionHandler.
        if code_kind_can_deoptimize(Code::kind(code.arrow())) {
            if !Code::marked_for_deoptimization(code.arrow()) {
                // Lazy deoptimize the function in case the handler table entry flags that
                // it wants to be lazily deoptimized on throw. This allows the optimizing
                // compiler to omit catch blocks that were never reached in practice.
                let optimized_exception_handler = HandlerTable::lookup_return(table, pc_offset);
                if optimized_exception_handler != HandlerTable::LAZY_DEOPT {
                    return optimized_exception_handler;
                }
                Deoptimizer::deoptimize_function(
                    JavaScriptFrame::function(this as *const JavaScriptFrame),
                    LazyDeoptimizeReason::ExceptionCaught,
                    code,
                );
            }
            pc_offset = ((**(this as *const *const OptimizedJSFrameVtable)).find_return_pc_for_trampoline)(
                this,
                rt::same_bytes(code),
                pc_offset,
            );
        }
        HandlerTable::lookup_return(table, pc_offset)
    }
}

impl MaglevFrame {
    pub unsafe fn find_return_pc_for_trampoline(this: *const Self, code: Tagged<Code>, trampoline_pc: i32) -> i32 {
        rt::local!(
            safepoints = MaglevSafepointTable::construct_with_isolate(
                StackFrame::isolate(this as *const StackFrame),
                StackFrame::pc(this as *const StackFrame),
                code
            )
        );
        MaglevSafepointTable::find_return_pc(safepoints, trampoline_pc)
    }
}

impl TurbofanJSFrame {
    pub unsafe fn find_return_pc_for_trampoline(this: *const Self, code: Tagged<Code>, trampoline_pc: i32) -> i32 {
        rt::object!(
            safepoints = SafepointTable::construct_with_isolate(
                StackFrame::isolate(this as *const StackFrame),
                StackFrame::pc(this as *const StackFrame),
                code
            )
        );
        SafepointTable::find_return_pc(safepoints, trampoline_pc)
    }
}

impl OptimizedJSFrame {
    /// Like get_deoptimization_data, but takes an explicit PC instead of reading
    /// it from the frame.  Can be used without a live frame.
    pub unsafe fn get_deoptimization_data_for_pc(
        isolate: *mut Isolate,
        code: Tagged<Code>,
        pc: usize,
        deopt_index: *mut i32,
    ) -> Tagged<DeoptimizationData> {
        if Code::is_maglevved(code.arrow()) {
            rt::local!(table = MaglevSafepointTable::construct_with_isolate(isolate, pc, code));
            let safepoint_entry = MaglevSafepointTable::find_entry(table, pc);
            if safepoint_entry.base.has_deoptimization_index() {
                *deopt_index = safepoint_entry.base.deoptimization_index();
                return Code::deoptimization_data(code.arrow());
            }
        } else {
            rt::object!(table = SafepointTable::construct_with_isolate(isolate, pc, code));
            let safepoint_entry = SafepointTable::find_entry_no_stack_slots(table, pc);
            if (*safepoint_entry).base.has_deoptimization_index() {
                *deopt_index = (*safepoint_entry).base.deoptimization_index();
                return Code::deoptimization_data(code.arrow());
            }
        }
        *deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        <Tagged<DeoptimizationData>>::new()
    }

    pub unsafe fn get_deoptimization_data(
        this: *const Self,
        code: Tagged<Code>,
        deopt_index: *mut i32,
    ) -> Tagged<DeoptimizationData> {
        let pc = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        Self::get_deoptimization_data_for_pc(StackFrame::isolate(this as *const StackFrame), code, pc, deopt_index)
    }

    /// Return a list with {SharedFunctionInfo} objects of this frame.
    /// The functions are ordered bottom-to-top (i.e. functions.last()
    /// is the top-most activation)
    pub unsafe fn get_functions(this: *const Self, functions: *mut VectorSharedFunctionInfoTaggedAllocator) {
        // Delegate to JS frame in absence of turbofan deoptimization.
        // TODO(turbofan): Revisit once we support deoptimization across the board.
        let code = StackFrame::lookup_code(this as *const StackFrame);
        if matches!(Code::kind(code.arrow()), CodeKind::BUILTIN) {
            JavaScriptFrame::get_functions(this as *const JavaScriptFrame, functions);
            return;
        }
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let data = Self::get_deoptimization_data(this, code, &raw mut deopt_index);
        let literal_array = DeoptimizationData::literal_array(data.arrow());
        rt::local!(
            it = DeoptimizationFrameTranslationIterator::construct(
                DeoptimizationData::frame_translation(data.arrow()),
                DeoptimizationData::translation_index(data.arrow(), deopt_index).value()
            )
        );
        let mut jsframe_count =
            DeoptTranslationIterator::enter_begin_opcode(it as *mut DeoptTranslationIterator).js_frame_count;
        // We insert the frames in reverse order because the frames
        // in the deoptimization translation are ordered bottom-to-top.
        while jsframe_count != 0 {
            let opcode = DeoptTranslationIterator::seek_next_js_frame(it as *mut DeoptTranslationIterator);
            DeoptTranslationIterator::next_operand(it as *mut DeoptTranslationIterator); // Skip bailout id.
            jsframe_count = jsframe_count.wrapping_sub(1);
            // The second operand of the frame points to the function.
            let shared = DeoptimizationLiteralArray::get(
                literal_array.arrow(),
                DeoptTranslationIterator::next_operand(it as *mut DeoptTranslationIterator),
            );
            VectorSharedFunctionInfoTaggedAllocator::push_back_move_move(
                functions,
                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(shared),
            );
            // Skip over remaining operands to advance to the next opcode.
            DeoptTranslationIterator::skip_operands(
                it as *mut DeoptTranslationIterator,
                translation_opcode_operand_count(opcode).wrapping_sub(2),
            );
        }
    }

    pub unsafe fn stack_slot_offset_relative_to_fp(slot_index: i32) -> i32 {
        CommonFrameConstants::CALLER_SP_OFFSET
            .wrapping_sub(slot_index.wrapping_add(1).wrapping_mul(SYSTEM_POINTER_SIZE))
    }
}

impl UnoptimizedJSFrame {
    /// Accessors.
    pub unsafe fn position(this: *const Self) -> i32 {
        let code = Self::get_bytecode_array(this);
        let code_offset: i32 = ((**(this as *const *const UnoptimizedJSFrameVtable)).get_bytecode_offset)(this);
        BytecodeArray::source_position(code.arrow(), code_offset)
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn lookup_exception_handler_in_table(
        this: *mut Self,
        context_register: *mut i32,
        prediction: *mut CatchPrediction,
    ) -> i32 {
        rt::local!(table = HandlerTable::construct_from_bytecode_array(Self::get_bytecode_array(this)));
        let handler_index = HandlerTable::lookup_handler_index_for_range(
            table,
            ((**(this as *const *const UnoptimizedJSFrameVtable)).get_bytecode_offset)(this),
        );
        if handler_index != HandlerTable::NO_HANDLER_FOUND {
            let index = handler_index as u32;
            if !context_register.is_null() {
                *context_register = HandlerTable::get_range_data(table, index);
            }
            if !prediction.is_null() {
                *prediction = HandlerTable::get_range_prediction(table, index);
            }
            HandlerTable::mark_handler_used(table, index);
            return HandlerTable::get_range_handler(table, index);
        }
        handler_index
    }

    /// Returns the frame's current bytecode array.
    pub unsafe fn get_bytecode_array(this: *const Self) -> Tagged<BytecodeArray> {
        let index = UnoptimizedFrameConstants::BYTECODE_ARRAY_EXPRESSION_INDEX;
        trusted_cast::<TaggedObject, Tagged<BytecodeArray>, BytecodeArray, Object>(CommonFrame::get_expression(
            this as *const CommonFrame,
            index,
        ))
    }
}

/// Validates that an interpreter register index points to a legitimate register
/// in the unoptimized frame: either a local register in the register file,
/// a parameter passed by the caller, or a recognized fixed frame
/// pseudo-register. This prevents out-of-bounds reads into adjacent frames or
/// into the frame linkage gap (saved FP / return address) between the context
/// and parameters.
pub unsafe fn is_valid_interpreter_register_index(bytecode_array: Tagged<BytecodeArray>, register_index: i32) -> bool {
    if register_index >= 0 {
        return register_index < BytecodeArray::register_count(bytecode_array.arrow());
    }
    if BytecodeArray::parameter_count(bytecode_array.arrow()) > 0 {
        let max_param_reg = bytecode_register::Register::from_parameter_index(0).index();
        let min_param_reg = bytecode_register::Register::from_parameter_index(
            BytecodeArray::parameter_count(bytecode_array.arrow()) as i32 - 1,
        )
        .index();
        if register_index >= min_param_reg && register_index <= max_param_reg {
            return true;
        }
    }
    register_index == bytecode_register::Register::current_context().index()
        || register_index == bytecode_register::Register::function_closure().index()
        || register_index == bytecode_register::Register::bytecode_array().index()
        || register_index == bytecode_register::Register::bytecode_offset().index()
        || register_index == bytecode_register::Register::feedback_vector().index()
}

impl UnoptimizedJSFrame {
    /// Access to the interpreter register file for this frame.
    pub unsafe fn read_interpreter_register(this: *const Self, register_index: i32) -> TaggedObject {
        let bytecode_array = Self::get_bytecode_array(this);
        sbxcheck!(
            is_valid_interpreter_register_index(bytecode_array, register_index),
            c"IsValidInterpreterRegisterIndex(bytecode_array, register_index)"
        );
        let index = UnoptimizedFrameConstants::REGISTER_FILE_EXPRESSION_INDEX;
        CommonFrame::get_expression(this as *const CommonFrame, index + register_index)
    }

    /// Build a list with summaries for this frame including all inlined frames.
    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let abstract_code = DirectHandle::<AbstractCode>::with_object(
            cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(Self::get_bytecode_array(
                this,
            )),
            StackFrame::isolate(this as *const StackFrame),
        );
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                StackFrame::isolate(this as *const StackFrame),
                CommonFrameWithJSLinkage::receiver(this as *const CommonFrameWithJSLinkage),
                JavaScriptFrame::function(this as *const JavaScriptFrame),
                abstract_code.deref(),
                ((**(this as *const *const UnoptimizedJSFrameVtable)).get_bytecode_offset)(this),
                JavaScriptFrame::is_constructor(this as *const JavaScriptFrame)
            )
        );
        FrameSummaries::construct_with_summary(
            ret,
            &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
        );
    }
}

impl InterpretedFrame {
    /// Returns the current offset into the bytecode stream.
    pub unsafe fn get_bytecode_offset(this: *const Self) -> i32 {
        let index = InterpreterFrameConstants::BYTECODE_OFFSET_EXPRESSION_INDEX;
        let raw_offset = Smi::to_int(CommonFrame::get_expression(this as *const CommonFrame, index));
        raw_offset.wrapping_sub(BytecodeArray::HEADER_SIZE).wrapping_add(HEAP_OBJECT_TAG)
    }

    /// Updates the current offset into the bytecode stream, mainly used for stack
    /// unwinding to continue execution at a different bytecode offset.
    pub unsafe fn patch_bytecode_offset(this: *mut Self, new_offset: i32) {
        let index = InterpreterFrameConstants::BYTECODE_OFFSET_EXPRESSION_INDEX;
        let raw_offset = (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG).wrapping_add(new_offset);
        CommonFrame::set_expression(
            this as *mut CommonFrame,
            index,
            TaggedObject::from_tagged_impl(Smi::from_int(raw_offset).base),
        );
    }

    /// Updates the frame's BytecodeArray with |bytecode_array|. Used by the
    /// debugger to swap execution onto a BytecodeArray patched with breakpoints.
    pub unsafe fn patch_bytecode_array(this: *mut Self, bytecode_array: Tagged<BytecodeArray>) {
        let index = UnoptimizedFrameConstants::BYTECODE_ARRAY_EXPRESSION_INDEX;
        CommonFrame::set_expression(
            this as *mut CommonFrame,
            index,
            TaggedObject::from_tagged_impl(bytecode_array.base.base),
        );
    }

    /// Returns the original (non-debug) BytecodeArray associated with this frame's
    /// SharedFunctionInfo after verifying that the frame's current BytecodeArray
    /// is consistent with it.
    pub unsafe fn get_original_bytecode_array(this: *const Self) -> Tagged<BytecodeArray> {
        let mut bytecodes = SharedFunctionInfo::get_bytecode_arrays(
            JSFunction::shared(JavaScriptFrame::function(this as *const JavaScriptFrame).arrow()).arrow(),
            StackFrame::isolate(this as *const StackFrame),
        );
        let p = bytecodes.active() as *const Tagged<BytecodeArray>;
        let a = UnoptimizedJSFrame::get_bytecode_array(this as *const UnoptimizedJSFrame);
        let _cmp = cmp_eq_impl_tagged::<BytecodeArray, BytecodeArray>(*p, a);
        rt::check!(_cmp, v8_fatal, c"bytecodes.active == GetBytecodeArray()");
        bytecodes.original().read_unaligned()
    }
}

impl BaselineFrame {
    /// Returns the current offset into the bytecode stream.
    pub unsafe fn get_bytecode_offset(this: *const Self) -> i32 {
        let code = StackFrame::lookup_code(this as *const StackFrame);
        Code::get_bytecode_offset_for_baseline_pc(
            code.arrow(),
            StackFrame::pc(this as *const StackFrame),
            UnoptimizedJSFrame::get_bytecode_array(this as *const UnoptimizedJSFrame),
        )
    }

    pub unsafe fn get_pc_for_bytecode_offset(this: *const Self, bytecode_offset: i32) -> isize {
        let code = StackFrame::lookup_code(this as *const StackFrame);
        Code::get_baseline_start_pc_for_bytecode_offset(
            code.arrow(),
            bytecode_offset,
            UnoptimizedJSFrame::get_bytecode_array(this as *const UnoptimizedJSFrame),
        ) as isize
    }

    pub unsafe fn patch_context(this: *mut Self, value: Tagged<Context>) {
        *memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::CONTEXT_OFFSET as usize),
        ) = value.base.base.ptr();
    }
}

impl BuiltinFrame {
    pub unsafe fn function(this: *const Self) -> Tagged<JSFunction> {
        let offset = BuiltinFrameConstants::FUNCTION_OFFSET;
        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        )))
    }

    pub unsafe fn compute_parameters_count(this: *const Self) -> u32 {
        let offset = BuiltinFrameConstants::LENGTH_OFFSET;
        let argc = Smi::to_uint(TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        )));
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }
}

impl TypedFrame {
    pub unsafe fn compute_caller_state(this: *const Self, state: *mut StackFrameState) {
        CommonFrame::compute_caller_state(this as *const CommonFrame, state);
        Self::unwind_wasm_return_from_segment(this, state);
    }

    pub unsafe fn unwind_wasm_return_from_segment(this: *const Self, state: *mut StackFrameState) {
        if (*V8_FLAGS.p()).wasm_growable_stacks.to_bool()
            && !StackFrameIteratorBase::wasm_stack((*this).base.base.iterator).is_null()
            && (*state).fp != NULL_ADDRESS
            && *(*state).pc_address != NULL_ADDRESS
        {
            let mut raw_pc = *(*state).pc_address;
            let trampoline =
                Builtins::EntryOf(builtin::WasmReturnFromSegment, StackFrame::isolate(this as *const StackFrame));
            let mut current_fp = StackFrame::fp(this as *const StackFrame);
            while raw_pc == trampoline {
                let old_fp = StackMemory::get_parent_segment_old_fp(
                    StackFrameIteratorBase::wasm_stack((*this).base.base.iterator),
                    current_fp,
                );
                let _cmp = cmp_ne_impl_usize_i32(old_fp, 0);
                rt::check!(_cmp, v8_fatal, c"old_fp != 0");
                (*state).pc_address = StackFrame::resolve_return_address_location(
                    old_fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
                );
                raw_pc = *(*state).pc_address;
                current_fp = old_fp;
            }
            if current_fp != StackFrame::fp(this as *const StackFrame) {
                (*state).sp = current_fp.wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize);
            }
        }
    }
}

impl WasmFrame {
    /// Printing support.
    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        print_index(accumulator, mode, index);
        if WasmCode::index(Self::wasm_code(this)) == ANONYMOUS_FUNC_INDEX {
            StringStream::add_with_args::<*mut rt::c_void>(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Anonymous wasm wrapper [pc: %p]\n".as_ptr(),
                    __size: 32,
                    _of: std::marker::PhantomData,
                },
                StackFrame::maybe_unauthenticated_pc(this as *const StackFrame) as *mut rt::c_void,
            );
            return;
        }
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        StringStream::add(
            accumulator,
            if StackFrame::is_wasm_to_js(this as *const StackFrame) {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Wasm-to-JS [".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Wasm [".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                }
            },
        );
        StringStream::print_name(accumulator, Script::name(Self::script(this).arrow()));
        let top_summary: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), this as *const CommonFrame);
            *FrameSummary::as_wasm(t.live())
        };
        let func_index = WasmFrameSummary::function_index(&raw const top_summary) as i32;
        let raw_func_name = WasmModuleObject::get_raw_function_name(Self::module_object(this).arrow(), func_index);
        let max_printed_function_name: i32 = 64;
        rt::local!(func_name, [i8; 65]);
        let func_name_len = max_printed_function_name.min(raw_func_name.length());
        rt::memcpy(func_name as *mut rt::c_void, raw_func_name.begin() as *const rt::c_void, func_name_len as usize);
        *(func_name as *mut i8).offset(func_name_len as isize) = 0;
        let pos = WasmFrameSummary::source_position(&raw const top_summary);
        let module = WasmTrustedInstanceData::module(
            ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow(),
        );
        let func_code_offset = (*VectorWasmFunction::index_const(&raw const (*module).functions, func_index as usize))
            .code
            .offset() as i32;
        StringStream::add_with_args_i8(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"], function #%u ('%s'), pc=%p (+0x%x), pos=%d (+%d) instance=%p\n".as_ptr(),
                __size: 64,
                _of: std::marker::PhantomData,
            },
            func_index,
            func_name as *mut i8,
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame) as *mut rt::c_void,
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
                .wrapping_sub(WasmCode::instruction_start(WasmFrameSummary::code(&raw const top_summary)))
                as i32,
            pos,
            pos.wrapping_sub(func_code_offset),
            HeapObject::ptr(
                ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow() as *const HeapObject
            ) as *mut rt::c_void,
        );
        if !matches!(mode, StackFramePrintMode::OVERVIEW) {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"\n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    pub unsafe fn wasm_code(this: *const Self) -> *mut WasmCode {
        WasmCodeManager::lookup_code_isolate(
            get_wasm_code_manager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        )
    }

    /// Accessors.
    pub unsafe fn wasm_instance(this: *const Self) -> Tagged<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(
            WasmTrustedInstanceData::has_instance_object(
                ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow()
            ),
            c"trusted_instance_data()->has_instance_object()"
        );
        WasmTrustedInstanceData::instance_object(
            ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow(),
        )
    }

    pub unsafe fn trusted_instance_data(this: *const Self) -> Tagged<WasmTrustedInstanceData> {
        let trusted_data = TaggedObject::with_o(*memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize),
        ));
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(trusted_data)
    }

    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule {
        WasmTrustedInstanceData::native_module(
            ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow(),
        )
    }

    pub unsafe fn module_object(this: *const Self) -> Tagged<WasmModuleObject> {
        WasmTrustedInstanceData::module_object(
            ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow(),
        )
    }

    pub unsafe fn script(this: *const Self) -> Tagged<Script> {
        WasmModuleObject::script(Self::module_object(this).arrow())
    }

    pub unsafe fn get_innermost_source_position_and_function_index(this: *const Self) -> tuple_2<SourcePosition, i32> {
        let code: *mut WasmCode = Self::wasm_code(this);
        let offset = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
            .wrapping_sub(WasmCode::instruction_start(code)) as i32;
        let pos = WasmCode::get_source_position_before(code, offset);
        let mut func_index = WasmCode::index(code);
        if pos.is_inlined() {
            func_index = *get_move_0_3::<i32, bool, SourcePosition>(&mut WasmCode::get_inlining_position(
                code,
                pos.inlining_id(),
            ));
        }
        tuple_2::with_u(pos, func_index)
    }

    /// Returns the module-relative byte position in the module of the innermost
    /// inlined frame. This method is handle-free; use FrameSummary for more
    /// comprehensive information.
    pub unsafe fn position(this: *const Self) -> i32 {
        let (pos, func_index) = Self::get_innermost_source_position_and_function_index(this).parts();
        get_source_position(
            WasmTrustedInstanceData::module(
                ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow(),
            ),
            func_index as u32,
            pos.script_offset() as u32,
        )
    }

    /// Returns the function index of the innermost inlined frame.
    /// This method is handle-free; use FrameSummary for more comprehensive
    /// information.
    pub unsafe fn get_innermost_function_index(this: *const Self) -> i32 {
        let code: *mut WasmCode = Self::wasm_code(this);
        if !code.is_null() && WasmCode::is_liftoff(code) {
            return WasmCode::index(code);
        }
        *get_move_1_3::<SourcePosition, i32>(&mut Self::get_innermost_source_position_and_function_index(this))
    }

    pub unsafe fn is_inspectable(this: *const Self) -> bool { WasmCode::is_inspectable(Self::wasm_code(this)) }

    pub unsafe fn context(this: *const Self) -> TaggedObject {
        TaggedObject::from_tagged_impl(
            WasmTrustedInstanceData::native_context(
                ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this).arrow(),
            )
            .base
            .base,
        )
    }

    pub unsafe fn summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        FrameSummaries::construct(ret);
        let _summaries = rt::guard(ret);
        // The {WasmCode*} escapes this scope via the {FrameSummary}, which is fine,
        // since this code object is part of our stack.
        let code: *mut WasmCode = Self::wasm_code(this);
        let offset = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
            .wrapping_sub(WasmCode::instruction_start(code)) as i32;
        let instance_data = Handle::<WasmTrustedInstanceData>::with_object(
            ((**(this as *const *const WasmFrameVtable)).trusted_instance_data)(this),
            StackFrame::isolate(this as *const StackFrame),
        );
        // Push regular non-inlined summary.
        let mut pos = WasmCode::get_source_position_before(code, offset);
        let mut child_was_tail_call = false;
        // Add summaries for each inlined function at the current location.
        while pos.is_inlined() {
            // Use current pc offset as the code offset for inlined functions.
            // This is not fully correct but there isn't a real code offset of a stack
            // frame for an inlined function as the inlined function is not a true
            // function with a defined start and end in the generated code.
            let (func_index, was_tail_call, caller_pos) =
                WasmCode::get_inlining_position(code, pos.inlining_id()).parts();
            if !child_was_tail_call {
                rt::local!(
                    summary = WasmFrameSummary::construct(
                        StackFrame::isolate(this as *const StackFrame),
                        instance_data,
                        code,
                        pos.script_offset(),
                        func_index
                    )
                );
                <SmallVector<FrameSummary, 3>>::push_back_frame_summary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::new(*summary)).0,
                );
            }
            pos = caller_pos;
            child_was_tail_call = was_tail_call;
        }
        if !child_was_tail_call {
            let func_index = WasmCode::index(code);
            rt::local!(
                summary = WasmFrameSummary::construct(
                    StackFrame::isolate(this as *const StackFrame),
                    instance_data,
                    code,
                    pos.script_offset(),
                    func_index
                )
            );
            <SmallVector<FrameSummary, 3>>::push_back_frame_summary(
                &raw mut (*ret).frames,
                &mut rt::scoped(FrameSummary::new(*summary)).0,
            );
        }
        // The caller has to be on top.
        reverse::<*mut FrameSummary, 0>(
            <SmallVector<FrameSummary, 3>>::begin(&raw mut (*ret).frames),
            <SmallVector<FrameSummary, 3>>::end(&raw mut (*ret).frames),
        );
        core::mem::forget(_summaries);
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn lookup_exception_handler_in_table(this: *mut Self) -> i32 {
        let code = WasmCodeManager::lookup_code_isolate(
            get_wasm_code_manager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        );
        if !WasmCode::is_anonymous(code) && WasmCode::handler_table_size(code) > 0 {
            rt::local!(table = HandlerTable::construct_from_wasm_code(code));
            let pc_offset = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
                .wrapping_sub(WasmCode::instruction_start(code)) as i32;
            return HandlerTable::lookup_return(table, pc_offset);
        }
        -1
    }
}

impl WasmDebugBreakFrame {
    /// GC support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        let safepoint_entry = WasmCodeManager::lookup_code_and_safepoint(
            get_wasm_code_manager(),
            StackFrame::isolate(this as *const StackFrame),
            CommonFrame::caller_pc(this as *const CommonFrame),
        )
        .second;
        if !(*safepoint_entry).base.is_initialized() {
            // Trap handler traps from non-debugging code also enter a WASM_DEBUG_BREAK
            // frame via kWasmTrapHandlerThrowTrap, but do not emit safepoints with
            // callee-saved registers. In that case, there are no tagged registers to
            // iterate. Debugging code, however, must always have an initialized
            // safepoint.
            return;
        }
        let mut tagged_register_indexes = SafepointEntry::tagged_register_indexes(safepoint_entry);
        while tagged_register_indexes != 0 {
            let reg_code = count_trailing_zeros_u32(tagged_register_indexes) as i32;
            tagged_register_indexes &= !1i32.wrapping_shl(reg_code as u32) as u32;
            let spill_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
                StackFrame::fp(this as *const StackFrame)
                    .wrapping_add(WasmDebugBreakFrameConstants::get_pushed_gp_register_offset(reg_code) as usize),
            ));
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
                v,
                Root::StackRoots as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(spill_slot),
            );
        }
    }

    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        print_index(accumulator, mode, index);
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"WasmDebugBreak".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        );
        if !matches!(mode, StackFramePrintMode::OVERVIEW) {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"\n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }
}

impl WasmToJsFrame {
    pub unsafe fn wasm_instance(this: *const Self) -> Tagged<WasmInstanceObject> {
        // WasmToJsFrames hold the {WasmImportData} object in the instance slot.
        // Load the instance from there.
        let import_data = trusted_cast::<TaggedObject, Tagged<WasmImportData>, WasmImportData, Object>(
            TaggedObject::with_o(*memory::<usize>(
                StackFrame::fp(this as *const StackFrame)
                    .wrapping_add(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize),
            )),
        );
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(
            WasmTrustedInstanceData::has_instance_object(
                WasmImportData::importing_instance_data(import_data.arrow()).arrow()
            ),
            c"import_data->importing_instance_data()->has_instance_object()"
        );
        WasmTrustedInstanceData::instance_object(WasmImportData::importing_instance_data(import_data.arrow()).arrow())
    }

    pub unsafe fn trusted_instance_data(this: *const Self) -> Tagged<WasmTrustedInstanceData> {
        WasmInstanceObject::trusted_data(
            Self::wasm_instance(this).arrow(),
            IsolateForSandbox::new::<Isolate>(StackFrame::isolate(this as *const StackFrame)),
        )
    }
}

impl JsToWasmFrame {
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {}
}

impl WasmJspiFrame {
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        //  See JsToWasmFrame layout.
        //  We cannot DCHECK that the pc matches the expected builtin code here,
        //  because the return address is on a different stack.
        // The [fp + BuiltinFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET] on the stack is a
        // value indicating how many values should be scanned from the top.
        let scan_count = *memory::<isize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET as usize),
        );
        let spill_slot_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let spill_slot_limit = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::sp(this as *const StackFrame)
                .wrapping_add(scan_count.wrapping_mul(SYSTEM_POINTER_SIZE as isize) as usize),
        ));
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(spill_slot_base),
            rt::same_bytes(spill_slot_limit),
        );
        // Also visit fixed spill slots that contain references.
        let instance_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET as usize),
        ));
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(instance_slot),
        );
        let result_array_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmJspiFrameConstants::RESULT_ARRAY_OFFSET as usize),
        ));
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(result_array_slot),
        );
    }
}

impl WasmStackEntryFrame {
    pub unsafe fn wasm_code(this: *mut Self) -> *mut WasmCode {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::lookup(
            get_wasm_stack_entry_wrapper_cache()
                as *const WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        )
    }
}

impl WasmJspiFrame {
    pub unsafe fn get_state_for_jump_buffer(jmpbuf: *mut JumpBuffer, state: *mut StackFrameState) {
        ExitFrame::fill_state((*jmpbuf).fp, (*jmpbuf).sp, state);
        (*state).pc_address = &raw mut (*jmpbuf).pc;
        (*state).is_stack_exit_frame = true;
    }
}

impl WasmLiftoffSetupFrame {
    pub unsafe fn get_declared_function_index(this: *const Self) -> i32 {
        let func_index = TaggedObject::with_o(*memory::<usize>(
            StackFrame::sp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::DECLARED_FUNCTION_INDEX_OFFSET as usize),
        ));
        Smi::to_int(func_index)
    }

    pub unsafe fn get_native_module(this: *const Self) -> *mut NativeModule {
        *memory::<*mut NativeModule>(
            StackFrame::sp(this as *const StackFrame) + WasmLiftoffSetupFrameConstants::NATIVE_MODULE_OFFSET as usize,
        )
    }

    pub unsafe fn wasm_instance_data_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::sp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize),
        ))
    }

    pub unsafe fn calling_pc(this: *const Self) -> usize {
        StackFrame::read_pc(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::CALLING_PC_OFFSET as usize) as *mut usize,
        )
    }

    pub unsafe fn compute_caller_state(this: *const Self, state: *mut StackFrameState) {
        TypedFrame::compute_caller_state(this as *const TypedFrame, state);
        // Unlike {calling_pc}, which only runs at safepoints, this can run on a
        // profiler tick: the setup builtin sets the frame marker a few instructions
        // before it signs and spills the calling PC, so the slot can still be
        // unsigned here. Don't authenticate it; {callee_pc} is only a lookup key,
        // never a branch target.
        (*state).callee_pc = StackFrame::unauthenticated_pc_with_pc_address(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::CALLING_PC_OFFSET as usize) as *mut usize,
        );
    }

    /// Garbage collection support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        let spilled_instance_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::INSTANCE_SPILL_OFFSET as usize),
        ));
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            c"spilled wasm instance".as_ptr(),
            rt::same_bytes(spilled_instance_slot),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            c"wasm instance data".as_ptr(),
            rt::same_bytes(Self::wasm_instance_data_slot(this)),
        );
        let native_module = Self::get_native_module(this);
        let func_index = Self::get_declared_function_index(this)
            .wrapping_add((*NativeModule::module(native_module)).num_imported_functions as i32);
        // Scan the spill slots of the parameter registers. Parameters in WebAssembly
        // get reordered such that first all value parameters get put into registers.
        // If there are more registers than value parameters, the remaining registers
        // are used for reference parameters. Therefore we can determine which
        // registers get used for which parameters by counting the number of value
        // parameters and the number of reference parameters.
        let mut num_int_params: i32 = 0;
        let mut num_ref_params: i32 = 0;
        let sig = (*VectorWasmFunction::index_const(
            &raw const (*NativeModule::module(native_module)).functions,
            func_index as usize,
        ))
        .sig;
        let range = Signature::<ValueType>::parameters(sig);
        for param in rt::values(range.begin(), range.end()) {
            if WASM_I32.eq(param) {
                num_int_params = num_int_params.wrapping_add(1);
            } else if WASM_I64.eq(param) {
                num_int_params = num_int_params.wrapping_add(if SYSTEM_POINTER_SIZE == 8 { 1 } else { 2 });
            } else if param.base.is_ref() {
                num_ref_params = num_ref_params.wrapping_add(1);
            }
        }
        // There are no reference parameters, there is nothing to scan.
        if num_ref_params == 0 {
            return;
        }
        let num_int_params_in_registers =
            num_int_params.min(WasmLiftoffSetupFrameConstants::NUMBER_OF_SAVED_GP_PARAM_REGS);
        let num_ref_params_in_registers = num_ref_params.min(
            WasmLiftoffSetupFrameConstants::NUMBER_OF_SAVED_GP_PARAM_REGS.wrapping_sub(num_int_params_in_registers),
        );
        for i in 0..num_ref_params_in_registers {
            let spill_slot = FullObjectSlot::with_ptr(
                StackFrame::fp(this as *const StackFrame).wrapping_add(
                    *(PARAMETER_SPILLS_OFFSET.p() as *const i32)
                        .offset(num_int_params_in_registers.wrapping_add(i) as isize) as usize,
                ),
            );
            visit_wasm_parameter_slot(v, spill_slot);
        }
        // Next we scan the slots of stack parameters.
        let wasm_code = WasmCodeManager::lookup_code_isolate(
            get_wasm_code_manager(),
            StackFrame::isolate(this as *const StackFrame),
            Self::calling_pc(this),
        );
        let first_tagged_stack_slot = WasmCode::first_tagged_parameter_slot(wasm_code) as u32;
        let num_tagged_stack_slots = WasmCode::num_tagged_parameter_slots(wasm_code) as u32;
        // Visit tagged parameters that have been passed to the function of this
        // frame. Conceptionally these parameters belong to the parent frame.
        // However, the exact count is only known by this frame (in the presence of
        // tail calls, this information cannot be derived from the call site).
        if num_tagged_stack_slots > 0 {
            let mut tagged_parameter_base =
                FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::caller_sp(this as *const StackFrame)));
            SlotBaseFullObjectSlot::add_assign::<{ SLOT_DATA_SIZE_USIZE }>(
                &raw mut tagged_parameter_base.base,
                first_tagged_stack_slot,
            );
            let tagged_parameter_limit = tagged_parameter_base.base.add_u32(num_tagged_stack_slots);
            visit_wasm_parameter_slots(v, tagged_parameter_base, tagged_parameter_limit);
        }
    }
}

pub unsafe fn print_function_source(accumulator: *mut StringStream, shared: Tagged<SharedFunctionInfo>) {
    if (*V8_FLAGS.p()).max_stack_trace_source_length.to_i32() != 0 {
        rt::object!(os = basic_ostringstream::construct());
        print_str(
            print_source_code_of(
                print_str(os as *mut basic_ostream, c"--------- s o u r c e   c o d e ---------\n".as_ptr()),
                &SourceCodeOf::new(shared, (*V8_FLAGS.p()).max_stack_trace_source_length.to_i32()),
            ),
            c"\n-----------------------------------------\n".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str(t.p(), os);
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8>::from_s(<basic_string<i8>>::c_str(t.live())),
            );
        }
    }
}

impl JavaScriptFrame {
    /// Printing support.
    pub unsafe fn print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(Self::function(this).arrow()),
            StackFrame::isolate(this as *const StackFrame),
        );
        if *StrongAlias::<AllowAllocationTag, bool>::to_bool(&raw const allow_allocation) {
            SharedFunctionInfo::ensure_source_positions_available(
                StackFrame::isolate(this as *const StackFrame),
                shared,
            );
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let receiver: TaggedObject = CommonFrameWithJSLinkage::receiver(this as *const CommonFrameWithJSLinkage);
        let function: Tagged<JSFunction> = Self::function(this);
        StringStream::print_security_token_if_changed(
            accumulator,
            StackFrame::isolate(this as *const StackFrame),
            function,
        );
        print_index(accumulator, mode, index);
        Self::print_frame_kind(this, accumulator);
        if Self::is_constructor(this) {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"new ".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
        StringStream::print_function(accumulator, StackFrame::isolate(this as *const StackFrame), function, receiver);
        StringStream::add_with_args_string_view_tagged::<Tagged<JSFunction>, JSFunction>(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c" [%p]".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            function,
        );
        // Get scope information for nicer output, if possible. If code is nullptr, or
        // doesn't contain scope info, scope_info will return 0 for the number of
        // parameters, stack local variables, context local variables, stack slots,
        // or context slots.
        let scope_info = SharedFunctionInfo::scope_info(shared.arrow().arrow().arrow());
        let script_obj =
            TaggedObject::from_tagged_impl(SharedFunctionInfo::script(shared.arrow().arrow().arrow()).base);
        if is_script(script_obj) {
            let script = cast::<TaggedObject, Tagged<Script>, Script, Object>(script_obj);
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c" [".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            );
            StringStream::print_name(accumulator, Script::name(script.arrow()));
            if StackFrame::is_interpreted(this as *const StackFrame) {
                let iframe = InterpretedFrame::cast_2(this as *const StackFrame);
                let bytecodes = UnoptimizedJSFrame::get_bytecode_array(iframe as *const UnoptimizedJSFrame);
                let offset: i32 = InterpretedFrame::get_bytecode_offset(iframe);
                let source_pos = BytecodeArray::source_position(bytecodes.arrow(), offset);
                let line = Script::get_line_number(script.arrow(), source_pos).wrapping_add(1);
                StringStream::add_with_args_void_i32(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c":%d] [bytecode=%p offset=%d]".as_ptr(),
                        __size: 28,
                        _of: std::marker::PhantomData,
                    },
                    line,
                    bytecodes.base.base.ptr() as *mut rt::c_void,
                    offset,
                );
            } else {
                let function_start_pos = SharedFunctionInfo::start_position(shared.arrow().arrow().arrow());
                let line = Script::get_line_number(script.arrow(), function_start_pos).wrapping_add(1);
                StringStream::add_with_args_void_string_view(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c":~%d] [pc=%p]".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    line,
                    StackFrame::maybe_unauthenticated_pc(this as *const StackFrame) as *mut rt::c_void,
                );
            }
        }
        StringStream::add_with_args_string_view_tagged::<TaggedObject, Object>(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(this=%o".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            receiver,
        );
        // Print the parameters.
        let parameters_count: u32 = ((**(this as *const *const CommonFrameWithJSLinkageVtable))
            .compute_parameters_count)(this as *const CommonFrameWithJSLinkage);
        for i in 0..parameters_count {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c",".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            StringStream::add_with_args_string_view_tagged::<TaggedObject, Object>(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"%o".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                CommonFrameWithJSLinkage::get_parameter(this as *const CommonFrameWithJSLinkage, i as i32),
            );
        }
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> { __data: c")".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        if matches!(mode, StackFramePrintMode::OVERVIEW) {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"\n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::is_optimized(this) {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c" {\n// optimized frame\n".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
            );
            print_function_source(accumulator, shared.deref());
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"}\n".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c" {\n".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
        );
        // Compute the number of locals and expression stack elements.
        let heap_locals_count = ScopeInfo::context_local_count(scope_info.arrow());
        let expressions_count = CommonFrame::compute_expressions_count(this as *const CommonFrame);
        // Try to get hold of the context of this frame.
        let mut context = <Tagged<Context>>::new();
        if is_context(Self::context(this)) {
            context = cast::<TaggedObject, Tagged<Context>, Context, Object>(Self::context(this));
            while Context::is_with_context(context.arrow()) {
                context = Context::previous(context.arrow());
            }
        }
        // Print heap-allocated local variables.
        if heap_locals_count > 0 {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"  // heap-allocated locals\n".as_ptr(),
                    __size: 27,
                    _of: std::marker::PhantomData,
                },
            );
        }
        let range = ScopeInfo::iterate_local_names_tagged(scope_info, no_gc);
        let mut begin = LocalNamesRange::<Tagged<ScopeInfo>>::begin(&raw const range);
        let end = LocalNamesRange::<Tagged<ScopeInfo>>::end(&raw const range);
        while ne::<Tagged<ScopeInfo>>(begin, end) {
            let it = LocalNamesRangeIterator::<Tagged<ScopeInfo>>::deref(&raw const begin);
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"  var ".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            );
            StringStream::print_name(
                accumulator,
                TaggedObject::from_tagged_impl(LocalNamesRangeIterator::<Tagged<ScopeInfo>>::name(it).base.base),
            );
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c" = ".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            );
            if !context.base.is_null() {
                let slot_index = (ContextField::MIN_CONTEXT_SLOTS as i32)
                    .wrapping_add(LocalNamesRangeIterator::<Tagged<ScopeInfo>>::index(it));
                if slot_index < Context::length(context.arrow()) {
                    StringStream::add_with_args_string_view_tagged::<TaggedObject, Object>(
                        accumulator,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"%o".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                        Context::get(context.arrow(), slot_index, RELAXED_LOAD),
                    );
                } else {
                    StringStream::add(
                        accumulator,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"// warning: missing context slot - inconsistent frame?".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
            } else {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"// warning: no context found - inconsistent frame?".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"\n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            LocalNamesRangeIterator::<Tagged<ScopeInfo>>::inc(&raw mut begin);
        }
        // Print the expression stack.
        if 0 < expressions_count {
            StringStream::add(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"  // expression stack (top to bottom)\n".as_ptr(),
                    __size: 38,
                    _of: std::marker::PhantomData,
                },
            );
        }
        let mut i = expressions_count.wrapping_sub(1);
        while i >= 0 {
            StringStream::add_with_args_tagged::<i32, TaggedObject, Object>(
                accumulator,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"  [%02d] : %o\n".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                i,
                CommonFrame::get_expression(this as *const CommonFrame, i),
            );
            i -= 1;
        }
        print_function_source(accumulator, shared.deref());
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"}\n\n".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl EntryFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::gc_safe_lookup_code(this as *const StackFrame),
        );
    }
}

impl CommonFrame {
    /// Iterate over expression stack including stack handlers, locals,
    /// and parts of the fixed part including context and code fields.
    pub unsafe fn iterate_expressions(this: *const Self, v: *mut RootVisitor) {
        let last_object_offset = StandardFrameConstants::LAST_OBJECT_OFFSET;
        let marker = *memory::<isize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
        );
        let base = FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let limit = FullObjectSlot::with_ptr_ptr(
            memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(last_object_offset as usize)).add(1),
        );
        check!(StackFrame::is_type_marker(marker as usize), c"StackFrame::IsTypeMarker(marker)");
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(base),
            rt::same_bytes(limit),
        );
    }
}

impl JavaScriptFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        // The frame contains the actual argument count (intptr) that should not be
        // visited.
        let argc = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize),
        ));
        let last_object_offset = StandardFrameConstants::LAST_OBJECT_OFFSET;
        let base = FullObjectSlot::with_ptr_ptr(memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let limit = FullObjectSlot::with_ptr_ptr(
            memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(last_object_offset as usize)).add(1),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(base),
            rt::same_bytes(argc),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(argc.base.add_u32(1)),
            rt::same_bytes(limit),
        );
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::gc_safe_lookup_code(this as *const StackFrame),
        );
    }
}

impl InternalFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(this: *const Self, v: *mut RootVisitor) {
        let code = StackFrame::gc_safe_lookup_code(this as *const StackFrame);
        StackFrame::iterate_pc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
        // Internal frames typically do not receive any arguments, hence their stack
        // only contains tagged pointers.
        // We are misusing the has_tagged_outgoing_params flag here to tell us whether
        // the full stack frame contains only tagged pointers or only raw values.
        // This is used for the WasmCompileLazy builtin, where we actually pass
        // untagged arguments and also store untagged values on the stack.
        if GcSafeCode::has_tagged_outgoing_params(code.arrow()) {
            CommonFrame::iterate_expressions(this as *const CommonFrame, v);
        }
    }
}

// -------------------------------------------------------------------------

/// Predictably converts PC to uint32 by calculating offset of the PC in
/// from the embedded builtins start or from respective MemoryChunk.
pub unsafe fn pc_address_for_hashing(isolate: *mut Isolate, address: usize) -> u32 {
    let mut hashable_address: u32 = 0;
    if OffHeapInstructionStream::try_get_address_for_hashing(isolate, address, &raw mut hashable_address) {
        return hashable_address;
    }
    object_address_for_hashing(address)
}

impl InnerPointerToCodeCache {
    pub unsafe fn get_cache_entry(this: *mut Self, inner_pointer: usize) -> *mut InnerPointerToCodeCacheEntry {
        let hash = hash32(pc_address_for_hashing((*this).isolate, inner_pointer));
        let index = hash & (Self::INNER_POINTER_TO_CODE_CACHE_SIZE - 1) as u32;
        let entry = Self::cache(this, index as i32);
        if (*entry).inner_pointer == inner_pointer {
            // Why this DCHECK holds is nontrivial:
            //
            // - the cache is filled lazily on calls to this function.
            // - this function may be called while GC, and in particular
            //   MarkCompactCollector::update_pointers_after_evacuation, is in progress.
            // - the cache is cleared at the end of update_pointers_after_evacuation.
            // - now, why does pointer equality hold even during moving GC?
            // - .. because gc_safe_find_code_for_inner_pointer does not follow forwarding
            //   pointers and always returns the old object (which is still valid,
            //   *except* for the map_word).
        } else {
            // Because this code may be interrupted by a profiling signal that
            // also queries the cache, we cannot update inner_pointer before the code
            // has been set. Otherwise, we risk trying to use a cache entry before
            // the code has been computed.
            optional::<Tagged<GcSafeCode>>::assign_v(
                &raw mut (*entry).code,
                Heap::gc_safe_find_code_for_inner_pointer(Isolate::heap((*this).isolate), inner_pointer),
            );
            InnerPointerToCodeCacheEntry::reset_safepoint(entry);
            (*entry).inner_pointer = inner_pointer;
        }
        entry
    }
}

pub unsafe fn builtin_continuation_mode_is_with_catch(mode: BuiltinContinuationMode) -> bool {
    match mode {
        BuiltinContinuationMode::STUB | BuiltinContinuationMode::JAVASCRIPT => false,
        BuiltinContinuationMode::JAVASCRIPT_WITH_CATCH | BuiltinContinuationMode::JAVASCRIPT_HANDLE_EXCEPTION => true,
    }
}

impl UnoptimizedFrameInfo {
    pub unsafe fn construct(
        this: *mut Self,
        parameters_count_with_receiver: i32,
        translation_height: i32,
        is_topmost: bool,
        pad_arguments: bool,
        frame_info_kind: FrameInfoKind,
    ) {
        let locals_count = translation_height;
        (*this).register_stack_slot_count = UnoptimizedFrameConstants::register_stack_slot_count(locals_count) as u32;
        let maybe_additional_slots: i32 = if is_topmost || matches!(frame_info_kind, FrameInfoKind::Conservative) {
            THE_ACCUMULATOR + TOP_OF_STACK_PADDING
        } else {
            0
        };
        (*this).frame_size_in_bytes_without_fixed = (*this)
            .register_stack_slot_count
            .wrapping_add(maybe_additional_slots as u32)
            .wrapping_mul(SYSTEM_POINTER_SIZE as u32);
        // The 'fixed' part of the frame consists of the incoming parameters and
        // the part described by InterpreterFrameConstants. This will include
        // argument padding, when needed.
        let parameter_padding_slots: i32 =
            if pad_arguments { argument_padding_slots(parameters_count_with_receiver) } else { 0 };
        let fixed_frame_size = UnoptimizedFrameConstants::FIXED_FRAME_SIZE.wrapping_add(
            parameters_count_with_receiver.wrapping_add(parameter_padding_slots).wrapping_mul(SYSTEM_POINTER_SIZE),
        );
        (*this).frame_size_in_bytes = (*this).frame_size_in_bytes_without_fixed.wrapping_add(fixed_frame_size as u32);
    }
}

pub const THE_ACCUMULATOR: i32 = 1;

pub const TOP_OF_STACK_PADDING: i32 = 0;

impl UnoptimizedFrameInfo {
    pub unsafe fn get_stack_size_for_additional_arguments(parameters_count: i32) -> u32 {
        parameters_count.wrapping_add(argument_padding_slots(parameters_count)).wrapping_mul(SYSTEM_POINTER_SIZE) as u32
    }
}

impl ConstructStubFrameInfo {
    pub unsafe fn construct(
        this: *mut Self,
        translation_height: i32,
        is_topmost: bool,
        frame_info_kind: FrameInfoKind,
    ) {
        // Note: This is according to the Translation's notion of 'parameters' which
        // differs to that of the SharedFunctionInfo, e.g. by including the receiver.
        let parameters_count = translation_height;
        // If the construct frame appears to be topmost we should ensure that the
        // value of result register is preserved during continuation execution.
        // We do this here by "pushing" the result of the constructor function to
        // the top of the reconstructed stack and popping it in
        // {Builtin::NotifyDeoptimized}.

        let argument_padding = argument_padding_slots(parameters_count);
        let adjusted_height: i32 = if is_topmost || matches!(frame_info_kind, FrameInfoKind::Conservative) {
            parameters_count.wrapping_add(argument_padding).wrapping_add(THE_RESULT)
                + CONSTRUCT_STUB_FRAME_INFO_TOP_OF_STACK_PADDING
        } else {
            parameters_count.wrapping_add(argument_padding)
        };
        (*this).frame_size_in_bytes_without_fixed = adjusted_height.wrapping_mul(SYSTEM_POINTER_SIZE) as u32;
        (*this).frame_size_in_bytes =
            (*this).frame_size_in_bytes_without_fixed.wrapping_add(ConstructFrameConstants::FIXED_FRAME_SIZE as u32);
    }
}

// If the construct frame appears to be topmost we should ensure that the
// value of result register is preserved during continuation execution.
// We do this here by "pushing" the result of the constructor function to
// the top of the reconstructed stack and popping it in
// {Builtin::NotifyDeoptimized}.

pub const CONSTRUCT_STUB_FRAME_INFO_TOP_OF_STACK_PADDING: i32 = 0;

pub const THE_RESULT: i32 = 1;

impl FastConstructStubFrameInfo {
    pub unsafe fn construct(this: *mut Self, is_topmost: bool) {
        // If the construct frame appears to be topmost we should ensure that the
        // value of result register is preserved during continuation execution.
        // We do this here by "pushing" the result of the constructor function to
        // the top of the reconstructed stack and popping it in
        // {Builtin::NotifyDeoptimized}.

        let adjusted_height = argument_padding_slots(1).wrapping_add(if is_topmost {
            FAST_CONSTRUCT_STUB_FRAME_INFO_THE_RESULT + FAST_CONSTRUCT_STUB_FRAME_INFO_TOP_OF_STACK_PADDING
        } else {
            0
        });
        (*this).frame_size_in_bytes_without_fixed = adjusted_height.wrapping_mul(SYSTEM_POINTER_SIZE) as u32;
        (*this).frame_size_in_bytes = (*this)
            .frame_size_in_bytes_without_fixed
            .wrapping_add(FastConstructFrameConstants::FIXED_FRAME_SIZE as u32);
    }
}

// If the construct frame appears to be topmost we should ensure that the
// value of result register is preserved during continuation execution.
// We do this here by "pushing" the result of the constructor function to
// the top of the reconstructed stack and popping it in
// {Builtin::NotifyDeoptimized}.

pub const FAST_CONSTRUCT_STUB_FRAME_INFO_TOP_OF_STACK_PADDING: i32 = 0;

pub const FAST_CONSTRUCT_STUB_FRAME_INFO_THE_RESULT: i32 = 1;

impl BuiltinContinuationFrameInfo {
    pub unsafe fn construct(
        this: *mut Self,
        translation_height: i32,
        continuation_descriptor: *const CallInterfaceDescriptor,
        register_config: *const RegisterConfiguration,
        is_topmost: bool,
        deopt_kind: DeoptimizeKind,
        continuation_mode: BuiltinContinuationMode,
        frame_info_kind: FrameInfoKind,
    ) {
        let is_conservative = matches!(frame_info_kind, FrameInfoKind::Conservative);
        // Note: This is according to the Translation's notion of 'parameters' which
        // differs to that of the SharedFunctionInfo, e.g. by including the receiver.
        let parameters_count = translation_height;
        (*this).frame_has_result_stack_slot = !is_topmost || matches!(deopt_kind, DeoptimizeKind::Lazy);
        let result_slot_count: i32 = if (*this).frame_has_result_stack_slot || is_conservative { 1 } else { 0 };
        let exception_slot_count: i32 =
            if builtin_continuation_mode_is_with_catch(continuation_mode) || is_conservative { 1 } else { 0 };
        let allocatable_register_count = RegisterConfiguration::num_allocatable_general_registers(register_config);
        let padding_slot_count = BuiltinContinuationFrameConstants::padding_slot_count(allocatable_register_count);
        let register_parameter_count = (*continuation_descriptor).get_register_parameter_count();
        (*this).translated_stack_parameter_count = parameters_count.wrapping_sub(register_parameter_count) as u32;
        (*this).stack_parameter_count = (*this)
            .translated_stack_parameter_count
            .wrapping_add(result_slot_count as u32)
            .wrapping_add(exception_slot_count as u32);
        let stack_param_pad_count = argument_padding_slots((*this).stack_parameter_count as i32);
        // If the builtins frame appears to be topmost we should ensure that the
        // value of result register is preserved during continuation execution.
        // We do this here by "pushing" the result of callback function to the
        // top of the reconstructed stack and popping it in
        // {Builtin::NotifyDeoptimized}.
        let push_result_count: i32 = if is_topmost || is_conservative {
            BUILTIN_CONTINUATION_FRAME_INFO_THE_RESULT + BUILTIN_CONTINUATION_FRAME_INFO_TOP_OF_STACK_PADDING
        } else {
            0
        };
        (*this).frame_size_in_bytes = (SYSTEM_POINTER_SIZE as u32)
            .wrapping_mul(
                (*this)
                    .stack_parameter_count
                    .wrapping_add(stack_param_pad_count as u32)
                    .wrapping_add(allocatable_register_count as u32)
                    .wrapping_add(padding_slot_count as u32)
                    .wrapping_add(push_result_count as u32),
            )
            .wrapping_add(BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE as u32);
        (*this).frame_size_in_bytes_above_fp = SYSTEM_POINTER_SIZE
            .wrapping_mul(allocatable_register_count.wrapping_add(padding_slot_count).wrapping_add(push_result_count))
            .wrapping_add(
                BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE - CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP,
            ) as u32;
    }
}

/// If the builtins frame appears to be topmost we should ensure that the
/// value of result register is preserved during continuation execution.
/// We do this here by "pushing" the result of callback function to the
/// top of the reconstructed stack and popping it in
/// {Builtin::NotifyDeoptimized}.
pub const BUILTIN_CONTINUATION_FRAME_INFO_TOP_OF_STACK_PADDING: i32 = 0;

pub const BUILTIN_CONTINUATION_FRAME_INFO_THE_RESULT: i32 = 1;
