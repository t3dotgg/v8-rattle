// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frames-inl.h, src/execution/frames.cc, src/execution/frames.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, Internals, NULL_ADDRESS, SMI_TAG, SMI_TAG_MASK, SMI_TAG_SIZE,
};
use crate::lib::algorithm::reverse;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::get_0;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorSharedFunctionInfoHandle, VectorSharedFunctionInfoTagged};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api_arguments::{FunctionCallbackArguments, PropertyCallbackArguments};
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::bounds::is_in_range_3;
use crate::src::base::flags::bitand_4;
use crate::src::base::hashing::hash32;
use crate::src::base::logging::{
    check, check_le, check_not_null, cmp_eq_impl_5, cmp_ne_impl_usize, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::memory::memory;
use crate::src::base::platform::memory::free;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, CallInterfaceDescriptorDataFlag};
use crate::src::codegen::machine_type::{MachineRepresentation, is_any_tagged};
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointEntry, MaglevSafepointTable};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::safepoint_table::{SafepointEntry, SafepointTable};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::x64::register_x64::{Register, argument_padding_slots};
use crate::src::common::assert_scope::{AllowSideEffectsInInterruptHandler, DisallowGarbageCollection};
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationSpace, AllocationType, BITS_PER_BYTE, DOUBLE_SIZE, DeoptimizeKind,
    FUNCTION_ENTRY_BYTECODE_OFFSET, NO_SOURCE_POSITION, PC_ON_STACK_SIZE, RELAXED_LOAD, SYSTEM_POINTER_SIZE,
    StackFrameId, has_smi_tag, kDontAdaptArgumentsSentinel, kJSArgcReceiverSlots,
};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::bits::{count_trailing_zeros_u32, count_trailing_zeros_u8};
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_object_object, cmp_eq_impl_lhs_the_hole};
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::copies::lib::tuple;
use crate::src::copies::lib::tuple::{TupleAbstractCode, TupleSourcePosition};
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::translated_state::{TranslatedFrame, TranslatedFrameKind, TranslatedState};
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
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::execution::x64::frame_constants_x64::{
    EntryFrameConstants, PARAMETER_SPILLS_OFFSET, WasmDebugBreakFrameConstants, WasmLiftoffSetupFrameConstants,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSharedFunctionInfo, Handle, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::ic::ic_stats::ICStats;
use crate::src::interpreter::bytecode_register;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, code_kind_can_deoptimize, code_kind_to_marker};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::debug_objects::StackFrameInfo;
use crate::src::objects::deoptimization_data::{DeoptimizationData, DeoptimizationFrameTranslationIterator};
use crate::src::objects::heap_object::{
    HeapObject, is_context, is_js_function, is_js_function_heap_object, is_script, is_string,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, object_address_for_hashing, short_print};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::scope_info::{ScopeInfo, ne};
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SourceCodeOf, print_source_code_of};
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::allocation::alloc_zero_filled;
use crate::src::utils::utils::{BytecodeOffset, printf_io_file};
use crate::src::wasm::stacks::{JumpBuffer, StackMemory, StackState, StackSwitchInfo};
use crate::src::wasm::value_type::{CanonicalSig, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_engine::{get_wasm_code_manager, get_wasm_stack_entry_wrapper_cache};
use crate::src::wasm::wasm_linkage::{
    FP_PARAM_REGISTERS, GP_PARAM_REGISTERS, LinkageLocationAllocator, SIMD128_PARAM_REGISTERS,
};
use crate::src::wasm::wasm_module::get_source_position;
use crate::src::wasm::wasm_objects::{WasmImportData, WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::bits::is_power_of_two_i32, src::execution::frame_constants::WasmExitFrameConstants,
    src::heap::heap::HeapState, src::objects::heap_object::is_function_template_info,
    src::objects::heap_object::is_function_template_info_heap_object, src::objects::heap_object::is_js_receiver,
};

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
    pub vptr: Ptr<rt::Table>,
    pub iterator: Ptr<StackFrameIteratorBase>,
    pub isolate: Ptr<Isolate>,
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
    pub pc_address: Ptr<usize>,
    pub callee_fp: usize,
    pub callee_pc: usize,
    pub constant_pool_address: Ptr<usize>,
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
            pc_address: Ptr::null(),
            callee_fp: NULL_ADDRESS,
            callee_pc: NULL_ADDRESS,
            constant_pool_address: Ptr::null(),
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
    // DCHECK_GE(type, 0);
    pub unsafe fn type_to_marker(type_: StackFrameType) -> i32 { ((type_ as i32) << SMI_TAG_SIZE) | SMI_TAG }

    /// Convert a marker back to a stack frame type.
    ///
    /// Unlike the return value of type_to_marker, this takes an intptr_t, as that is
    /// the type of the value on the stack.
    #[inline]
    // DCHECK(is_type_marker(marker));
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
    pub unsafe fn is_entry(&self) -> bool { self.type_() == Self::ENTRY }

    #[inline]
    pub unsafe fn is_construct_entry(&self) -> bool { self.type_() == Self::CONSTRUCT_ENTRY }

    #[inline]
    pub unsafe fn is_exit(&self) -> bool { self.type_() == Self::EXIT }

    #[inline]
    pub unsafe fn is_optimized_js(&self) -> bool {
        const { assert!(Self::TURBOFAN_JS as i32 == Self::MAGLEV as i32 + 1) };
        is_in_range_3(self.type_(), Self::MAGLEV, Self::TURBOFAN_JS)
    }

    #[inline]
    pub unsafe fn is_unoptimized_js(&self) -> bool {
        const { assert!(Self::BASELINE as i32 == Self::INTERPRETED as i32 + 1) };
        is_in_range_3(self.type_(), Self::INTERPRETED, Self::BASELINE)
    }

    #[inline]
    pub unsafe fn is_interpreted(&self) -> bool { self.type_() == Self::INTERPRETED }

    #[inline]
    pub unsafe fn is_baseline(&self) -> bool { self.type_() == Self::BASELINE }

    #[inline]
    pub unsafe fn is_maglev(&self) -> bool { self.type_() == Self::MAGLEV }

    #[inline]
    pub unsafe fn is_turbofan_js(&self) -> bool { self.type_() == Self::TURBOFAN_JS }

    #[inline]
    pub unsafe fn is_wasm(&self) -> bool { self.type_() == Self::WASM }

    #[inline]
    pub unsafe fn is_c_wasm_entry(&self) -> bool { self.type_() == Self::C_WASM_ENTRY }

    #[inline]
    pub unsafe fn is_wasm_debug_break(&self) -> bool { self.type_() == Self::WASM_DEBUG_BREAK }

    #[inline]
    pub unsafe fn is_wasm_to_js(&self) -> bool { self.type_() == Self::WASM_TO_JS }

    #[inline]
    pub unsafe fn is_js_to_wasm(&self) -> bool { self.type_() == Self::JS_TO_WASM }

    #[inline]
    pub unsafe fn is_construct(&self) -> bool { self.type_() == Self::CONSTRUCT }

    #[inline]
    pub unsafe fn is_fast_construct(&self) -> bool { self.type_() == Self::FAST_CONSTRUCT }

    #[inline]
    pub unsafe fn is_builtin_exit(&self) -> bool { self.type_() == Self::BUILTIN_EXIT }

    #[inline]
    pub unsafe fn is_api_named_accessor_exit(&self) -> bool { self.type_() == Self::API_NAMED_ACCESSOR_EXIT }

    #[inline]
    pub unsafe fn is_api_indexed_accessor_exit(&self) -> bool { self.type_() == Self::API_INDEXED_ACCESSOR_EXIT }

    #[inline]
    pub unsafe fn is_api_callback_exit(&self) -> bool { self.type_() == Self::API_CALLBACK_EXIT }

    #[inline]
    pub unsafe fn is_java_script(t: StackFrameType) -> bool {
        const { assert!(Self::INTERPRETED as i32 + 1 == Self::BASELINE as i32) };
        const { assert!(Self::BASELINE as i32 + 1 == Self::MAGLEV as i32) };
        const { assert!(Self::MAGLEV as i32 + 1 == Self::TURBOFAN_JS as i32) };
        t as i32 >= Self::INTERPRETED as i32 && t as i32 <= Self::TURBOFAN_JS as i32
    }

    #[inline]
    pub unsafe fn is_javascript(&self) -> bool { Self::is_java_script(self.type_()) }

    /// Accessors.
    #[inline]
    // DCHECK(!in_fast_c_call());
    pub unsafe fn sp(&self) -> usize { self.state.sp }

    #[inline]
    pub unsafe fn fp(&self) -> usize { self.state.fp }

    #[inline]
    pub unsafe fn callee_fp(&self) -> usize { self.state.callee_fp }

    #[inline]
    pub unsafe fn callee_pc(&self) -> usize { self.state.callee_pc }

    #[inline]
    pub unsafe fn caller_sp(&self) -> usize { self.get_caller_stack_pointer() }

    #[inline]
    pub unsafe fn iteration_depth(&self) -> u32 { self.state.iteration_depth }

    #[inline]
    pub unsafe fn is_profiler_entry_frame(&self) -> bool { self.state.is_profiler_entry_frame }

    #[inline]
    pub unsafe fn is_stack_exit_frame(&self) -> bool { self.state.is_stack_exit_frame }

    /// If the stack pointer is missing, this is a fast C call frame. For such
    /// frames we cannot compute a stack pointer because of the missing ExitFrame.
    #[inline]
    pub unsafe fn in_fast_c_call(&self) -> bool { self.state.sp == NULL_ADDRESS }

    #[inline]
    pub unsafe fn pc_address(&self) -> Ptr<usize> { self.state.pc_address }

    #[inline]
    pub unsafe fn constant_pool_address(&self) -> Ptr<usize> { self.state.constant_pool_address }

    /// Get the id of this stack frame.
    #[inline]
    pub unsafe fn id(&self) -> StackFrameId { self.caller_sp() as StackFrameId }

    /// Get the type of this frame.
    #[inline(always)]
    pub unsafe fn type_(&self) -> StackFrameType { ((*self.p().cast::<Ptr<StackFrameVtable>>()).type_)(self.p().raw()) }

    /// Get the code associated with this frame. The result might be a Code object
    /// or an empty value.
    /// This method is used by Isolate::push_stack_trace_and_die() for collecting a
    /// stack trace on fatal error and thus it might be called in the middle of GC
    /// and should be as safe as possible.
    #[inline(always)]
    pub unsafe fn unchecked_code(&self) -> TaggedHeapObject {
        ((*self.p().cast::<Ptr<StackFrameVtable>>()).unchecked_code)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        ((*self.p().cast::<Ptr<StackFrameVtable>>()).iterate)(self.p().raw(), v.raw())
    }
}

impl StackFramePrintMode {
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::DETAILS as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl StackFrame {
    #[inline(always)]
    pub unsafe fn dyn_print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        ((*self.p().cast::<Ptr<StackFrameVtable>>()).print)(
            self.p().raw(),
            accumulator.raw(),
            mode as u32,
            index,
            rt::same_bytes(allow_allocation),
        )
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    /// Compute the stack pointer for the calling frame.
    #[inline(always)]
    pub unsafe fn get_caller_stack_pointer(&self) -> usize {
        ((*self.p().cast::<Ptr<StackFrameVtable>>()).get_caller_stack_pointer)(self.p().raw())
    }

    /// Fill in the state of the calling frame.
    #[inline(always)]
    pub unsafe fn compute_caller_state(&self, state: Ptr<StackFrameState>) {
        ((*self.p().cast::<Ptr<StackFrameVtable>>()).compute_caller_state)(self.p().raw(), state.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_get_caller_state(&self, state: Ptr<StackFrameState>) -> StackFrameType {
        ((*self.p().cast::<Ptr<StackFrameVtable>>()).get_caller_state)(self.p().raw(), state.raw())
    }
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
    type_info: ptr::null(),
    slots: StackFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| rt::pure_virtual(),
        iterate: |p0, p1| rt::pure_virtual(),
        print: |p0, p1, p2, p3, p4| unsafe {
            (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| rt::pure_virtual(),
        compute_caller_state: |p0, p1| rt::pure_virtual(),
        get_caller_state: |p0, p1| unsafe { (*p0).get_caller_state(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary {
    pub bytes: [u64; 6],
}

impl FrameSummary {
    #[inline(always)]
    pub unsafe fn base(&self) -> Ptr<FrameSummaryBase> { Ptr::new(&raw const self.bytes as *mut FrameSummaryBase) }

    #[inline(always)]
    pub unsafe fn javascript_summary(&self) -> Ptr<JavaScriptFrameSummary> {
        Ptr::new(&raw const self.bytes as *mut JavaScriptFrameSummary)
    }

    #[inline(always)]
    pub unsafe fn builtin_summary(&self) -> Ptr<BuiltinFrameSummary> {
        Ptr::new(&raw const self.bytes as *mut BuiltinFrameSummary)
    }

    #[inline(always)]
    pub unsafe fn wasm_summary(&self) -> Ptr<WasmFrameSummary> {
        Ptr::new(&raw const self.bytes as *mut WasmFrameSummary)
    }

    #[inline(always)]
    pub unsafe fn wasm_inlined_summary(&self) -> Ptr<WasmInlinedFrameSummary> {
        Ptr::new(&raw const self.bytes as *mut WasmInlinedFrameSummary)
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
    pub isolate: Ptr<Isolate>,
    pub kind: FrameSummaryKind,
}

impl FrameSummaryBase {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, kind: FrameSummaryKind) -> Self { Self { isolate, kind } }

    #[inline]
    pub unsafe fn isolate(self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn kind(self) -> FrameSummaryKind { self.kind }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptFrameSummary {
    pub base: FrameSummaryBase,
    pub receiver: Handle<Object>,
    pub function: Handle_2<JSFunction>,
    pub abstract_code: Handle_2<AbstractCode>,
    pub code_offset: i32,
    pub is_constructor: bool,
}

rt::derives!(JavaScriptFrameSummary, base: FrameSummaryBase);

impl JavaScriptFrameSummary {
    #[inline]
    pub unsafe fn receiver(&self) -> Handle<Object> { self.receiver }

    #[inline]
    pub unsafe fn function(&self) -> Handle_2<JSFunction> { self.function }

    #[inline]
    pub unsafe fn abstract_code(&self) -> Handle_2<AbstractCode> { self.abstract_code }

    #[inline]
    pub unsafe fn code_offset(&self) -> i32 { self.code_offset }

    #[inline]
    pub unsafe fn is_constructor(&self) -> bool { self.is_constructor }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrameSummary {
    pub base: FrameSummaryBase,
    pub instance_data: Handle_2<WasmTrustedInstanceData>,
    pub code: Ptr<WasmCode>,
    pub byte_offset: i32,
    pub function_index: i32,
}

rt::derives!(WasmFrameSummary, base: FrameSummaryBase);

impl WasmFrameSummary {
    #[inline]
    pub unsafe fn code(&self) -> Ptr<WasmCode> { self.code }

    /// Returns the wire bytes offset relative to the function entry.
    #[inline]
    pub unsafe fn code_offset(&self) -> i32 { self.byte_offset }

    #[inline]
    pub unsafe fn is_constructor(&self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(&self) -> bool { true }

    #[inline]
    pub unsafe fn source_statement_position(&self) -> i32 { self.source_position() }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data(&self) -> DirectHandle<WasmTrustedInstanceData> {
        DirectHandle::from_handle(self.instance_data)
    }
}

/// Summary of a wasm frame inlined into JavaScript. (Wasm frames inlined into
/// wasm are expressed by a WasmFrameSummary.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlinedFrameSummary {
    pub base: FrameSummaryBase,
    pub instance_data: Handle_2<WasmTrustedInstanceData>,
    pub function_index: i32,
    /// relative to function offset.
    pub op_wire_bytes_offset: i32,
}

rt::derives!(WasmInlinedFrameSummary, base: FrameSummaryBase);

impl WasmInlinedFrameSummary {
    #[inline]
    pub unsafe fn wasm_trusted_instance_data(&self) -> DirectHandle<WasmTrustedInstanceData> {
        DirectHandle::from_handle(self.instance_data)
    }

    #[inline]
    pub unsafe fn code_offset(&self) -> i32 { self.op_wire_bytes_offset }

    #[inline]
    pub unsafe fn is_constructor(&self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(&self) -> bool { true }

    #[inline]
    pub unsafe fn source_statement_position(&self) -> i32 { self.source_position() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrameSummary {
    pub isolate: Ptr<Isolate>,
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

rt::derives!(BuiltinFrameSummary as FrameSummaryBase);

impl FrameSummary {
    #[inline]
    pub unsafe fn from_java_script_frame_summary(summ: JavaScriptFrameSummary) -> Self {
        let this = Self { bytes: [0; 6] };
        *this.javascript_summary().m() = summ;
        this
    }

    #[inline]
    pub unsafe fn from_wasm_inlined_frame_summary(summ: WasmInlinedFrameSummary) -> Self {
        let this = Self { bytes: [0; 6] };
        *this.wasm_inlined_summary().m() = summ;
        this
    }

    #[inline]
    pub unsafe fn new(summ: WasmFrameSummary) -> Self {
        let this = Self { bytes: [0; 6] };
        *this.wasm_summary().m() = summ;
        this
    }

    #[inline]
    pub unsafe fn from_builtin_frame_summary(summ: BuiltinFrameSummary) -> Self {
        let this = Self { bytes: [0; 6] };
        *this.builtin_summary().m() = summ;
        this
    }

    #[inline]
    // DCHECK_EQ(base.kind(), kind);
    pub unsafe fn as_builtin(&self) -> Ptr<BuiltinFrameSummary> { self.builtin_summary() }

    #[inline]
    // DCHECK_EQ(base.kind(), kind);
    pub unsafe fn as_java_script(&self) -> Ptr<JavaScriptFrameSummary> { self.javascript_summary() }

    #[inline]
    // DCHECK_EQ(base.kind(), kind);
    pub unsafe fn as_wasm(&self) -> Ptr<WasmFrameSummary> { self.wasm_summary() }

    #[inline]
    // DCHECK_EQ(base.kind(), kind);
    pub unsafe fn as_wasm_inlined(&self) -> Ptr<WasmInlinedFrameSummary> { self.wasm_inlined_summary() }

    #[inline]
    pub unsafe fn is_builtin(&self) -> bool { matches!(self.base().kind(), FrameSummaryKind::BUILTIN) }

    #[inline]
    pub unsafe fn is_java_script(&self) -> bool { matches!(self.base().kind(), FrameSummaryKind::JAVASCRIPT) }

    #[inline]
    pub unsafe fn is_wasm(&self) -> bool { matches!(self.base().kind(), FrameSummaryKind::WASM) }

    #[inline]
    pub unsafe fn is_wasm_inlined(&self) -> bool { matches!(self.base().kind(), FrameSummaryKind::WASM_INLINED) }
}

impl rt::Destroy for FrameSummary {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameSummary) { FrameSummary::destroy(&*this) }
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
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.frames.construct_move_frame_summary(other.frames.p());
        self.m().top_frame_is_construct_call = other.top_frame_is_construct_call;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.frames.assign_move_frame_summary(other.frames.p());
        self.m().top_frame_is_construct_call = other.top_frame_is_construct_call;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.frames.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.frames.construct();
        self.m().top_frame_is_construct_call = false;
    }

    #[inline]
    pub unsafe fn construct_with_summary(&self, summary: Ptr<FrameSummary>) {
        self.m().frames = rt::zeroed!(SmallVector<FrameSummary, 3>);
        self.frames.construct();
        self.m().top_frame_is_construct_call = false;
        self.frames.push_back_frame_summary(Ptr::to(&mut rt::scoped(*summary).0));
    }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.frames.size() as i32 }
}

impl rt::Destroy for FrameSummaries {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameSummaries) { FrameSummaries::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrame {
    pub base: StackFrame,
}

rt::derives!(CommonFrame, base: StackFrame);

impl CommonFrame {
    #[inline(always)]
    pub unsafe fn dyn_context(&self) -> TaggedObject {
        ((*self.p().cast::<Ptr<CommonFrameVtable>>()).context)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_position(&self) -> i32 { ((*self.p().cast::<Ptr<CommonFrameVtable>>()).position)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        ((*self.p().cast::<Ptr<CommonFrameVtable>>()).summarize)(
            ret.raw(),
            self.p().raw(),
            rt::same_bytes(allow_allocation),
        )
    }

    #[inline]
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> {
        // It is always safe to cast to common.
        frame.cast()
    }

    #[inline(always)]
    pub unsafe fn dyn_get_expression_address(&self, n: i32) -> usize {
        ((*self.p().cast::<Ptr<CommonFrameVtable>>()).get_expression_address)(self.p().raw(), n)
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
    type_info: ptr::null(),
    slots: CommonFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| rt::pure_virtual(),
        iterate: |p0, p1| rt::pure_virtual(),
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { (*p0).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { (*p0).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { (*p0).context() },
        position: |p0| unsafe { (*p0).position() },
        summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { (*p0).get_expression_address(p1) },
    },
},));

/// This frame is used for TF-optimized code without JS linkage, but
/// contains the context instead of a type marker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanStubWithContextFrame {
    pub base: CommonFrame,
}

rt::derives!(TurbofanStubWithContextFrame, base: CommonFrame);

impl TurbofanStubWithContextFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::TURBOFAN_STUB_WITH_CONTEXT }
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
        type_info: ptr::null(),
        slots: TurbofanStubWithContextFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { (*p0).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrame {
    pub base: CommonFrame,
}

rt::derives!(TypedFrame, base: CommonFrame);

impl TypedFrame {
    #[inline]
    pub unsafe fn unchecked_code(&self) -> TaggedHeapObject { TaggedHeapObject::new() }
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
    type_info: ptr::null(),
    slots: TypedFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| unsafe { (*p0).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { (*p0).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameWithJSLinkage {
    pub base: CommonFrame,
}

rt::derives!(CommonFrameWithJSLinkage, base: CommonFrame);

impl CommonFrameWithJSLinkage {
    /// Accessors.
    #[inline(always)]
    pub unsafe fn function(&self) -> Tagged<JSFunction> {
        ((*self.p().cast::<Ptr<CommonFrameWithJSLinkageVtable>>()).function)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_compute_parameters_count(&self) -> u32 {
        ((*self.p().cast::<Ptr<CommonFrameWithJSLinkageVtable>>()).compute_parameters_count)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_lookup_exception_handler_in_table(
        &self,
        data: Ptr<i32>,
        prediction: Ptr<CatchPrediction>,
    ) -> i32 {
        ((*self.p().cast::<Ptr<CommonFrameWithJSLinkageVtable>>()).lookup_exception_handler_in_table)(
            self.p().raw(),
            data.raw(),
            prediction.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        ((*self.p().cast::<Ptr<CommonFrameWithJSLinkageVtable>>()).summarize)(
            ret.raw(),
            self.p().raw(),
            rt::same_bytes(allow_allocation),
        )
    }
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
        type_info: ptr::null(),
        slots: CommonFrameWithJSLinkageVtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: |p0| unsafe { (*p0).unchecked_code() },
            iterate: |p0, p1| rt::pure_virtual(),
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
            function: |p0| rt::pure_virtual(),
            receiver: |p0| unsafe { (*p0).receiver() },
            get_parameter: |p0, p1| unsafe { (*p0).get_parameter(p1) },
            compute_parameters_count: |p0| unsafe { (*p0).compute_parameters_count() },
            get_actual_argument_count: |p0| unsafe { (*p0).get_actual_argument_count() },
            lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
                (*p0).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
            },
            is_constructor: |p0| unsafe { (*p0).is_constructor() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameWithJSLinkage {
    pub base: CommonFrameWithJSLinkage,
}

rt::derives!(TypedFrameWithJSLinkage, base: CommonFrameWithJSLinkage);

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
        type_info: ptr::null(),
        slots: TypedFrameWithJSLinkageVtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrameWithJSLinkage).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
            function: |p0| rt::pure_virtual(),
            receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
            get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
            compute_parameters_count: |p0| unsafe {
                Ptr::new(p0 as *mut CommonFrameWithJSLinkage).compute_parameters_count()
            },
            get_actual_argument_count: |p0| unsafe {
                Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_actual_argument_count()
            },
            lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CommonFrameWithJSLinkage)
                    .lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
            },
            is_constructor: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).is_constructor() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptFrame {
    pub base: CommonFrameWithJSLinkage,
}

rt::derives!(JavaScriptFrame, base: CommonFrameWithJSLinkage);

impl JavaScriptFrame {
    #[inline(always)]
    pub unsafe fn type_(&self) -> StackFrameType {
        ((*self.p().cast::<Ptr<JavaScriptFrameVtable>>()).type_)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_get_functions(&self, functions: Ptr<VectorSharedFunctionInfoTagged>) {
        ((*self.p().cast::<Ptr<JavaScriptFrameVtable>>()).get_functions)(self.p().raw(), functions.raw())
    }

    #[inline]
    pub unsafe fn is_unoptimized(&self) -> bool { self.is_unoptimized_js() }

    #[inline]
    pub unsafe fn is_optimized(&self) -> bool { self.is_optimized_js() }

    #[inline]
    pub unsafe fn is_turbofan(&self) -> bool { self.is_turbofan_js() }

    #[inline]
    // DCHECK(frame->is_javascript());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }

    #[inline]
    pub unsafe fn print_frame_kind(&self, accumulator: Ptr<StringStream>) {}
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
    pub get_functions: unsafe fn(*const JavaScriptFrame, *mut VectorSharedFunctionInfoTagged),
    pub print_frame_kind: unsafe fn(*const JavaScriptFrame, *mut StringStream),
}

pub static JAVA_SCRIPT_FRAME_VTABLE: rt::Const<(rt::VTable<JavaScriptFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JavaScriptFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { (*p0).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { (*p0).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut CommonFrameWithJSLinkage).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        function: |p0| unsafe { (*p0).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).compute_parameters_count()
        },
        get_actual_argument_count: |p0| unsafe { (*p0).get_actual_argument_count() },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { (*p0).is_constructor() },
        get_functions: |p0, p1| unsafe { (*p0).get_functions(Ptr::new(p1)) },
        print_frame_kind: |p0, p1| unsafe { (*p0).print_frame_kind(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFrame {
    pub base: TypedFrame,
}

rt::derives!(NativeFrame, base: TypedFrame);

impl NativeFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::NATIVE }

    /// Garbage collection support.
    #[inline]
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {}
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
    type_info: ptr::null(),
    slots: NativeFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { (*p0).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

/// Entry frames are used to enter JavaScript execution from C.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryFrame {
    pub base: TypedFrame,
}

rt::derives!(EntryFrame, base: TypedFrame);

impl EntryFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::ENTRY }

    /// The caller stack pointer for entry frames is always zero. The
    /// real information about the caller frame is available through the
    /// link to the top exit frame.
    #[inline]
    pub unsafe fn get_caller_stack_pointer(&self) -> usize { 0 }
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
    type_info: ptr::null(),
    slots: EntryFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { (*p0).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { (*p0).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { (*p0).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { (*p0).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructEntryFrame {
    pub base: EntryFrame,
}

rt::derives!(ConstructEntryFrame, base: EntryFrame);

impl ConstructEntryFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::CONSTRUCT_ENTRY }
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
        type_info: ptr::null(),
        slots: ConstructEntryFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { (*p0).unchecked_code() },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut EntryFrame).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut EntryFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EntryFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut EntryFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

/// Exit frames are used to exit JavaScript execution and go to C, or to switch
/// out of the current stack for wasm stack-switching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitFrame {
    pub base: TypedFrame,
}

rt::derives!(ExitFrame, base: TypedFrame);

impl ExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::EXIT }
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
    type_info: ptr::null(),
    slots: ExitFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { (*p0).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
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

rt::derives!(BuiltinExitFrame, base: ExitFrame);

impl BuiltinExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::BUILTIN_EXIT }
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
    type_info: ptr::null(),
    slots: BuiltinExitFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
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

rt::derives!(ApiCallbackExitFrame, base: ExitFrame);

impl ApiCallbackExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::API_CALLBACK_EXIT }

    /// Summarize Frame
    #[inline]
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        self.summarize_api_frame(ret, false, allow_allocation);
    }

    #[inline]
    // DCHECK(frame->is_api_callback_exit());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
        type_info: ptr::null(),
        slots: ApiCallbackExitFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).compute_caller_state(Ptr::new(p1)) },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { (*p0).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiConstructExitFrame {
    pub base: ApiCallbackExitFrame,
}

rt::derives!(ApiConstructExitFrame, base: ApiCallbackExitFrame);

impl ApiConstructExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::API_CONSTRUCT_EXIT }

    /// Summarize Frame
    #[inline]
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        self.summarize_api_frame(ret, true, allow_allocation);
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
        type_info: ptr::null(),
        slots: ApiConstructExitFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).compute_caller_state(Ptr::new(p1)) },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut ApiCallbackExitFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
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

rt::derives!(ApiAccessorExitFrame, base: ExitFrame);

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
        type_info: ptr::null(),
        slots: ApiAccessorExitFrameVtable {
            type_: |p0| unsafe { Ptr::new(p0 as *mut ExitFrame).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).compute_caller_state(Ptr::new(p1)) },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

/// Exit frame used for calling named Api accessor/interceptor callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiNamedAccessorExitFrame {
    pub base: ApiAccessorExitFrame,
}

rt::derives!(ApiNamedAccessorExitFrame, base: ApiAccessorExitFrame);

impl ApiNamedAccessorExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::API_NAMED_ACCESSOR_EXIT }

    #[inline]
    // DCHECK(frame->is_api_named_accessor_exit());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
        type_info: ptr::null(),
        slots: ApiNamedAccessorExitFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).compute_caller_state(Ptr::new(p1)) },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut ApiAccessorExitFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

/// Exit frame used for calling indexed Api interceptor callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIndexedAccessorExitFrame {
    pub base: ApiAccessorExitFrame,
}

rt::derives!(ApiIndexedAccessorExitFrame, base: ApiAccessorExitFrame);

impl ApiIndexedAccessorExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::API_INDEXED_ACCESSOR_EXIT }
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
        type_info: ptr::null(),
        slots: ApiIndexedAccessorExitFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).compute_caller_state(Ptr::new(p1)) },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut ApiAccessorExitFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubFrame {
    pub base: TypedFrame,
}

rt::derives!(StubFrame, base: TypedFrame);

impl StubFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::STUB }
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
    type_info: ptr::null(),
    slots: StubFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { (*p0).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedJSFrame {
    pub base: JavaScriptFrame,
}

rt::derives!(OptimizedJSFrame, base: JavaScriptFrame);

impl OptimizedJSFrame {
    #[inline(always)]
    pub unsafe fn find_return_pc_for_trampoline(&self, code: Tagged<Code>, trampoline_pc: i32) -> i32 {
        ((*self.p().cast::<Ptr<OptimizedJSFrameVtable>>()).find_return_pc_for_trampoline)(
            self.p().raw(),
            rt::same_bytes(code),
            trampoline_pc,
        )
    }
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
    pub get_functions: unsafe fn(*const OptimizedJSFrame, *mut VectorSharedFunctionInfoTagged),
    pub print_frame_kind: unsafe fn(*const OptimizedJSFrame, *mut StringStream),
    pub find_return_pc_for_trampoline: unsafe fn(*const OptimizedJSFrame, usize, i32) -> i32,
}

pub static OPTIMIZED_JS_FRAME_VTABLE: rt::Const<(rt::VTable<OptimizedJSFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OptimizedJSFrameVtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut JavaScriptFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        function: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).compute_parameters_count()
        },
        get_actual_argument_count: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_actual_argument_count() },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            (*p0).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).is_constructor() },
        get_functions: |p0, p1| unsafe { (*p0).get_functions(Ptr::new(p1)) },
        print_frame_kind: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).print_frame_kind(Ptr::new(p1)) },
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

rt::derives!(UnoptimizedJSFrame, base: JavaScriptFrame);

impl UnoptimizedJSFrame {
    /// Returns the current offset into the bytecode stream.
    #[inline(always)]
    pub unsafe fn get_bytecode_offset(&self) -> i32 {
        ((*self.p().cast::<Ptr<UnoptimizedJSFrameVtable>>()).get_bytecode_offset)(self.p().raw())
    }

    #[inline]
    // DCHECK(frame->is_unoptimized_js());
    pub unsafe fn cast_mut(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }

    #[inline]
    // DCHECK(frame->is_unoptimized_js());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
    pub get_functions: unsafe fn(*const UnoptimizedJSFrame, *mut VectorSharedFunctionInfoTagged),
    pub print_frame_kind: unsafe fn(*const UnoptimizedJSFrame, *mut StringStream),
    pub get_bytecode_offset: unsafe fn(*const UnoptimizedJSFrame) -> i32,
}

pub static UNOPTIMIZED_JS_FRAME_VTABLE: rt::Const<(rt::VTable<UnoptimizedJSFrameVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnoptimizedJSFrameVtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut JavaScriptFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).context() },
            position: |p0| unsafe { (*p0).position() },
            summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
            get_expression_address: |p0, p1| unsafe { (*p0).get_expression_address(p1) },
            function: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).function() },
            receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
            get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
            compute_parameters_count: |p0| unsafe {
                Ptr::new(p0 as *mut CommonFrameWithJSLinkage).compute_parameters_count()
            },
            get_actual_argument_count: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_actual_argument_count() },
            lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
                (*p0).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
            },
            is_constructor: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).is_constructor() },
            get_functions: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_functions(Ptr::new(p1)) },
            print_frame_kind: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).print_frame_kind(Ptr::new(p1)) },
            get_bytecode_offset: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpretedFrame {
    pub base: UnoptimizedJSFrame,
}

rt::derives!(InterpretedFrame, base: UnoptimizedJSFrame);

impl InterpretedFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::INTERPRETED }

    #[inline]
    // DCHECK(frame->is_interpreted());
    pub unsafe fn cast_mut(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }

    #[inline]
    // DCHECK(frame->is_interpreted());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
    pub get_functions: unsafe fn(*const InterpretedFrame, *mut VectorSharedFunctionInfoTagged),
    pub print_frame_kind: unsafe fn(*const InterpretedFrame, *mut StringStream),
    pub get_bytecode_offset: unsafe fn(*const InterpretedFrame) -> i32,
}

pub static INTERPRETED_FRAME_VTABLE: rt::Const<(rt::VTable<InterpretedFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpretedFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut JavaScriptFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut UnoptimizedJSFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut UnoptimizedJSFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut UnoptimizedJSFrame).get_expression_address(p1) },
        function: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).compute_parameters_count()
        },
        get_actual_argument_count: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_actual_argument_count() },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut UnoptimizedJSFrame).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).is_constructor() },
        get_functions: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_functions(Ptr::new(p1)) },
        print_frame_kind: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).print_frame_kind(Ptr::new(p1)) },
        get_bytecode_offset: |p0| unsafe { (*p0).get_bytecode_offset() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineFrame {
    pub base: UnoptimizedJSFrame,
}

rt::derives!(BaselineFrame, base: UnoptimizedJSFrame);

impl BaselineFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::BASELINE }

    #[inline]
    // DCHECK(frame->is_baseline());
    pub unsafe fn cast_mut(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }

    #[inline]
    // DCHECK(frame->is_baseline());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
    pub get_functions: unsafe fn(*const BaselineFrame, *mut VectorSharedFunctionInfoTagged),
    pub print_frame_kind: unsafe fn(*const BaselineFrame, *mut StringStream),
    pub get_bytecode_offset: unsafe fn(*const BaselineFrame) -> i32,
}

pub static BASELINE_FRAME_VTABLE: rt::Const<(rt::VTable<BaselineFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BaselineFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut JavaScriptFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut UnoptimizedJSFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut UnoptimizedJSFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut UnoptimizedJSFrame).get_expression_address(p1) },
        function: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).compute_parameters_count()
        },
        get_actual_argument_count: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_actual_argument_count() },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut UnoptimizedJSFrame).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).is_constructor() },
        get_functions: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_functions(Ptr::new(p1)) },
        print_frame_kind: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).print_frame_kind(Ptr::new(p1)) },
        get_bytecode_offset: |p0| unsafe { (*p0).get_bytecode_offset() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevFrame {
    pub base: OptimizedJSFrame,
}

rt::derives!(MaglevFrame, base: OptimizedJSFrame);

impl MaglevFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::MAGLEV }

    #[inline]
    // DCHECK(frame->is_maglev());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
    pub get_functions: unsafe fn(*const MaglevFrame, *mut VectorSharedFunctionInfoTagged),
    pub print_frame_kind: unsafe fn(*const MaglevFrame, *mut StringStream),
    pub find_return_pc_for_trampoline: unsafe fn(*const MaglevFrame, usize, i32) -> i32,
}

pub static MAGLEV_FRAME_VTABLE: rt::Const<(rt::VTable<MaglevFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut JavaScriptFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut OptimizedJSFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        function: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).compute_parameters_count()
        },
        get_actual_argument_count: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_actual_argument_count() },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut OptimizedJSFrame).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).is_constructor() },
        get_functions: |p0, p1| unsafe { Ptr::new(p0 as *mut OptimizedJSFrame).get_functions(Ptr::new(p1)) },
        print_frame_kind: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).print_frame_kind(Ptr::new(p1)) },
        find_return_pc_for_trampoline: |p0, p1, p2| unsafe {
            (*p0).find_return_pc_for_trampoline(rt::same_bytes(p1), p2)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanJSFrame {
    pub base: OptimizedJSFrame,
}

rt::derives!(TurbofanJSFrame, base: OptimizedJSFrame);

impl TurbofanJSFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::TURBOFAN_JS }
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
    pub get_functions: unsafe fn(*const TurbofanJSFrame, *mut VectorSharedFunctionInfoTagged),
    pub print_frame_kind: unsafe fn(*const TurbofanJSFrame, *mut StringStream),
    pub find_return_pc_for_trampoline: unsafe fn(*const TurbofanJSFrame, usize, i32) -> i32,
}

pub static TURBOFAN_JS_FRAME_VTABLE: rt::Const<(rt::VTable<TurbofanJSFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurbofanJSFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut JavaScriptFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut OptimizedJSFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        function: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe { (*p0).compute_parameters_count() },
        get_actual_argument_count: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).get_actual_argument_count() },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut OptimizedJSFrame).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).is_constructor() },
        get_functions: |p0, p1| unsafe { Ptr::new(p0 as *mut OptimizedJSFrame).get_functions(Ptr::new(p1)) },
        print_frame_kind: |p0, p1| unsafe { Ptr::new(p0 as *mut JavaScriptFrame).print_frame_kind(Ptr::new(p1)) },
        find_return_pc_for_trampoline: |p0, p1, p2| unsafe {
            (*p0).find_return_pc_for_trampoline(rt::same_bytes(p1), p2)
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

rt::derives!(BuiltinFrame, base: TypedFrameWithJSLinkage);

impl BuiltinFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::BUILTIN }

    #[inline]
    // DCHECK(frame->is_builtin());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
    type_info: ptr::null(),
    slots: BuiltinFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrameWithJSLinkage).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut CommonFrameWithJSLinkage).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        function: |p0| unsafe { (*p0).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe { (*p0).compute_parameters_count() },
        get_actual_argument_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_actual_argument_count()
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).is_constructor() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrame {
    pub base: TypedFrame,
}

rt::derives!(WasmFrame, base: TypedFrame);

impl WasmFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM }

    #[inline(always)]
    pub unsafe fn dyn_wasm_instance(&self) -> Tagged<WasmInstanceObject> {
        ((*self.p().cast::<Ptr<WasmFrameVtable>>()).wasm_instance)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_trusted_instance_data(&self) -> Tagged<WasmTrustedInstanceData> {
        ((*self.p().cast::<Ptr<WasmFrameVtable>>()).trusted_instance_data)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_position(&self) -> i32 { ((*self.p().cast::<Ptr<WasmFrameVtable>>()).position)(self.p().raw()) }

    #[inline]
    // DCHECK(frame->is_wasm() #ifdef V8_ENABLE_DRUMBRAKE && !frame->is_wasm_interpreter_entry() #endif );
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
    type_info: ptr::null(),
    slots: WasmFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { (*p0).context() },
        position: |p0| unsafe { (*p0).position() },
        summarize: |p0, p1, p2| unsafe { (*p1).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        wasm_instance: |p0| unsafe { (*p0).wasm_instance() },
        trusted_instance_data: |p0| unsafe { (*p0).trusted_instance_data() },
        wasm_code: |p0| unsafe {
            let p_ = (*p0).wasm_code();
            p_.raw()
        },
    },
},));

/// Wasm to C-API exit frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExitFrame {
    pub base: WasmFrame,
}

rt::derives!(WasmExitFrame, base: WasmFrame);

impl WasmExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM_EXIT }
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
    type_info: ptr::null(),
    slots: WasmExitFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut WasmFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut WasmFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut WasmFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut WasmFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut WasmFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        wasm_instance: |p0| unsafe { Ptr::new(p0 as *mut WasmFrame).wasm_instance() },
        trusted_instance_data: |p0| unsafe { Ptr::new(p0 as *mut WasmFrame).trusted_instance_data() },
        wasm_code: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut WasmFrame).wasm_code();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugBreakFrame {
    pub base: TypedFrame,
}

rt::derives!(WasmDebugBreakFrame, base: TypedFrame);

impl WasmDebugBreakFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM_DEBUG_BREAK }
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
        type_info: ptr::null(),
        slots: WasmDebugBreakFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                (*p0).print(Ptr::new(p1), StackFramePrintMode::from_raw(p2), p3, rt::same_bytes(p4))
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsFrame {
    pub base: WasmFrame,
}

rt::derives!(WasmToJsFrame, base: WasmFrame);

impl WasmToJsFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM_TO_JS }

    #[inline]
    pub unsafe fn position(&self) -> i32 { 0 }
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
    type_info: ptr::null(),
    slots: WasmToJsFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut WasmFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut WasmFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut WasmFrame).context() },
        position: |p0| unsafe { (*p0).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut WasmFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        wasm_instance: |p0| unsafe { (*p0).wasm_instance() },
        trusted_instance_data: |p0| unsafe { (*p0).trusted_instance_data() },
        wasm_code: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut WasmFrame).wasm_code();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsToWasmFrame {
    pub base: StubFrame,
}

rt::derives!(JsToWasmFrame, base: StubFrame);

impl JsToWasmFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::JS_TO_WASM }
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
    type_info: ptr::null(),
    slots: JsToWasmFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut StubFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut StubFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJspiFrame {
    pub base: ExitFrame,
}

rt::derives!(WasmJspiFrame, base: ExitFrame);

impl WasmJspiFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM_JSPI }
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
    type_info: ptr::null(),
    slots: WasmJspiFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut ExitFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryFrame {
    pub base: TypedFrame,
}

rt::derives!(WasmStackEntryFrame, base: TypedFrame);

impl WasmStackEntryFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM_STACK_ENTRY }

    #[inline]
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {}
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
        type_info: ptr::null(),
        slots: WasmStackEntryFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackExitFrame {
    pub base: TypedFrame,
}

rt::derives!(WasmStackExitFrame, base: TypedFrame);

impl WasmStackExitFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM_STACK_EXIT }

    #[inline]
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {}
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
        type_info: ptr::null(),
        slots: WasmStackExitFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryFrame {
    pub base: StubFrame,
}

rt::derives!(CWasmEntryFrame, base: StubFrame);

impl CWasmEntryFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::C_WASM_ENTRY }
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
    type_info: ptr::null(),
    slots: CWasmEntryFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut StubFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { (*p0).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut StubFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffSetupFrame {
    pub base: TypedFrame,
}

rt::derives!(WasmLiftoffSetupFrame, base: TypedFrame);

impl WasmLiftoffSetupFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::WASM_LIFTOFF_SETUP }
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
        type_info: ptr::null(),
        slots: WasmLiftoffSetupFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe { (*p0).compute_caller_state(Ptr::new(p1)) },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalFrame {
    pub base: TypedFrame,
}

rt::derives!(InternalFrame, base: TypedFrame);

impl InternalFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::INTERNAL }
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
    type_info: ptr::null(),
    slots: InternalFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

/// Construct frames are special trampoline frames introduced to handle
/// function invocations through 'new'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructFrame {
    pub base: InternalFrame,
}

rt::derives!(ConstructFrame, base: InternalFrame);

impl ConstructFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::CONSTRUCT }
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
    type_info: ptr::null(),
    slots: ConstructFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

/// Fast construct frames are special construct trampoline frames that avoid
/// pushing arguments to the stack twice.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructFrame {
    pub base: InternalFrame,
}

rt::derives!(FastConstructFrame, base: InternalFrame);

impl FastConstructFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::FAST_CONSTRUCT }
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
        type_info: ptr::null(),
        slots: FastConstructFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut InternalFrame).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrame {
    pub base: InternalFrame,
}

rt::derives!(BuiltinContinuationFrame, base: InternalFrame);

impl BuiltinContinuationFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::BUILTIN_CONTINUATION }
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
        type_info: ptr::null(),
        slots: BuiltinContinuationFrameVtable {
            type_: |p0| unsafe { (*p0).type_() },
            unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
            iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut InternalFrame).iterate(Ptr::new(p1)) },
            print: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut StackFrame).print(
                    Ptr::new(p1),
                    StackFramePrintMode::from_raw(p2),
                    p3,
                    rt::same_bytes(p4),
                )
            },
            get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
            compute_caller_state: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1))
            },
            get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
            context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
            position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
            summarize: |p0, p1, p2| unsafe {
                Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2))
            },
            get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationFrame {
    pub base: TypedFrameWithJSLinkage,
}

rt::derives!(JavaScriptBuiltinContinuationFrame, base: TypedFrameWithJSLinkage);

impl JavaScriptBuiltinContinuationFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION }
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
    type_info: ptr::null(),
    slots: JavaScriptBuiltinContinuationFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrameWithJSLinkage).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { (*p0).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut CommonFrameWithJSLinkage).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        function: |p0| unsafe { (*p0).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe { (*p0).compute_parameters_count() },
        get_actual_argument_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_actual_argument_count()
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).is_constructor() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationWithCatchFrame {
    pub base: JavaScriptBuiltinContinuationFrame,
}

rt::derives!(JavaScriptBuiltinContinuationWithCatchFrame, base: JavaScriptBuiltinContinuationFrame);

impl JavaScriptBuiltinContinuationWithCatchFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH }

    #[inline]
    // DCHECK(frame->is_javascript_builtin_with_catch_continuation());
    pub unsafe fn cast(frame: Ptr<StackFrame>) -> Ptr<Self> { frame.cast() }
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
    type_info: ptr::null(),
    slots: JavaScriptBuiltinContinuationWithCatchFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).unchecked_code() },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrameWithJSLinkage).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptBuiltinContinuationFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe {
            Ptr::new(p1 as *mut CommonFrameWithJSLinkage).summarize(Ptr::new(p0), rt::same_bytes(p2))
        },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
        function: |p0| unsafe { Ptr::new(p0 as *mut JavaScriptBuiltinContinuationFrame).function() },
        receiver: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).receiver() },
        get_parameter: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_parameter(p1) },
        compute_parameters_count: |p0| unsafe {
            Ptr::new(p0 as *mut JavaScriptBuiltinContinuationFrame).compute_parameters_count()
        },
        get_actual_argument_count: |p0| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).get_actual_argument_count()
        },
        lookup_exception_handler_in_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CommonFrameWithJSLinkage).lookup_exception_handler_in_table(Ptr::new(p1), Ptr::new(p2))
        },
        is_constructor: |p0| unsafe { Ptr::new(p0 as *mut CommonFrameWithJSLinkage).is_constructor() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpFrame {
    pub base: TypedFrame,
}

rt::derives!(IrregexpFrame, base: TypedFrame);

impl IrregexpFrame {
    #[inline]
    pub unsafe fn type_(&self) -> StackFrameType { StackFrame::IRREGEXP }

    #[inline]
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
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
    type_info: ptr::null(),
    slots: IrregexpFrameVtable {
        type_: |p0| unsafe { (*p0).type_() },
        unchecked_code: |p0| unsafe { Ptr::new(p0 as *mut TypedFrame).unchecked_code() },
        iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
        print: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut StackFrame).print(
                Ptr::new(p1),
                StackFramePrintMode::from_raw(p2),
                p3,
                rt::same_bytes(p4),
            )
        },
        get_caller_stack_pointer: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).get_caller_stack_pointer() },
        compute_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut TypedFrame).compute_caller_state(Ptr::new(p1)) },
        get_caller_state: |p0, p1| unsafe { Ptr::new(p0 as *mut StackFrame).get_caller_state(Ptr::new(p1)) },
        context: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).context() },
        position: |p0| unsafe { Ptr::new(p0 as *mut CommonFrame).position() },
        summarize: |p0, p1, p2| unsafe { Ptr::new(p1 as *mut CommonFrame).summarize(Ptr::new(p0), rt::same_bytes(p2)) },
        get_expression_address: |p0, p1| unsafe { Ptr::new(p0 as *mut CommonFrame).get_expression_address(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorBase {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub entry_frame: EntryFrame,
    pub frame: Ptr<StackFrame>,
    pub handler: Ptr<StackHandler>,
    /// Stop at the end of the topmost (wasm) stack.
    pub first_stack_only: bool,
    /// Current wasm stack being iterated.
    pub wasm_stack: Ptr<StackMemory>,
}

impl StackFrameIteratorBase {
    #[inline(always)]
    pub unsafe fn uninitialized(&self) -> Ptr<i8> { Ptr::new(&raw const self.entry_frame as *mut i8) }

    #[inline(always)]
    pub unsafe fn construct_entry_frame(&self) -> Ptr<ConstructEntryFrame> {
        Ptr::new(&raw const self.entry_frame as *mut ConstructEntryFrame)
    }

    #[inline(always)]
    pub unsafe fn exit_frame(&self) -> Ptr<ExitFrame> { Ptr::new(&raw const self.entry_frame as *mut ExitFrame) }

    #[inline(always)]
    pub unsafe fn interpreted_frame(&self) -> Ptr<InterpretedFrame> {
        Ptr::new(&raw const self.entry_frame as *mut InterpretedFrame)
    }

    #[inline(always)]
    pub unsafe fn baseline_frame(&self) -> Ptr<BaselineFrame> {
        Ptr::new(&raw const self.entry_frame as *mut BaselineFrame)
    }

    #[inline(always)]
    pub unsafe fn maglev_frame(&self) -> Ptr<MaglevFrame> { Ptr::new(&raw const self.entry_frame as *mut MaglevFrame) }

    #[inline(always)]
    pub unsafe fn turbofan_js_frame(&self) -> Ptr<TurbofanJSFrame> {
        Ptr::new(&raw const self.entry_frame as *mut TurbofanJSFrame)
    }

    #[inline(always)]
    pub unsafe fn stub_frame(&self) -> Ptr<StubFrame> { Ptr::new(&raw const self.entry_frame as *mut StubFrame) }

    #[inline(always)]
    pub unsafe fn turbofan_stub_with_context_frame(&self) -> Ptr<TurbofanStubWithContextFrame> {
        Ptr::new(&raw const self.entry_frame as *mut TurbofanStubWithContextFrame)
    }

    #[inline(always)]
    pub unsafe fn builtin_continuation_frame(&self) -> Ptr<BuiltinContinuationFrame> {
        Ptr::new(&raw const self.entry_frame as *mut BuiltinContinuationFrame)
    }

    #[inline(always)]
    pub unsafe fn java_script_builtin_continuation_frame(&self) -> Ptr<JavaScriptBuiltinContinuationFrame> {
        Ptr::new(&raw const self.entry_frame as *mut JavaScriptBuiltinContinuationFrame)
    }

    #[inline(always)]
    pub unsafe fn java_script_builtin_continuation_with_catch_frame(
        &self,
    ) -> Ptr<JavaScriptBuiltinContinuationWithCatchFrame> {
        Ptr::new(&raw const self.entry_frame as *mut JavaScriptBuiltinContinuationWithCatchFrame)
    }

    #[inline(always)]
    pub unsafe fn internal_frame(&self) -> Ptr<InternalFrame> {
        Ptr::new(&raw const self.entry_frame as *mut InternalFrame)
    }

    #[inline(always)]
    pub unsafe fn construct_frame(&self) -> Ptr<ConstructFrame> {
        Ptr::new(&raw const self.entry_frame as *mut ConstructFrame)
    }

    #[inline(always)]
    pub unsafe fn fast_construct_frame(&self) -> Ptr<FastConstructFrame> {
        Ptr::new(&raw const self.entry_frame as *mut FastConstructFrame)
    }

    #[inline(always)]
    pub unsafe fn builtin_frame(&self) -> Ptr<BuiltinFrame> {
        Ptr::new(&raw const self.entry_frame as *mut BuiltinFrame)
    }

    #[inline(always)]
    pub unsafe fn builtin_exit_frame(&self) -> Ptr<BuiltinExitFrame> {
        Ptr::new(&raw const self.entry_frame as *mut BuiltinExitFrame)
    }

    #[inline(always)]
    pub unsafe fn api_callback_exit_frame(&self) -> Ptr<ApiCallbackExitFrame> {
        Ptr::new(&raw const self.entry_frame as *mut ApiCallbackExitFrame)
    }

    #[inline(always)]
    pub unsafe fn api_construct_exit_frame(&self) -> Ptr<ApiConstructExitFrame> {
        Ptr::new(&raw const self.entry_frame as *mut ApiConstructExitFrame)
    }

    #[inline(always)]
    pub unsafe fn api_named_accessor_exit_frame(&self) -> Ptr<ApiNamedAccessorExitFrame> {
        Ptr::new(&raw const self.entry_frame as *mut ApiNamedAccessorExitFrame)
    }

    #[inline(always)]
    pub unsafe fn api_indexed_accessor_exit_frame(&self) -> Ptr<ApiIndexedAccessorExitFrame> {
        Ptr::new(&raw const self.entry_frame as *mut ApiIndexedAccessorExitFrame)
    }

    #[inline(always)]
    pub unsafe fn native_frame(&self) -> Ptr<NativeFrame> { Ptr::new(&raw const self.entry_frame as *mut NativeFrame) }

    #[inline(always)]
    pub unsafe fn irregexp_frame(&self) -> Ptr<IrregexpFrame> {
        Ptr::new(&raw const self.entry_frame as *mut IrregexpFrame)
    }

    #[inline(always)]
    pub unsafe fn wasm_frame(&self) -> Ptr<WasmFrame> { Ptr::new(&raw const self.entry_frame as *mut WasmFrame) }

    #[inline(always)]
    pub unsafe fn wasm_to_js_frame(&self) -> Ptr<WasmToJsFrame> {
        Ptr::new(&raw const self.entry_frame as *mut WasmToJsFrame)
    }

    #[inline(always)]
    pub unsafe fn js_to_wasm_frame(&self) -> Ptr<JsToWasmFrame> {
        Ptr::new(&raw const self.entry_frame as *mut JsToWasmFrame)
    }

    #[inline(always)]
    pub unsafe fn wasm_jspi_frame(&self) -> Ptr<WasmJspiFrame> {
        Ptr::new(&raw const self.entry_frame as *mut WasmJspiFrame)
    }

    #[inline(always)]
    pub unsafe fn wasm_debug_break_frame(&self) -> Ptr<WasmDebugBreakFrame> {
        Ptr::new(&raw const self.entry_frame as *mut WasmDebugBreakFrame)
    }

    #[inline(always)]
    pub unsafe fn c_wasm_entry_frame(&self) -> Ptr<CWasmEntryFrame> {
        Ptr::new(&raw const self.entry_frame as *mut CWasmEntryFrame)
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_entry_frame(&self) -> Ptr<WasmStackEntryFrame> {
        Ptr::new(&raw const self.entry_frame as *mut WasmStackEntryFrame)
    }

    #[inline(always)]
    pub unsafe fn wasm_stack_exit_frame(&self) -> Ptr<WasmStackExitFrame> {
        Ptr::new(&raw const self.entry_frame as *mut WasmStackExitFrame)
    }

    #[inline(always)]
    pub unsafe fn wasm_exit_frame(&self) -> Ptr<WasmExitFrame> {
        Ptr::new(&raw const self.entry_frame as *mut WasmExitFrame)
    }

    #[inline(always)]
    pub unsafe fn wasm_liftoff_setup_frame(&self) -> Ptr<WasmLiftoffSetupFrame> {
        Ptr::new(&raw const self.entry_frame as *mut WasmLiftoffSetupFrame)
    }
}

impl StackFrameIteratorBase {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn wasm_stack(&self) -> Ptr<StackMemory> { self.wasm_stack }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.frame.is_null() }

    #[inline(always)]
    pub unsafe fn compute_stack_frame_type(&self, state: Ptr<StackFrameState>) -> StackFrameType {
        ((*self.p().cast::<Ptr<StackFrameIteratorBaseVtable>>()).compute_stack_frame_type)(self.p().raw(), state.raw())
    }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn handler(&self) -> Ptr<StackHandler> { self.handler }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorBaseVtable {
    pub compute_stack_frame_type: unsafe fn(*const StackFrameIteratorBase, *mut StackFrameState) -> StackFrameType,
}

pub static STACK_FRAME_ITERATOR_BASE_VTABLE: rt::Const<(rt::VTable<StackFrameIteratorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StackFrameIteratorBaseVtable { compute_stack_frame_type: |p0, p1| rt::pure_virtual() },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIterator {
    pub base: StackFrameIteratorBase,
}

rt::derives!(StackFrameIterator, base: StackFrameIteratorBase);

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
    // DCHECK(!done());
    pub unsafe fn frame(&self) -> Ptr<StackFrame> { self.frame }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorVtable {
    pub compute_stack_frame_type: unsafe fn(*const StackFrameIterator, *mut StackFrameState) -> StackFrameType,
}

pub static STACK_FRAME_ITERATOR_VTABLE: rt::Const<(rt::VTable<StackFrameIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StackFrameIteratorVtable {
            compute_stack_frame_type: |p0, p1| unsafe { (*p0).compute_stack_frame_type(Ptr::new(p1)) },
        },
    },));

/// A wrapper around StackFrameIterator that skips over all non-JS frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptStackFrameIterator {
    pub iterator: StackFrameIterator,
}

impl JavaScriptStackFrameIterator {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.iterator.construct(isolate);
        if !self.done() {
            self.advance();
        }
    }

    #[inline]
    pub unsafe fn construct_with_top(&self, isolate: Ptr<Isolate>, top: Ptr<ThreadLocalTop>) {
        self.iterator.construct_with_thread_local_top(isolate, top);
        if !self.done() {
            self.advance();
        }
    }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<JavaScriptFrame> { JavaScriptFrame::cast(self.iterator.frame()) }

    #[inline]
    pub unsafe fn reframe(&self) -> Ptr<JavaScriptFrame> { JavaScriptFrame::cast(self.iterator.reframe()) }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.iterator.done() }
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
    pub unsafe fn done(&self) -> bool { self.iterator.done() }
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
    pub external_callback_scope: Ptr<ExternalCallbackScope>,
    pub top_link_register: usize,
}

rt::derives!(StackFrameIteratorForProfiler, base: StackFrameIteratorBase);

impl StackFrameIteratorForProfiler {
    #[inline]
    pub unsafe fn top_frame_type(&self) -> StackFrameType { self.top_frame_type }

    #[inline]
    pub unsafe fn is_valid_stack_address(&self, addr: usize) -> bool {
        self.low_bound <= addr && addr <= self.high_bound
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
        type_info: ptr::null(),
        slots: StackFrameIteratorForProfilerVtable {
            compute_stack_frame_type: |p0, p1| unsafe { (*p0).compute_stack_frame_type(Ptr::new(p1)) },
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

rt::derives!(StackFrameIteratorForProfilerForTesting, base: StackFrameIteratorForProfiler);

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
    type_info: ptr::null(),
    slots: StackFrameIteratorForProfilerForTestingVtable {
        compute_stack_frame_type: |p0, p1| unsafe {
            Ptr::new(p0 as *mut StackFrameIteratorForProfiler).compute_stack_frame_type(Ptr::new(p1))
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
        continuation_descriptor: Ptr<CallInterfaceDescriptor>,
        register_config: Ptr<RegisterConfiguration>,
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
        continuation_descriptor: Ptr<CallInterfaceDescriptor>,
        register_config: Ptr<RegisterConfiguration>,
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
    pub unsafe fn frame_has_result_stack_slot(&self) -> bool { self.frame_has_result_stack_slot }

    #[inline]
    pub unsafe fn translated_stack_parameter_count(&self) -> u32 { self.translated_stack_parameter_count }

    #[inline]
    pub unsafe fn stack_parameter_count(&self) -> u32 { self.stack_parameter_count }

    #[inline]
    pub unsafe fn frame_size_in_bytes(&self) -> u32 { self.frame_size_in_bytes }

    #[inline]
    pub unsafe fn frame_size_in_bytes_above_fp(&self) -> u32 { self.frame_size_in_bytes_above_fp }
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerToCodeCache {
    pub isolate: Ptr<Isolate>,
    /// Whether no entry was filled since the last flush().
    pub is_empty: bool,
    pub cache: [InnerPointerToCodeCacheEntry; InnerPointerToCodeCache::INNER_POINTER_TO_CODE_CACHE_SIZE as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerToCodeCacheEntry {
    pub inner_pointer: usize,
    /// TODO(jkummerow): The std::optional needs 8 bytes to store presence of
    /// the value; we could just use Smi::zero() as sentinel instead.
    pub code: optional_3<Tagged<GcSafeCode>>,
    pub safepoint_kind: InnerPointerToCodeCacheEntryKind,
    pub safepoint_entry: SafepointEntry,
}

impl InnerPointerToCodeCacheEntry {
    #[inline(always)]
    pub unsafe fn maglev_safepoint_entry(&self) -> Ptr<MaglevSafepointEntry> {
        Ptr::new(&raw const self.safepoint_entry as *mut MaglevSafepointEntry)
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
    pub unsafe fn safepoint_is_initialized(&self) -> bool {
        if matches!(self.safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
            self.safepoint_entry.is_initialized()
        } else {
            self.maglev_safepoint_entry().is_initialized()
        }
    }

    #[inline]
    pub unsafe fn to_safepoint(&self) {
        if matches!(self.safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
            return;
        }
        rt::dcheck!(matches!(self.safepoint_kind, InnerPointerToCodeCacheEntryKind::MaglevSafepoint));
        rt::new_at(self.safepoint_entry.p(), SafepointEntry::new());
        self.m().safepoint_kind = InnerPointerToCodeCacheEntryKind::Safepoint;
    }

    #[inline]
    pub unsafe fn to_maglev_safepoint(&self) {
        if matches!(self.safepoint_kind, InnerPointerToCodeCacheEntryKind::MaglevSafepoint) {
            return;
        }
        rt::dcheck!(matches!(self.safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint));
        self.safepoint_entry.destroy();
        rt::new_at(self.maglev_safepoint_entry(), MaglevSafepointEntry::new());
        self.m().safepoint_kind = InnerPointerToCodeCacheEntryKind::MaglevSafepoint;
    }

    #[inline]
    pub unsafe fn reset_safepoint(&self) {
        if matches!(self.safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
            self.safepoint_entry.reset();
        } else {
            rt::dcheck!(matches!(self.safepoint_kind, InnerPointerToCodeCacheEntryKind::MaglevSafepoint));
            self.maglev_safepoint_entry().reset();
        }
    }
}

impl InnerPointerToCodeCache {
    /// The memory is zero-filled for cache.
    #[inline]
    pub unsafe fn operator_new(size: usize) -> Ptr<rt::c_void> { alloc_zero_filled(size) }

    #[inline]
    pub unsafe fn operator_delete(memory: Ptr<rt::c_void>) { free(memory); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().is_empty = true;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.flush(); }

    #[inline]
    pub unsafe fn flush(&self) {
        if self.is_empty {
            return;
        }
        // Before the loop, since a profiling signal can fill an entry again.
        self.m().is_empty = true;
        for slot in rt::each_in(self.cache.p()) {
            if matches!(slot.safepoint_kind, InnerPointerToCodeCacheEntryKind::Safepoint) {
                slot.safepoint_entry.release_data();
                slot.safepoint_entry.reset();
            } else {
                rt::dcheck!(matches!(slot.safepoint_kind, InnerPointerToCodeCacheEntryKind::MaglevSafepoint));
                slot.maglev_safepoint_entry().reset();
            }
            slot.m().inner_pointer = NULL_ADDRESS;
        }
    }

    #[inline]
    pub unsafe fn cache(&self, index: i32) -> Ptr<InnerPointerToCodeCacheEntry> {
        self.cache.p().cast::<InnerPointerToCodeCacheEntry>().offset(index as isize)
    }

    pub const INNER_POINTER_TO_CODE_CACHE_SIZE: i32 = 1024;
}

impl StackHandler {
    /// Get the address of this stack handler.
    #[inline]
    pub unsafe fn address(&self) -> usize { self.p().raw() as usize }

    /// Get the next stack handler in the chain.
    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> {
        let offset = StackHandlerConstants::NEXT_OFFSET;
        Self::from_address(*memory::<usize>(self.address() + offset as usize))
    }

    /// Get the next stack handler, as an Address. This is safe to use even
    /// when the next handler is null.
    #[inline]
    pub unsafe fn next_address(&self) -> usize {
        *memory::<usize>(self.address() + StackHandlerConstants::NEXT_OFFSET as usize)
    }

    /// Conversion support.
    #[inline]
    pub unsafe fn from_address(address: usize) -> Ptr<Self> { Ptr::new(address as *mut Self) }
}

impl StackFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self {
            vptr: Ptr::new(rt::table!(STACK_FRAME_VTABLE)),
            iterator,
            isolate: Ptr::null(),
            state: rt::room!(StackFrameState),
        };
        this.isolate = this.iterator.isolate();
        this.state = StackFrameState::new();
        this
    }

    /// Get the top handler from the current stack iterator.
    #[inline]
    pub unsafe fn top_handler(&self) -> Ptr<StackHandler> { self.iterator.handler() }

    #[inline]
    pub unsafe fn pc(&self) -> usize { Self::read_pc(self.pc_address()) }

    /// Skip authentication of the PC, when using CFI. Used in the profiler, where
    /// in certain corner-cases we do not use an address on the stack, which would
    /// be signed, as the PC of the frame.
    #[inline]
    pub unsafe fn unauthenticated_pc(&self) -> usize { Self::unauthenticated_pc_with_pc_address(self.pc_address()) }

    #[inline]
    pub unsafe fn unauthenticated_pc_with_pc_address(pc_address: Ptr<usize>) -> usize { *pc_address }

    /// Conditionally calls either pc() or unauthenticated_pc() based on whether
    /// this is fast C call stack frame.
    #[inline]
    pub unsafe fn maybe_unauthenticated_pc(&self) -> usize {
        if !self.in_fast_c_call() && !self.is_profiler_entry_frame() && !self.is_stack_exit_frame() {
            // Here the pc_address() is on the stack and properly authenticated.
            self.pc()
        } else {
            // For fast C calls pc_address() points into IsolateData and the pc in there
            // is unauthenticated. For the profiler, the pc_address of the first visited
            // frame is also not written by a call instruction.
            // For wasm stacks, the exit frame's pc is stored in the jump buffer
            // unsigned.
            Self::unauthenticated_pc_with_pc_address(self.pc_address())
        }
    }

    #[inline]
    pub unsafe fn read_pc(pc_address: Ptr<usize>) -> usize {
        PointerAuthentication::authenticate_pc(pc_address, SYSTEM_POINTER_SIZE as u32)
    }

    /// Resolves pc_address through the resolution address function if one is set.
    #[inline]
    pub unsafe fn resolve_return_address_location(pc_address: Ptr<usize>) -> Ptr<usize> {
        if (*RETURN_ADDRESS_LOCATION_RESOLVER.p()).is_none() {
            pc_address
        } else {
            Ptr::new(rt::known(*RETURN_ADDRESS_LOCATION_RESOLVER.p())(pc_address.raw() as usize) as *mut usize)
        }
    }
}

impl TypedFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.vptr = Ptr::new(rt::table!(TYPED_FRAME_VTABLE));
        this
    }
}

impl CommonFrameWithJSLinkage {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.vptr = Ptr::new(rt::table!(COMMON_FRAME_WITH_JS_LINKAGE_VTABLE));
        this
    }
}

impl TypedFrameWithJSLinkage {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: CommonFrameWithJSLinkage::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPED_FRAME_WITH_JS_LINKAGE_VTABLE));
        this
    }
}

impl NativeFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NATIVE_FRAME_VTABLE));
        this
    }
}

impl EntryFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ENTRY_FRAME_VTABLE));
        this
    }
}

impl ConstructEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: EntryFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONSTRUCT_ENTRY_FRAME_VTABLE));
        this
    }
}

impl ExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXIT_FRAME_VTABLE));
        this
    }
}

impl BuiltinExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BUILTIN_EXIT_FRAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn receiver_slot_object(&self) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(BuiltinExitFrameConstants::RECEIVER_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn argc_slot_object(&self) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(BuiltinExitFrameConstants::ARGC_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn target_slot_object(&self) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(BuiltinExitFrameConstants::TARGET_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn new_target_slot_object(&self) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(BuiltinExitFrameConstants::NEW_TARGET_OFFSET as usize),
        ))
    }
}

impl ApiCallbackExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_CALLBACK_EXIT_FRAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn context(&self) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(ApiCallbackExitFrameConstants::CONTEXT_OFFSET as usize),
        ))
    }

    #[inline]
    pub unsafe fn target_slot(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(self.fp().wrapping_add(ApiCallbackExitFrameConstants::TARGET_OFFSET as usize))
    }

    #[inline]
    pub unsafe fn receiver(&self) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(ApiCallbackExitFrameConstants::RECEIVER_OFFSET as usize),
        ))
    }

    /// ApiCallbackExitFrame might contain either FunctionTemplateInfo or
    /// JSFunction in the function slot.
    #[inline]
    pub unsafe fn target(&self) -> TaggedHeapObject {
        let function = self.target_slot().deref();
        rt::dcheck!(is_js_function(function) || is_function_template_info(function));
        cast::<HeapObject, Object, _, _>(function)
    }

    #[inline]
    pub unsafe fn set_target(&self, function: TaggedHeapObject) {
        rt::dcheck!(is_js_function_heap_object(function) || is_function_template_info_heap_object(function));
        self.target_slot().store(TaggedObject::from_tagged_impl(function.base));
    }

    #[inline]
    pub unsafe fn compute_parameters_count(&self) -> u32 {
        let argc =
            *memory::<usize>(self.fp().wrapping_add(ApiCallbackExitFrameConstants::FCI_ARGC_OFFSET as usize)) as i32;
        rt::dcheck!(argc >= 0);
        argc as u32
    }

    #[inline]
    pub unsafe fn get_parameter(&self, i: i32) -> TaggedObject {
        rt::dcheck!(i >= 0 && (i as u32) < self.compute_parameters_count());
        let offset =
            ApiCallbackExitFrameConstants::FIRST_JS_ARGUMENT_OFFSET.wrapping_add(i.wrapping_mul(SYSTEM_POINTER_SIZE));
        TaggedObject::with_usize(*memory::<usize>(self.fp().wrapping_add(offset as usize)))
    }
}

impl ApiConstructExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: ApiCallbackExitFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_CONSTRUCT_EXIT_FRAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_target_slot(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(self.fp().wrapping_add(ApiConstructExitFrameConstants::FCI_NEW_TARGET_OFFSET as usize))
    }
}

impl ApiAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_ACCESSOR_EXIT_FRAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn property_key_slot(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(self.fp().wrapping_add(ApiAccessorExitFrameConstants::PROPERTY_KEY_OFFSET as usize))
    }

    #[inline]
    pub unsafe fn holder_slot(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr(self.fp().wrapping_add(ApiAccessorExitFrameConstants::HOLDER_OFFSET as usize))
    }

    #[inline]
    pub unsafe fn holder(&self) -> TaggedObject { self.holder_slot().deref() }
}

impl ApiNamedAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: ApiAccessorExitFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_NAMED_ACCESSOR_EXIT_FRAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn property_name(&self) -> Tagged<Name> { cast::<Name, Object, _, _>(self.property_key_slot().deref()) }
}

impl ApiIndexedAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: ApiAccessorExitFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_INDEXED_ACCESSOR_EXIT_FRAME_VTABLE));
        this
    }
}

impl CommonFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: StackFrame::new(iterator) };
        this.vptr = Ptr::new(rt::table!(COMMON_FRAME_VTABLE));
        this
    }

    /// Access the expressions in the stack frame including locals.
    #[inline]
    pub unsafe fn get_expression(&self, index: i32) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(self.dyn_get_expression_address(index)))
    }

    #[inline]
    pub unsafe fn set_expression(&self, index: i32, value: TaggedObject) {
        *memory::<usize>(self.dyn_get_expression_address(index)).m() = value.ptr();
    }

    /// Accessors.
    #[inline]
    pub unsafe fn caller_fp(&self) -> usize {
        *memory::<usize>(self.fp() + CommonFrameConstants::CALLER_FP_OFFSET as usize)
    }

    #[inline]
    pub unsafe fn caller_pc(&self) -> usize {
        StackFrame::read_pc(Ptr::new(
            self.fp().wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize
        ))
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
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: CommonFrameWithJSLinkage::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JAVA_SCRIPT_FRAME_VTABLE));
        this
    }
}

impl CommonFrameWithJSLinkage {
    #[inline]
    pub unsafe fn get_parameter_slot(&self, index: i32) -> usize {
        rt::dcheck!(-1 <= index);
        // DCHECK(index == -1 || static_cast<uint32_t>(index) < std::max(get_actual_argument_count(),
        //     compute_parameters_count()));
        let parameter_offset = index.wrapping_add(1).wrapping_mul(SYSTEM_POINTER_SIZE);
        self.caller_sp().wrapping_add(parameter_offset as usize)
    }

    #[inline]
    pub unsafe fn get_actual_argument_count(&self) -> u32 { 0 }
}

impl JavaScriptFrame {
    #[inline]
    pub unsafe fn function_slot_object(&self) -> TaggedObject {
        let offset = StandardFrameConstants::FUNCTION_OFFSET;
        TaggedObject::with_usize(*memory::<usize>(self.fp().wrapping_add(offset as usize)))
    }
}

impl TurbofanStubWithContextFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.vptr = Ptr::new(rt::table!(TURBOFAN_STUB_WITH_CONTEXT_FRAME_VTABLE));
        this
    }
}

impl StubFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STUB_FRAME_VTABLE));
        this
    }
}

impl OptimizedJSFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: JavaScriptFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OPTIMIZED_JS_FRAME_VTABLE));
        this
    }
}

impl UnoptimizedJSFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: JavaScriptFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(UNOPTIMIZED_JS_FRAME_VTABLE));
        this
    }
}

impl InterpretedFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: UnoptimizedJSFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETED_FRAME_VTABLE));
        this
    }
}

impl BaselineFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: UnoptimizedJSFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BASELINE_FRAME_VTABLE));
        this
    }
}

impl MaglevFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: OptimizedJSFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_FRAME_VTABLE));
        this
    }
}

impl TurbofanJSFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: OptimizedJSFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOFAN_JS_FRAME_VTABLE));
        this
    }
}

impl BuiltinFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrameWithJSLinkage::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BUILTIN_FRAME_VTABLE));
        this
    }
}

impl WasmFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_FRAME_VTABLE));
        this
    }
}

impl WasmExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: WasmFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_EXIT_FRAME_VTABLE));
        this
    }
}

impl WasmDebugBreakFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_DEBUG_BREAK_FRAME_VTABLE));
        this
    }
}

impl WasmToJsFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: WasmFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_TO_JS_FRAME_VTABLE));
        this
    }
}

impl JsToWasmFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: StubFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_TO_WASM_FRAME_VTABLE));
        this
    }
}

impl WasmJspiFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_JSPI_FRAME_VTABLE));
        this
    }
}

impl WasmStackEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_STACK_ENTRY_FRAME_VTABLE));
        this
    }
}

impl WasmStackExitFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_STACK_EXIT_FRAME_VTABLE));
        this
    }
}

impl CWasmEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: StubFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(C_WASM_ENTRY_FRAME_VTABLE));
        this
    }
}

impl WasmLiftoffSetupFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LIFTOFF_SETUP_FRAME_VTABLE));
        this
    }
}

impl InternalFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERNAL_FRAME_VTABLE));
        this
    }
}

impl ConstructFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONSTRUCT_FRAME_VTABLE));
        this
    }
}

impl FastConstructFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FAST_CONSTRUCT_FRAME_VTABLE));
        this
    }
}

impl BuiltinContinuationFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BUILTIN_CONTINUATION_FRAME_VTABLE));
        this
    }
}

impl JavaScriptBuiltinContinuationFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrameWithJSLinkage::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JAVA_SCRIPT_BUILTIN_CONTINUATION_FRAME_VTABLE));
        this
    }
}

impl JavaScriptBuiltinContinuationWithCatchFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: JavaScriptBuiltinContinuationFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JAVA_SCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME_VTABLE));
        this
    }
}

impl IrregexpFrame {
    #[inline]
    pub unsafe fn new(iterator: Ptr<StackFrameIteratorBase>) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IRREGEXP_FRAME_VTABLE));
        this
    }
}

impl DebuggableStackFrameIterator {
    #[inline]
    pub unsafe fn frame(&self) -> Ptr<CommonFrame> {
        let frame = self.iterator.frame();
        rt::dcheck!(frame.is_javascript() || frame.is_wasm());
        frame.cast()
    }

    #[inline]
    pub unsafe fn reframe(&self) -> Ptr<CommonFrame> {
        self.iterator.reframe();
        self.frame()
    }

    #[inline]
    pub unsafe fn is_javascript(&self) -> bool { self.frame().is_javascript() }

    #[inline]
    pub unsafe fn is_wasm(&self) -> bool { self.frame().is_wasm() }

    #[inline]
    pub unsafe fn javascript_frame(&self) -> Ptr<JavaScriptFrame> { JavaScriptFrame::cast(self.frame().cast()) }
}

impl StackFrameIteratorForProfiler {
    #[inline]
    pub unsafe fn is_valid_frame_type(type_: StackFrameType) -> bool {
        rt::dcheck!(type_ != StackFrame::C_WASM_ENTRY);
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
    // DCHECK(!done());
    // DCHECK(is_valid_frame_type(frame->type()));
    pub unsafe fn frame(&self) -> Ptr<StackFrame> { self.frame }
}

const _: () = assert!(CommonFrameConstants::CP_SLOT_SIZE == Internals::FRAME_CP_SLOT_COUNT * SYSTEM_POINTER_SIZE);

const _: () = assert!(Internals::FRAME_TYPE_API_CONSTRUCT_EXIT == StackFrame::API_CONSTRUCT_EXIT as i32);

const _: () = assert!(Internals::FRAME_TYPE_API_NAMED_ACCESSOR_EXIT == StackFrame::API_NAMED_ACCESSOR_EXIT as i32);

#[cfg(not(feature = "libv8.so"))]
pub static RETURN_ADDRESS_LOCATION_RESOLVER: rt::Global<Option<unsafe fn(usize) -> usize>> = rt::Global::new(None);

pub unsafe fn address_of(handler: Ptr<StackHandler>) -> usize {
    let raw = handler.address();
    raw
}

pub unsafe fn is_wasm_to_js_wrapper_csa(pc: usize) -> bool {
    // The WasmToJsWrapper can also be called from the embedded data directly.
    let builtin_size = EmbeddedData::from_blob().instruction_size_of(builtin::WasmToJsWrapperCSA) as usize;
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
    pub handler: Ptr<StackHandler>,
}

impl StackHandlerIterator {
    #[inline]
    pub unsafe fn new(frame: Ptr<StackFrame>, handler: Ptr<StackHandler>) -> Self {
        let mut this = Self { limit: frame.fp(), handler };
        // Make sure the handler has already been unwound to this frame. With stack
        // switching this is not equivalent to the inequality below, because the
        // frame and the handler could be in different stacks.
        // DCHECK_IMPLIES(frame->isolate()->wasm_stacks().empty(), frame->in_fast_c_call() || frame->sp() <=
        //     address_of(handler));
        // For CWasmEntry frames, the handler was registered by the last C++
        // frame (Execution::call_wasm), so even though its address is already
        // beyond the limit, we know we always want to unwind one handler.
        if frame.is_c_wasm_entry() {
            this.handler = this.handler.next();
        }
        this
    }

    #[inline]
    pub unsafe fn handler(self) -> Ptr<StackHandler> { self.handler }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.handler.is_null() || address_of(self.handler) > self.limit }

    #[inline]
    pub unsafe fn advance(&self) {
        rt::dcheck!(!self.done());
        self.m().handler = self.handler.next();
    }
}

impl StackFrameIteratorBase {
    // -------------------------------------------------------------------------

    /// An iterator that iterates over a given thread's stack.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().vptr = Ptr::new(rt::table!(STACK_FRAME_ITERATOR_BASE_VTABLE));
        self.m().isolate = isolate;
        self.m().frame = Ptr::null();
        self.m().handler = Ptr::null();
        self.m().first_stack_only = false;
        self.m().wasm_stack = isolate.isolate_data_mut().active_stack();
    }
}

impl StackFrameIterator {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.construct_with_thread_local_top(isolate, isolate.thread_local_top_mut());
    }

    pub unsafe fn construct_with_thread_local_top(&self, isolate: Ptr<Isolate>, t: Ptr<ThreadLocalTop>) {
        StackFrameIteratorBase::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(STACK_FRAME_ITERATOR_VTABLE));
        self.reset(t);
    }

    pub unsafe fn construct_with_thread_local_top_and_first_stack_only(
        &self,
        isolate: Ptr<Isolate>,
        t: Ptr<ThreadLocalTop>,
        p3: FirstStackOnly,
    ) {
        StackFrameIteratorBase::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(STACK_FRAME_ITERATOR_VTABLE));
        self.m().first_stack_only = true;
        self.reset(t);
    }

    pub unsafe fn construct_with_stack(&self, isolate: Ptr<Isolate>, stack: Ptr<StackMemory>) {
        StackFrameIteratorBase::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(STACK_FRAME_ITERATOR_VTABLE));
        self.m().first_stack_only = true;
        self.reset_with_stack(isolate.thread_local_top_mut(), stack);
    }

    pub unsafe fn advance(&self) {
        rt::dcheck!(!StackFrameIteratorBase::done(self));
        // Compute the state of the calling frame before restoring
        // callee-saved registers and unwinding handlers. This allows the
        // frame code that computes the caller state to access the top
        // handler and the value of any callee-saved register if needed.
        let mut state = StackFrameState::new();
        let mut type_: StackFrameType = 0;
        state.iteration_depth = self.frame.iteration_depth().wrapping_add(1);
        if ((self.frame.type_() == StackFrame::WASM_JSPI
            && *memory::<usize>(self.frame.fp() + CommonFrameConstants::CALLER_FP_OFFSET as usize) == NULL_ADDRESS)
            || self.frame.type_() == StackFrame::WASM_STACK_ENTRY)
            && !self.first_stack_only
        {
            // Handle stack switches here.
            // For JSPI, both the parent stack exit frame and child stack entry frame
            // have type WASM_JSPI. We only want to process the child frame here, so
            // filter it based on the caller FP.
            self.m().wasm_stack = self.wasm_stack().jmpbuf().parent;
            check_not_null!(self.wasm_stack, c"(wasm_stack_) != nullptr");
            let _cmp = matches!(self.wasm_stack.jmpbuf().state, StackState::Inactive);
            rt::check!(_cmp, v8_fatal, c"wasm_stack_->jmpbuf()->state == wasm::JumpBuffer::Inactive");
            WasmJspiFrame::get_state_for_jump_buffer(self.wasm_stack.jmpbuf(), state.p());
            type_ = StackFrame::marker_to_type(*memory::<isize>(
                self.wasm_stack.jmpbuf().fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
            ));
            rt::dcheck!(
                (self.frame.type_() == StackFrame::WASM_JSPI && type_ == StackFrame::WASM_JSPI)
                    || (self.frame.type_() == StackFrame::WASM_STACK_ENTRY && type_ == StackFrame::WASM_STACK_EXIT)
            );
            self.set_new_frame_with_state(type_, state.p());
            return;
        }
        type_ = self.frame.dyn_get_caller_state(state.p());
        // {StackHandlerIterator} assumes that frame pointers strictly go from lower
        // to higher addresses as we iterate the stack. This breaks with
        // stack-switching, so only unwind the stack handlers for frames that are
        // known to use them.
        if self.frame.type_() == StackFrame::ENTRY
            || self.frame.type_() == StackFrame::CONSTRUCT_ENTRY
            || self.frame.type_() == StackFrame::C_WASM_ENTRY
        {
            let it = StackHandlerIterator::new(self.frame, self.handler);
            while !it.done() {
                it.advance();
            }
            self.m().handler = it.handler();
        }
        // Advance to the calling frame.
        self.set_new_frame_with_state(type_, state.p());
        // When we're done iterating over the stack frames, the handler
        // chain must have been completely unwound. Except if we are only iterating
        // the first stack of the chain for wasm stack-switching.

        rt::dcheck!(!(StackFrameIteratorBase::done(self) && !self.first_stack_only) || self.handler.is_null());
    }

    pub unsafe fn reframe(&self) -> Ptr<StackFrame> {
        let mut state = self.frame.state;
        let type_ = self.compute_stack_frame_type(state.p());
        self.set_new_frame_with_state(type_, state.p());
        self.frame()
    }
}

pub unsafe fn get_state_for_fast_c_call_caller_fp(
    frame_iter: Ptr<StackFrameIteratorBase>,
    fp: usize,
    pc_address: usize,
    state: Ptr<StackFrameState>,
) -> StackFrameType {
    // 'Fast C calls' are a special type of C call where we call directly from
    // JS to C without an exit frame in between. The CEntryStub is responsible
    // for setting Isolate::c_entry_fp, meaning that it won't be set for fast C
    // calls. To keep the stack iterable, we store the FP and PC of the caller
    // of the fast C call on the isolate.
    // We start iterating the stack from this topmost JS frame.
    rt::dcheck!(NULL_ADDRESS != StackFrame::unauthenticated_pc_with_pc_address(Ptr::new(pc_address as *mut usize)));
    state.m().fp = fp;
    state.m().sp = NULL_ADDRESS;
    state.m().pc_address = Ptr::new(pc_address as *mut usize);
    state.m().callee_pc = NULL_ADDRESS;
    state.m().constant_pool_address = Ptr::null();
    frame_iter.compute_stack_frame_type(state)
}

impl StackFrameIterator {
    /// Go back to the first frame.
    pub unsafe fn reset(&self, top: Ptr<ThreadLocalTop>) {
        let mut state = StackFrameState::new();
        let fast_c_call_caller_fp = self.isolate.isolate_data_mut().fast_c_call_caller_fp();
        let type_: StackFrameType = if fast_c_call_caller_fp != NULL_ADDRESS {
            let caller_pc_address = self.isolate.isolate_data_mut().fast_c_call_caller_pc_address();
            get_state_for_fast_c_call_caller_fp(self.p().cast(), fast_c_call_caller_fp, caller_pc_address, state.p())
        } else {
            ExitFrame::get_state_for_frame_pointer(Isolate::c_entry_fp(top), state.p())
        };
        self.m().wasm_stack = self.isolate.isolate_data_mut().active_stack();
        self.m().handler = StackHandler::from_address(Isolate::handler(top));
        self.set_new_frame_with_state(type_, state.p());
    }

    /// Go to the first frame of this stack.
    pub unsafe fn reset_with_stack(&self, top: Ptr<ThreadLocalTop>, stack: Ptr<StackMemory>) {
        if !stack.has_frames() {
            // The stack has not been started yet or has already retired.
            return;
        }
        let mut state = StackFrameState::new();
        WasmJspiFrame::get_state_for_jump_buffer(stack.jmpbuf(), state.p());
        self.m().handler = StackHandler::from_address(Isolate::handler(top));
        self.m().wasm_stack = stack;
        let type_ = StackFrame::marker_to_type(*memory::<isize>(
            self.wasm_stack.jmpbuf().fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
        ));
        rt::dcheck!(type_ == StackFrame::WASM_JSPI || type_ == StackFrame::WASM_STACK_EXIT);
        self.set_new_frame_with_state(type_, state.p());
    }
}

impl StackFrameIteratorBase {
    /// Update the current frame to the given state.
    pub unsafe fn set_new_frame_with_state(&self, type_: StackFrameType, state: Ptr<StackFrameState>) {
        self.set_new_frame(type_);
        rt::dcheck!(self.frame.is_null() == (type_ == StackFrame::NO_FRAME_TYPE));
        if !self.frame.is_null() {
            self.frame.m().state = *state;
        }
    }

    /// A helper function, can set the frame to nullptr.
    pub unsafe fn set_new_frame(&self, type_: StackFrameType) {
        match type_ {
            StackFrame::ENTRY => {
                self.m().frame = rt::new_at(self.entry_frame.p(), EntryFrame::new(self.p())).cast();
                return;
            }
            StackFrame::CONSTRUCT_ENTRY => {
                self.m().frame = rt::new_at(self.construct_entry_frame(), ConstructEntryFrame::new(self.p())).cast();
                return;
            }
            StackFrame::EXIT => {
                self.m().frame = rt::new_at(self.exit_frame(), ExitFrame::new(self.p())).cast();
                return;
            }
            StackFrame::INTERPRETED => {
                self.m().frame = rt::new_at(self.interpreted_frame(), InterpretedFrame::new(self.p())).cast();
                return;
            }
            StackFrame::BASELINE => {
                self.m().frame = rt::new_at(self.baseline_frame(), BaselineFrame::new(self.p())).cast();
                return;
            }
            StackFrame::MAGLEV => {
                self.m().frame = rt::new_at(self.maglev_frame(), MaglevFrame::new(self.p())).cast();
                return;
            }
            StackFrame::TURBOFAN_JS => {
                self.m().frame = rt::new_at(self.turbofan_js_frame(), TurbofanJSFrame::new(self.p())).cast();
                return;
            }
            StackFrame::STUB => {
                self.m().frame = rt::new_at(self.stub_frame(), StubFrame::new(self.p())).cast();
                return;
            }
            StackFrame::TURBOFAN_STUB_WITH_CONTEXT => {
                self.m().frame =
                    rt::new_at(self.turbofan_stub_with_context_frame(), TurbofanStubWithContextFrame::new(self.p()))
                        .cast();
                return;
            }
            StackFrame::BUILTIN_CONTINUATION => {
                self.m().frame =
                    rt::new_at(self.builtin_continuation_frame(), BuiltinContinuationFrame::new(self.p())).cast();
                return;
            }
            StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION => {
                self.m().frame = rt::new_at(
                    self.java_script_builtin_continuation_frame(),
                    JavaScriptBuiltinContinuationFrame::new(self.p()),
                )
                .cast();
                return;
            }
            StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
                self.m().frame = rt::new_at(
                    self.java_script_builtin_continuation_with_catch_frame(),
                    JavaScriptBuiltinContinuationWithCatchFrame::new(self.p()),
                )
                .cast();
                return;
            }
            StackFrame::INTERNAL => {
                self.m().frame = rt::new_at(self.internal_frame(), InternalFrame::new(self.p())).cast();
                return;
            }
            StackFrame::CONSTRUCT => {
                self.m().frame = rt::new_at(self.construct_frame(), ConstructFrame::new(self.p())).cast();
                return;
            }
            StackFrame::FAST_CONSTRUCT => {
                self.m().frame = rt::new_at(self.fast_construct_frame(), FastConstructFrame::new(self.p())).cast();
                return;
            }
            StackFrame::BUILTIN => {
                self.m().frame = rt::new_at(self.builtin_frame(), BuiltinFrame::new(self.p())).cast();
                return;
            }
            StackFrame::BUILTIN_EXIT => {
                self.m().frame = rt::new_at(self.builtin_exit_frame(), BuiltinExitFrame::new(self.p())).cast();
                return;
            }
            StackFrame::API_CALLBACK_EXIT => {
                self.m().frame = rt::new_at(self.api_callback_exit_frame(), ApiCallbackExitFrame::new(self.p())).cast();
                return;
            }
            StackFrame::API_CONSTRUCT_EXIT => {
                self.m().frame =
                    rt::new_at(self.api_construct_exit_frame(), ApiConstructExitFrame::new(self.p())).cast();
                return;
            }
            StackFrame::API_NAMED_ACCESSOR_EXIT => {
                self.m().frame =
                    rt::new_at(self.api_named_accessor_exit_frame(), ApiNamedAccessorExitFrame::new(self.p())).cast();
                return;
            }
            StackFrame::API_INDEXED_ACCESSOR_EXIT => {
                self.m().frame =
                    rt::new_at(self.api_indexed_accessor_exit_frame(), ApiIndexedAccessorExitFrame::new(self.p()))
                        .cast();
                return;
            }
            StackFrame::NATIVE => {
                self.m().frame = rt::new_at(self.native_frame(), NativeFrame::new(self.p())).cast();
                return;
            }
            StackFrame::IRREGEXP => {
                self.m().frame = rt::new_at(self.irregexp_frame(), IrregexpFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM => {
                self.m().frame = rt::new_at(self.wasm_frame(), WasmFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM_TO_JS => {
                self.m().frame = rt::new_at(self.wasm_to_js_frame(), WasmToJsFrame::new(self.p())).cast();
                return;
            }
            StackFrame::JS_TO_WASM => {
                self.m().frame = rt::new_at(self.js_to_wasm_frame(), JsToWasmFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM_JSPI => {
                self.m().frame = rt::new_at(self.wasm_jspi_frame(), WasmJspiFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM_DEBUG_BREAK => {
                self.m().frame = rt::new_at(self.wasm_debug_break_frame(), WasmDebugBreakFrame::new(self.p())).cast();
                return;
            }
            StackFrame::C_WASM_ENTRY => {
                self.m().frame = rt::new_at(self.c_wasm_entry_frame(), CWasmEntryFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM_STACK_ENTRY => {
                self.m().frame = rt::new_at(self.wasm_stack_entry_frame(), WasmStackEntryFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM_STACK_EXIT => {
                self.m().frame = rt::new_at(self.wasm_stack_exit_frame(), WasmStackExitFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM_EXIT => {
                self.m().frame = rt::new_at(self.wasm_exit_frame(), WasmExitFrame::new(self.p())).cast();
                return;
            }
            StackFrame::WASM_LIFTOFF_SETUP => {
                self.m().frame =
                    rt::new_at(self.wasm_liftoff_setup_frame(), WasmLiftoffSetupFrame::new(self.p())).cast();
                return;
            }
            // We don't expect to see NUMBER_OF_TYPES or MANUAL, but stay robust against
            // them rather than being UNREACHABLE in case stack frame iteration gets
            // wonky.
            StackFrame::NO_FRAME_TYPE | StackFrame::NUMBER_OF_TYPES | StackFrame::MANUAL => {}
            _ => {}
        }
        self.m().frame = Ptr::null();
    }
}

impl TypedFrameWithJSLinkage {
    // -------------------------------------------------------------------------

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        self.iterate_expressions(v);
        self.iterate_pc(v, self.constant_pool_address(), self.gc_safe_lookup_code());
    }
}

impl ConstructFrame {
    // -------------------------------------------------------------------------

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // The frame contains the actual argument count (intptr) that should not
        // be visited.
        let argc = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.fp().wrapping_add(ConstructFrameConstants::LENGTH_OFFSET as usize),
        ));
        let last_object_offset = ConstructFrameConstants::LAST_OBJECT_OFFSET;
        let base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
        let limit =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp().wrapping_add(last_object_offset as usize)).add(1));
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), base, argc);
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), argc.add(1), limit);
        self.iterate_pc(v, self.constant_pool_address(), self.gc_safe_lookup_code());
    }
}

impl JavaScriptStackFrameIterator {
    // -------------------------------------------------------------------------

    pub unsafe fn advance(&self) {
        loop {
            self.iterator.advance();
            if !(!self.iterator.done() && !self.iterator.frame().is_javascript()) {
                break;
            }
        }
    }
}

impl DebuggableStackFrameIterator {
    // -------------------------------------------------------------------------

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.iterator.construct(isolate);
        if !self.done() && !Self::is_valid_frame(self.iterator.frame()) {
            self.advance();
        }
    }

    /// Skip frames until the frame with the given id is reached.
    pub unsafe fn construct_with_id(&self, isolate: Ptr<Isolate>, id: StackFrameId) {
        self.construct(isolate);
        while !self.done() && self.frame().id() != id {
            self.advance();
        }
    }

    pub unsafe fn advance(&self) {
        loop {
            self.iterator.advance();
            if !(!self.done() && !Self::is_valid_frame(self.iterator.frame())) {
                break;
            }
        }
    }

    pub unsafe fn frame_function_count(&self) -> i32 {
        rt::dcheck!(!self.done());
        if !self.iterator.frame().is_optimized_js() {
            return 1;
        }
        rt::scoped!(VectorSharedFunctionInfoTagged, infos = VectorSharedFunctionInfoTagged::new());
        JavaScriptFrame::cast(self.iterator.frame()).dyn_get_functions(infos.p());
        infos.size() as i32
    }

    /// Use this instead of FrameSummary::get_innermost(javascript_frame) to keep
    /// filtering behavior consistent with the rest of
    /// DebuggableStackFrameIterator.
    pub unsafe fn get_top_valid_frame(&self, ret: Ptr<FrameSummary>) {
        rt::dcheck!(!self.done());
        // Like FrameSummary::get_innermost, but additionally observes
        // DebuggableStackFrameIterator filtering semantics.
        rt::local!(summaries, FrameSummaries);
        self.frame().dyn_summarize(summaries, AllowAllocation::new(true));
        let _summaries = rt::guard(summaries);
        if self.is_javascript() {
            let mut i = summaries.size().wrapping_sub(1);
            while i >= 0 {
                let summary = summaries.frames.index_mut(i as usize);
                if summary.is_subject_to_debugging() {
                    *ret.m() = *summary;
                    return;
                }
                i -= 1;
            }
            unreachable!();
        }
        if self.is_wasm() {
            *ret.m() = *summaries.frames.back_mut();
            return;
        }
        unreachable!()
    }

    pub unsafe fn is_valid_frame(frame: Ptr<StackFrame>) -> bool {
        if frame.is_javascript() {
            let function = frame.cast::<JavaScriptFrame>().function();
            return function.shared().is_subject_to_debugging();
        }
        if frame.is_wasm() {
            return true;
        }
        false
    }
}

// -------------------------------------------------------------------------

pub unsafe fn is_interpreter_frame_pc(
    isolate: Ptr<Isolate>,
    pc: usize,
    state: Ptr<StackFrameState>,
) -> optional_2<bool> {
    let builtin = OffHeapInstructionStream::try_lookup_code(isolate, pc);
    if builtin != builtin::NoBuiltinId
        && (builtin == builtin::InterpreterEntryTrampoline
            || builtin == builtin::InterpreterEnterAtBytecode
            || builtin == builtin::InterpreterEnterAtNextBytecode)
    {
        optional_2::from_value(true)
    } else if isolate.interpreted_frames_native_stack() {
        let marker =
            *memory::<isize>(state.fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize));
        let maybe_function = TaggedObject::with_usize(*memory::<usize>(
            state.fp.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize),
        ));
        // There's no need to run a full contains_slow if we know the frame can't be
        // an InterpretedFrame,  so we do these fast checks first
        if StackFrame::is_type_marker(marker as usize) || is_smi_object(maybe_function) {
            return optional_2::from_value(false);
        } else if !isolate.heap_mut().in_space_slow(pc, AllocationSpace::CODE_SPACE) {
            return optional_2::from_value(false);
        }
        let istream_address =
            ThreadIsolation::try_lookup_start_of_jit_allocation_at(pc, JitAllocationType::InstructionStream);
        if !istream_address.has_value() {
            return optional_2::new();
        }
        let istream = unchecked_cast_heap_object::<Tagged<InstructionStream>>(HeapObject::from_address(
            *istream_address.deref_mut(),
        ));
        let mut interpreter_entry_trampoline = <Tagged<Code>>::new();
        if !istream.try_get_code_unchecked(interpreter_entry_trampoline.p(), ACQUIRE_LOAD) {
            return optional_2::new();
        }
        optional_2::from_value(interpreter_entry_trampoline.is_interpreter_trampoline_builtin())
    } else {
        optional_2::from_value(false)
    }
}

impl StackFrameIteratorForProfiler {
    /// Returns true if the pc points to a bytecode handler and the frame pointer
    /// doesn't seem to be a bytecode handler's frame, which implies that the
    /// bytecode handler has an elided frame. This is not precise and might give
    /// false negatives since it relies on checks to the frame's type marker,
    /// which might be uninitialized.
    pub unsafe fn is_no_frame_bytecode_handler_pc(&self, isolate: Ptr<Isolate>, pc: usize, fp: usize) -> bool {
        let d = EmbeddedData::from_blob_with_isolate(isolate);
        if pc < d.instruction_start_of_bytecode_handlers() || pc >= d.instruction_end_of_bytecode_handlers() {
            return false;
        }
        let frame_type_address = fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize);
        if !self.is_valid_stack_address(frame_type_address) {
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
        &self,
        isolate: Ptr<Isolate>,
        pc: usize,
        fp: usize,
        sp: usize,
        lr: usize,
        js_entry_sp: usize,
    ) {
        StackFrameIteratorBase::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(STACK_FRAME_ITERATOR_FOR_PROFILER_VTABLE));
        self.m().low_bound = sp;
        self.m().high_bound = js_entry_sp;
        self.m().top_frame_type = StackFrame::NO_FRAME_TYPE;
        self.m().external_callback_scope = isolate.external_callback_scope();
        self.m().top_link_register = lr;
        if !isolate.isolate_data_mut().stack_is_iterable() {
            // The stack is not iterable in a short time interval during deoptimization.
            // See also: ExternalReference::stack_is_iterable_address.
            rt::dcheck!(StackFrameIteratorBase::done(self));
            return;
        }
        // For Advance below, we need frame to be set; and that only happens if the
        // type is not NO_FRAME_TYPE.
        // TODO(jgruber): Clean this up.
        let mut state = StackFrameState::new();
        state.is_profiler_entry_frame = true;
        let top = isolate.thread_local_top_mut();
        let mut advance_frame = true;
        let fast_c_fp = isolate.isolate_data_mut().fast_c_call_caller_fp();
        let type_: StackFrameType;
        if fast_c_fp != NULL_ADDRESS {
            // 'Fast C calls' are a special type of C call where we call directly from
            // JS to C without an exit frame in between. The CEntryStub is responsible
            // for setting Isolate::c_entry_fp, meaning that it won't be set for fast C
            // calls. To keep the stack iterable, we store the FP and PC of the caller
            // of the fast C call on the isolate. This is guaranteed to be the topmost
            // JS frame, because fast C calls cannot call back into JS. We start
            // iterating the stack from this topmost JS frame.
            rt::dcheck!(NULL_ADDRESS != isolate.isolate_data_mut().fast_c_call_caller_pc());
            state.fp = fast_c_fp;
            state.sp = sp;
            state.pc_address = Ptr::new(isolate.isolate_data_mut().fast_c_call_caller_pc_address() as *mut usize);
            // compute_stack_frame_type will read both CONTEXT_OFFSET and
            // FUNCTION_OFFSET, we check only that FUNCTION_OFFSET is within the stack
            // bounds and do a compile time check that CONTEXT_OFFSET slot is pushed on
            // the stack before FUNCTION_OFFSET.
            const { assert!(StandardFrameConstants::FUNCTION_OFFSET < StandardFrameConstants::CONTEXT_OFFSET) };
            if self.is_valid_frame_pointer(state.fp)
                && self.is_valid_stack_address(state.fp.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize))
            {
                type_ = self.compute_stack_frame_type(state.p());
                if Self::is_valid_frame_type(type_) {
                    self.m().top_frame_type = type_;
                    advance_frame = false;
                }
            } else {
                // Cannot determine the actual type; the frame will be skipped below.
                type_ = TYPE_FOR_ADVANCE;
            }
        } else if self.is_valid_top(top) {
            type_ = ExitFrame::get_state_for_frame_pointer(Isolate::c_entry_fp(top), state.p());
            self.m().top_frame_type = type_;
        } else if self.is_valid_frame_pointer(fp) {
            rt::dcheck!(fp != NULL_ADDRESS);
            state.fp = fp;
            state.sp = sp;
            state.pc_address = StackFrame::resolve_return_address_location(Ptr::new(
                fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
            ));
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
            if can_lookup_frame_type && self.is_no_frame_bytecode_handler_pc(isolate, pc, fp) {
                let mut top_location: Ptr<usize> = Ptr::null();
                if self.top_link_register != 0 {
                    top_location = self.top_link_register.p();
                } else if self.is_valid_stack_address(sp) && is_aligned_usize_i32(sp, SYSTEM_POINTER_SIZE) {
                    top_location = Ptr::new(sp as *mut usize);
                }
                let is_interpreter_frame_pc: optional_2<bool> = if top_location.is_null() {
                    optional_2::<bool>::from_nullopt_t(NULLOPT)
                } else {
                    self::is_interpreter_frame_pc(isolate, *top_location, state.p())
                };
                // Since we're in a signal handler, the pc lookup might not be possible
                // since the required locks are taken by the same thread.
                if !is_interpreter_frame_pc.has_value() {
                    can_lookup_frame_type = false;
                } else if *is_interpreter_frame_pc.value_mut() {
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
            } else if self.is_valid_stack_address(function_slot) {
                if is_no_frame_bytecode_handler {
                    type_ = StackFrame::INTERPRETED;
                } else {
                    type_ = self.compute_stack_frame_type(state.p());
                }
                self.m().top_frame_type = type_;
            } else {
                // Cannot determine the actual type; the frame will be skipped below.
                type_ = TYPE_FOR_ADVANCE;
            }
        } else {
            // Not iterable.
            rt::dcheck!(StackFrameIteratorBase::done(self));
            return;
        }
        self.set_new_frame_with_state(type_, state.p());
        if advance_frame && !self.done() {
            self.advance();
        }
    }
}

/// For Advance below, we need frame to be set; and that only happens if the
/// type is not NO_FRAME_TYPE.
/// TODO(jgruber): Clean this up.
pub const TYPE_FOR_ADVANCE: StackFrameType = StackFrame::TURBOFAN_JS;

impl StackFrameIteratorForProfiler {
    pub unsafe fn is_valid_top(&self, top: Ptr<ThreadLocalTop>) -> bool {
        let c_entry_fp = Isolate::c_entry_fp(top);
        self.is_valid_exit_frame(c_entry_fp)
    }

    pub unsafe fn advance_one_frame(&self) {
        rt::dcheck!(!StackFrameIteratorBase::done(self));
        let last_frame = self.frame;
        let last_sp = last_frame.sp();
        let last_fp = last_frame.fp();
        // Before advancing to the next stack frame, perform pointer validity tests.
        if !self.is_valid_state(last_frame.state.p()) || !self.has_valid_exit_if_entry_frame(last_frame) {
            self.m().frame = Ptr::null();
            return;
        }
        // Advance to the previous frame, and perform pointer validity tests there
        // too.
        let mut state = StackFrameState::new();
        last_frame.compute_caller_state(state.p());
        if !self.is_valid_state(state.p()) {
            self.m().frame = Ptr::null();
            return;
        }
        let type_ = self.compute_stack_frame_type(state.p());
        self.set_new_frame_with_state(type_, state.p());
        if self.frame.is_null() {
            return;
        }
        // Check that we have actually moved to the previous frame in the stack.
        if self.frame.sp() <= last_sp || self.frame.fp() <= last_fp {
            self.m().frame = Ptr::null();
        }
    }

    pub unsafe fn is_valid_frame_pointer(&self, fp: usize) -> bool {
        is_aligned_usize_i32(fp, SYSTEM_POINTER_SIZE) && self.is_valid_stack_address(fp)
    }

    pub unsafe fn is_valid_state(&self, state: Ptr<StackFrameState>) -> bool {
        self.is_valid_stack_address(state.sp) && self.is_valid_frame_pointer(state.fp)
    }

    pub unsafe fn has_valid_exit_if_entry_frame(&self, frame: Ptr<StackFrame>) -> bool {
        if !frame.is_entry() && !frame.is_construct_entry() {
            return true;
        }
        // See EntryFrame::get_caller_state. It checks the fast C call caller FP
        // and if it's not null, it uses it. We need to be sure that caller FP
        // address is valid to avoid an unaligned read in
        // get_state_for_fast_c_call_caller_fp.
        let next_fast_c_call_fp_address =
            frame.fp().wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize);
        let next_fast_c_call_fp = *memory::<usize>(next_fast_c_call_fp_address);
        if next_fast_c_call_fp != NULL_ADDRESS {
            if !self.is_valid_frame_pointer(next_fast_c_call_fp) {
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
            frame.fp().wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize);
        // Profiling tick might be triggered in the middle of js_entry builtin
        // before the next_exit_frame_fp value is initialized. is_valid_exit_frame()
        // is able to deal with such a case, so just suppress the MSan warning.
        let next_exit_frame_fp = *memory::<usize>(next_exit_frame_fp_address);
        self.is_valid_exit_frame(next_exit_frame_fp)
    }

    pub unsafe fn is_valid_exit_frame(&self, fp: usize) -> bool {
        if !self.is_valid_frame_pointer(fp) {
            return false;
        }
        let sp = ExitFrame::compute_stack_pointer(fp);
        if !is_aligned_usize_i32(sp, SYSTEM_POINTER_SIZE) || !self.is_valid_stack_address(sp) {
            return false;
        }
        let mut state = StackFrameState::new();
        ExitFrame::fill_state(fp, sp, state.p());
        *state.pc_address != NULL_ADDRESS
    }

    pub unsafe fn advance(&self) {
        loop {
            self.advance_one_frame();
            if self.done() {
                break;
            }
            let mut last_callback_scope: Ptr<ExternalCallbackScope> = Ptr::null();
            while !self.external_callback_scope.is_null()
                && self.external_callback_scope.js_stack_comparable_address() < self.frame.fp()
            {
                // As long as the setup of a frame is not atomic, we may happen to be
                // in an interval where an ExternalCallbackScope is already created,
                // but the frame is not yet entered. So we are actually observing
                // the previous frame.
                // Skip all the ExternalCallbackScope's that are below the current fp.
                last_callback_scope = self.external_callback_scope;
                self.m().external_callback_scope = self.external_callback_scope.previous();
            }
            if self.frame.is_javascript() {
                break;
            }
            if self.frame.is_wasm() || self.frame.is_wasm_to_js() || self.frame.is_js_to_wasm() {
                break;
            }
            if self.frame.is_exit()
                || self.frame.is_builtin_exit()
                || self.frame.is_api_named_accessor_exit()
                || self.frame.is_api_indexed_accessor_exit()
                || self.frame.is_api_callback_exit()
            {
                // Some of the EXIT frames may have ExternalCallbackScope allocated on
                // top of them. In that case the scope corresponds to the first EXIT
                // frame beneath it. There may be other EXIT frames on top of the
                // ExternalCallbackScope, just skip them as we cannot collect any useful
                // information about them.
                if !last_callback_scope.is_null() {
                    self.frame.m().state.pc_address = last_callback_scope.callback_entrypoint_address();
                }
                break;
            }
        }
    }
}

impl StackFrameIteratorForProfilerForTesting {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        pc: usize,
        fp: usize,
        sp: usize,
        lr: usize,
        js_entry_sp: usize,
    ) {
        StackFrameIteratorForProfiler::construct(self, isolate, pc, fp, sp, lr, js_entry_sp);
        self.m().vptr = Ptr::new(rt::table!(STACK_FRAME_ITERATOR_FOR_PROFILER_FOR_TESTING_VTABLE));
    }

    /// Redeclare methods needed by the test. Otherwise we'd have to
    /// export individual methods on the base class (which we don't want to risk).
    pub unsafe fn advance(&self) { StackFrameIteratorForProfiler::advance(self); }
}

// -------------------------------------------------------------------------

pub unsafe fn get_containing_code(isolate: Ptr<Isolate>, pc: usize) -> optional_3<Tagged<GcSafeCode>> {
    isolate.inner_pointer_to_code_cache().get_cache_entry(pc).code
}

impl StackFrame {
    pub unsafe fn gc_safe_lookup_code(&self) -> Tagged<GcSafeCode> { self.gc_safe_lookup_code_and_offset().first }

    pub unsafe fn gc_safe_lookup_code_and_offset(&self) -> pair<Tagged<GcSafeCode>, i32> {
        let pc = self.maybe_unauthenticated_pc();
        let result = get_containing_code(self.isolate(), pc);
        let p = result.value_mut();
        let a = result.value_mut().get_offset_from_instruction_start(self.isolate(), pc);
        pair::with_u1(*p, a)
    }

    // DCHECK_NE(isolate()->heap()->gc_state(), Heap::MARK_COMPACT);
    pub unsafe fn lookup_code(&self) -> Tagged<Code> {
        trusted_cast::<Code, GcSafeCode, _, _>(self.gc_safe_lookup_code())
    }

    pub unsafe fn lookup_code_and_offset(&self) -> pair<Tagged<Code>, i32> {
        rt::dcheck!(!matches!(self.isolate().heap_mut().gc_state(), HeapState::MARK_COMPACT));
        let gc_safe_pair = self.gc_safe_lookup_code_and_offset();
        pair::with_u1(trusted_cast::<Code, GcSafeCode, _, Tagged<Code>>(gc_safe_pair.first), gc_safe_pair.second)
    }

    pub unsafe fn iterate_pc(
        &self,
        v: Ptr<RootVisitor>,
        constant_pool_address: Ptr<usize>,
        holder: Tagged<GcSafeCode>,
    ) {
        // Visit.
        let mut visited_holder = holder;
        let old_istream = holder.raw_instruction_stream();
        let mut visited_istream = old_istream;
        v.dyn_visit_running_code(
            FullObjectSlot::with_object(visited_holder.base.base.p()),
            FullObjectSlot::with_object(visited_istream.p().cast()),
        );
        // Note this covers two important cases:
        // 1. the associated InstructionStream object did not move, and
        // 2. `holder` is an embedded builtin and has no InstructionStream.
        let _cmp = cmp_eq_impl_lhs_object_object(visited_istream, old_istream);
        rt::check!(_cmp, v8_fatal, c"visited_istream == old_istream");
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets a callback function for return-address rewriting profilers
    /// to resolve the location of a return address to the location of the
    /// profiler's stashed return address.
    pub unsafe fn set_return_address_location_resolver(resolver: Option<unsafe fn(usize) -> usize>) {
        rt::dcheck!((*RETURN_ADDRESS_LOCATION_RESOLVER.p()).is_none());
        *RETURN_ADDRESS_LOCATION_RESOLVER.p().m() = resolver;
    }
}

pub unsafe fn compute_builtin_frame_type(code: Tagged<GcSafeCode>) -> StackFrameType {
    if code.is_interpreter_trampoline_builtin() || code.is_baseline_trampoline_builtin() {
        // Frames for baseline entry trampolines on the stack are still interpreted
        // frames.
        return StackFrame::INTERPRETED;
    } else if code.is_baseline_leave_frame_builtin() {
        return StackFrame::BASELINE;
    } else if code.is_turbofanned() {
        // TODO(bmeurer): We treat frames for BUILTIN Code objects as
        // OptimizedJSFrame for now (all the builtins with JavaScript linkage are
        // actually generated with TurboFan currently, so this is sound).
        return StackFrame::TURBOFAN_JS;
    }
    StackFrame::BUILTIN
}

pub unsafe fn safe_stack_frame_type(candidate: StackFrameType) -> StackFrameType {
    rt::dcheck!(candidate <= StackFrame::NUMBER_OF_TYPES);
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
    pub unsafe fn compute_stack_frame_type(&self, state: Ptr<StackFrameState>) -> StackFrameType {
        if state.fp == NULL_ADDRESS && self.first_stack_only {
            // DCHECK(!isolate->wasm_stacks().empty());  // I.e., JSPI active
            return StackFrame::NO_FRAME_TYPE;
        }
        // We use unauthenticated_pc because it may come from
        // fast_c_call_caller_pc_address, for which authentication does not work.
        let pc = StackFrame::unauthenticated_pc_with_pc_address(state.pc_address);
        // If the {pc} does not point into WebAssembly code we can rely on the
        // returned {wasm_code} to be null and fall back to {get_containing_code}.
        let wasm_code = get_wasm_code_manager().lookup_code_isolate(self.isolate(), pc);
        if !wasm_code.is_null() {
            match wasm_code.kind() {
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
        let lookup_result = get_containing_code(self.isolate(), pc);
        if !lookup_result.base.base.base.base.base.has_value() {
            return StackFrame::NATIVE;
        }
        let marker =
            *memory::<isize>(state.fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize));
        match lookup_result.value_mut().kind() {
            CodeKind::BUILTIN | CodeKind::FOR_TESTING | CodeKind::FOR_TESTING_JS => 'switch: {
                if StackFrame::is_type_marker(marker as usize) {
                    break 'switch;
                }
                return compute_builtin_frame_type(*lookup_result.value_mut());
            }
            CodeKind::BASELINE => {
                // Baseline code can be deoptimized by DiscardBaselineCodeVisitor.
                if lookup_result.value_mut().marked_for_deoptimization() {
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
                    rt::dcheck!(StackFrame::marker_to_type(marker) == StackFrame::INTERNAL);
                    return StackFrame::INTERNAL;
                }
                return StackFrame::MAGLEV;
            }
            CodeKind::TURBOFAN_JS => return StackFrame::TURBOFAN_JS,
            CodeKind::JS_TO_WASM_FUNCTION => {
                if lookup_result.value_mut().builtin_id() == builtin::JSToWasmWrapperAsm {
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
    pub unsafe fn compute_stack_frame_type(&self, state: Ptr<StackFrameState>) -> StackFrameType {
        if state.fp == NULL_ADDRESS {
            // DCHECK(!isolate->wasm_stacks().empty());  // I.e., JSPI active
            return StackFrame::NO_FRAME_TYPE;
        }
        rt::dcheck!(is_aligned_usize_i32(state.fp, SYSTEM_POINTER_SIZE));
        // We use unauthenticated_pc because it may come from
        // fast_c_call_caller_pc_address, for which authentication does not work.
        let pc = StackFrame::unauthenticated_pc_with_pc_address(state.pc_address);
        if is_wasm_to_js_wrapper_csa(pc) {
            return StackFrame::WASM_TO_JS;
        }
        let marker =
            *memory::<isize>(state.fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize));
        if StackFrame::is_type_marker(marker as usize) {
            return safe_stack_frame_type(StackFrame::marker_to_type(marker));
        }
        let maybe_function = TaggedObject::with_usize(*memory::<usize>(
            state.fp.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize),
        ));
        if is_smi_object(maybe_function) {
            return StackFrame::NATIVE;
        }
        let is_interpreter_frame = is_interpreter_frame_pc(self.isolate(), pc, state);
        // We might not be able to lookup the frame type since we're inside a signal
        // handler and the required locks are taken.
        if !is_interpreter_frame.has_value() {
            return StackFrame::NO_FRAME_TYPE;
        }
        if *is_interpreter_frame.value_mut() {
            return StackFrame::INTERPRETED;
        }
        StackFrame::TURBOFAN_JS
    }
}

impl StackFrame {
    /// Get the type and the state of the calling frame.
    pub unsafe fn get_caller_state(&self, state: Ptr<StackFrameState>) -> StackFrameType {
        self.compute_caller_state(state);
        self.iterator.compute_stack_frame_type(state)
    }
}

impl CommonFrame {
    pub unsafe fn get_caller_stack_pointer(&self) -> usize {
        self.fp().wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize)
    }
}

impl NativeFrame {
    pub unsafe fn compute_caller_state(&self, state: Ptr<StackFrameState>) {
        state.m().sp = self.caller_sp();
        state.m().fp = *memory::<usize>(self.fp() + CommonFrameConstants::CALLER_FP_OFFSET as usize);
        state.m().pc_address = StackFrame::resolve_return_address_location(Ptr::new(
            self.fp().wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
        ));
        state.m().callee_pc = NULL_ADDRESS;
        state.m().constant_pool_address = Ptr::null();
    }
}

impl EntryFrame {
    pub unsafe fn unchecked_code(&self) -> TaggedHeapObject { self.isolate().builtins().code(builtin::JSEntry).base }

    pub unsafe fn compute_caller_state(&self, state: Ptr<StackFrameState>) { self.get_caller_state(state); }

    pub unsafe fn get_caller_state(&self, state: Ptr<StackFrameState>) -> StackFrameType {
        let fast_c_call_caller_fp =
            *memory::<usize>(self.fp().wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize));
        if fast_c_call_caller_fp != NULL_ADDRESS {
            let caller_pc_address =
                self.fp().wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_PC_OFFSET as usize);
            return get_state_for_fast_c_call_caller_fp(self.iterator, fast_c_call_caller_fp, caller_pc_address, state);
        }
        let next_exit_frame_fp =
            *memory::<usize>(self.fp().wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize));
        ExitFrame::get_state_for_frame_pointer(next_exit_frame_fp, state)
    }
}

impl CWasmEntryFrame {
    pub unsafe fn get_caller_state(&self, state: Ptr<StackFrameState>) -> StackFrameType {
        let offset = CWasmEntryFrameConstants::C_ENTRY_FP_OFFSET;
        let fp = *memory::<usize>(self.fp().wrapping_add(offset as usize));
        ExitFrame::get_state_for_frame_pointer(fp, state)
    }
}

impl ConstructEntryFrame {
    pub unsafe fn unchecked_code(&self) -> TaggedHeapObject {
        self.isolate().builtins().code(builtin::JSConstructEntry).base
    }
}

impl ExitFrame {
    pub unsafe fn compute_caller_state(&self, state: Ptr<StackFrameState>) {
        // Set up the caller state.
        state.m().sp = self.caller_sp();
        state.m().fp = *memory::<usize>(self.fp() + CommonFrameConstants::CALLER_FP_OFFSET as usize);
        state.m().pc_address = StackFrame::resolve_return_address_location(Ptr::new(
            self.fp().wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
        ));
        state.m().callee_pc = NULL_ADDRESS;
    }

    /// Garbage collection support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // The arguments are traversed as part of the expression stack of
        // the calling frame.
        self.iterate_pc(v, self.constant_pool_address(), self.gc_safe_lookup_code());
    }
}

impl ApiNamedAccessorExitFrame {
    /// GC support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), self.property_key_slot());
        ExitFrame::iterate(self, v);
    }
}

impl ExitFrame {
    /// Compute the state and type of an exit frame given a frame
    /// pointer. Used when constructing the first stack frame seen by an
    /// iterator and the frames following entry frames.
    pub unsafe fn get_state_for_frame_pointer(fp: usize, state: Ptr<StackFrameState>) -> StackFrameType {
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
        rt::dcheck!(*state.pc_address != NULL_ADDRESS);
        type_
    }

    pub unsafe fn compute_frame_type(fp: usize) -> StackFrameType {
        // Distinguish between different exit frame types.
        // Default to EXIT in all hairy cases (e.g., when called from profiler).
        let offset = TypedFrameConstants::FRAME_TYPE_OFFSET;
        let marker = TaggedObject::with_usize(*memory::<usize>(fp.wrapping_add(offset as usize)));
        if !is_smi_object(marker) {
            return StackFrame::EXIT;
        }
        let marker_int = bit_cast::<isize, _>(marker.p());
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
        rt::dcheck!(
            sp.wrapping_sub((1 * PC_ON_STACK_SIZE) as usize)
                == fp.wrapping_add(WasmExitFrameConstants::CALLING_PC_OFFSET as usize)
        );
        sp
    }
}

impl ExitFrame {
    pub unsafe fn fill_state(fp: usize, sp: usize, state: Ptr<StackFrameState>) {
        state.m().sp = sp;
        state.m().fp = fp;
        state.m().pc_address = StackFrame::resolve_return_address_location(Ptr::new(
            sp.wrapping_sub((1 * PC_ON_STACK_SIZE) as usize) as *mut usize,
        ));
        state.m().callee_pc = NULL_ADDRESS;
        // The constant pool recorded in the exit frame is not associated
        // with the pc in this state (the return address into a C entry
        // stub).  compute_caller_state will retrieve the constant pool
        // together with the associated caller pc.
        state.m().constant_pool_address = Ptr::null();
    }
}

impl BuiltinExitFrame {
    /// Summarize Frame
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        let pair { first: code, second: code_offset } = self.lookup_code_and_offset();
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                self.isolate(),
                self.receiver(),
                self.function(),
                cast::<AbstractCode, Code, _, _>(code),
                code_offset,
                self.is_constructor()
            )
        );
        ret.construct_with_summary(Ptr::to(&mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0));
    }

    pub unsafe fn function(&self) -> Tagged<JSFunction> { cast::<JSFunction, Object, _, _>(self.target_slot_object()) }

    pub unsafe fn receiver(&self) -> TaggedObject { self.receiver_slot_object() }

    pub unsafe fn get_parameter(&self, i: i32) -> TaggedObject {
        rt::dcheck!(i >= 0 && (i as u32) < self.compute_parameters_count());
        let offset = BuiltinExitFrameConstants::FIRST_ARGUMENT_OFFSET.wrapping_add(i.wrapping_mul(SYSTEM_POINTER_SIZE));
        TaggedObject::with_usize(*memory::<usize>(self.fp().wrapping_add(offset as usize)))
    }

    pub unsafe fn compute_parameters_count(&self) -> u32 {
        let argc_slot = self.argc_slot_object();
        rt::dcheck!(is_smi_object(argc_slot));
        // Argc also counts the receiver and extra arguments for BuiltinExitFrame
        // (target, new target and argc itself), therefore the real argument count
        // has to be adjusted.
        let argc = Smi::to_uint(argc_slot);
        rt::dcheck!(argc >= BuiltinExitFrameConstants::NUM_EXTRA_ARGS_WITH_RECEIVER as u32);
        argc.wrapping_sub(BuiltinExitFrameConstants::NUM_EXTRA_ARGS_WITH_RECEIVER as u32)
    }

    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn is_constructor(&self) -> bool { !is_undefined_object(self.new_target_slot_object()) }
}

const _: () = assert!(
    (FunctionCallbackArguments::ARGC_INDEX * SYSTEM_POINTER_SIZE) as u32
        == (ApiCallbackExitFrameConstants::FCI_ARGC_OFFSET
            - ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_OFFSET) as u32
);

const _: () = assert!(
    (FunctionCallbackArguments::TARGET_INDEX * SYSTEM_POINTER_SIZE) as u32
        == (ApiCallbackExitFrameConstants::TARGET_OFFSET - ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_OFFSET)
            as u32
);

const _: () = assert!(
    (FunctionCallbackArguments::FIRST_JS_ARGUMENT_INDEX * SYSTEM_POINTER_SIZE) as u32
        == (ApiCallbackExitFrameConstants::FIRST_JS_ARGUMENT_OFFSET
            - ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_OFFSET) as u32
);

impl ApiCallbackExitFrame {
    /// In case function slot contains FunctionTemplateInfo, instantiate the
    /// function, stores it in the function slot and returns JSFunction handle.
    /// Returns an empty handle if instantiation would be required and either
    /// allow_allocation is false or interrupt-handler side effects are disallowed.
    pub unsafe fn get_function(&self, allow_allocation: AllowAllocation) -> DirectHandle<JSFunction> {
        let maybe_function = self.target();
        if is_js_function_heap_object(maybe_function) {
            return DirectHandle::from_slot(self.target_slot().location());
        }
        if !*allow_allocation.to_ref() || !AllowSideEffectsInInterruptHandler::is_allowed(self.isolate()) {
            // Instantiation would allocate and mutate JSObjects, return empty handle.
            return DirectHandle::new();
        }
        rt::dcheck!(is_function_template_info_heap_object(maybe_function));
        let function_template_info = <DirectHandle<FunctionTemplateInfo>>::with_object(
            cast::<FunctionTemplateInfo, HeapObject, _, Tagged<FunctionTemplateInfo>>(maybe_function),
            self.isolate(),
        );
        // Instantiate function for the correct context.
        rt::dcheck!(is_context(self.context()));
        let native_context = <DirectHandle<NativeContext>>::with_object(
            cast::<Context, Object, _, Tagged<Context>>(self.context()).native_context(),
            self.isolate(),
        );
        let function = <DirectHandle<JSFunction>>::from_handle(
            ApiNatives::instantiate_function_native_context(
                self.isolate(),
                native_context,
                function_template_info,
                MaybeDirectHandle::new(),
            )
            .to_handle_checked(),
        );
        self.set_target(function.deref().base);
        function
    }

    pub unsafe fn get_function_template_info(&self) -> DirectHandle<FunctionTemplateInfo> {
        let maybe_function = self.target();
        if is_js_function_heap_object(maybe_function) {
            let shared_info = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(maybe_function).shared();
            // DCHECK(shared_info->is_api_function());
            return direct_handle_tagged(shared_info.api_func_data(), self.isolate());
        }
        rt::dcheck!(is_function_template_info_heap_object(maybe_function));
        direct_handle_tagged(
            cast::<FunctionTemplateInfo, HeapObject, _, Tagged<FunctionTemplateInfo>>(maybe_function),
            self.isolate(),
        )
    }

    pub unsafe fn summarize_api_frame(
        &self,
        ret: Ptr<FrameSummaries>,
        is_constructor: bool,
        allow_allocation: AllowAllocation,
    ) {
        let function = self.get_function(allow_allocation);
        if function.is_null() {
            // get_function() would need to instantiate the function, skip this frame.
            *ret.m() = rt::zeroed!(FrameSummaries);
            ret.construct();
            return;
        }
        let pair { first: code, second: code_offset } = self.lookup_code_and_offset();
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                self.isolate(),
                self.receiver(),
                function.deref(),
                cast::<AbstractCode, Code, _, _>(code),
                code_offset,
                is_constructor
            )
        );
        ret.construct_with_summary(Ptr::to(&mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0));
    }
}

impl ApiConstructExitFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // New.target slot is located in the frame, so it has to be visited
        // explicitly.
        v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), self.new_target_slot());
        ExitFrame::iterate(self, v);
    }
}

const _: () = assert!(
    (PropertyCallbackArguments::PROPERTY_KEY_INDEX * SYSTEM_POINTER_SIZE) as u32
        == (ApiAccessorExitFrameConstants::PROPERTY_KEY_OFFSET
            - ApiAccessorExitFrameConstants::PROPERTY_CALLBACK_INFO_OFFSET) as u32
);

const _: () = assert!(
    (PropertyCallbackArguments::RETURN_VALUE_INDEX * SYSTEM_POINTER_SIZE) as u32
        == (ApiAccessorExitFrameConstants::RETURN_VALUE_OFFSET
            - ApiAccessorExitFrameConstants::PROPERTY_CALLBACK_INFO_OFFSET) as u32
);

impl ApiAccessorExitFrame {
    /// Summarize Frame
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        // Theses kinds of frames are not supposed to appear in exception stack
        // traces.
        // DCHECK_IMPLIES(is_api_named_accessor_exit(), is_name(ApiNamedAccessorExitFrame::cast(this)->property_name()));
        rt::dcheck!(is_js_receiver(self.holder()));
        *ret.m() = rt::zeroed!(FrameSummaries);
        ret.construct();
    }
}

pub unsafe fn print_index(accumulator: Ptr<StringStream>, mode: StackFramePrintMode, index: i32) {
    (*accumulator).add_with_args(
        if matches!(mode, StackFramePrintMode::OVERVIEW) {
            string_view::of(c"%5d: ")
        } else {
            string_view::of(c"[%d]: ")
        },
        index,
    );
}

pub unsafe fn string_for_stack_frame_type(type_: StackFrameType) -> Ptr<i8> {
    match type_ {
        StackFrame::ENTRY => c"EntryFrame".p(),
        StackFrame::CONSTRUCT_ENTRY => c"ConstructEntryFrame".p(),
        StackFrame::EXIT => c"ExitFrame".p(),
        StackFrame::INTERPRETED => c"InterpretedFrame".p(),
        StackFrame::BASELINE => c"BaselineFrame".p(),
        StackFrame::MAGLEV => c"MaglevFrame".p(),
        StackFrame::TURBOFAN_JS => c"TurbofanJSFrame".p(),
        StackFrame::STUB => c"StubFrame".p(),
        StackFrame::TURBOFAN_STUB_WITH_CONTEXT => c"TurbofanStubWithContextFrame".p(),
        StackFrame::BUILTIN_CONTINUATION => c"BuiltinContinuationFrame".p(),
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION => c"JavaScriptBuiltinContinuationFrame".p(),
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => c"JavaScriptBuiltinContinuationWithCatchFrame".p(),
        StackFrame::INTERNAL => c"InternalFrame".p(),
        StackFrame::CONSTRUCT => c"ConstructFrame".p(),
        StackFrame::FAST_CONSTRUCT => c"FastConstructFrame".p(),
        StackFrame::BUILTIN => c"BuiltinFrame".p(),
        StackFrame::BUILTIN_EXIT => c"BuiltinExitFrame".p(),
        StackFrame::API_CALLBACK_EXIT => c"ApiCallbackExitFrame".p(),
        StackFrame::API_CONSTRUCT_EXIT => c"ApiConstructExitFrame".p(),
        StackFrame::API_NAMED_ACCESSOR_EXIT => c"ApiNamedAccessorExitFrame".p(),
        StackFrame::API_INDEXED_ACCESSOR_EXIT => c"ApiIndexedAccessorExitFrame".p(),
        StackFrame::NATIVE => c"NativeFrame".p(),
        StackFrame::IRREGEXP => c"IrregexpFrame".p(),
        StackFrame::WASM => c"WasmFrame".p(),
        StackFrame::WASM_TO_JS => c"WasmToJsFrame".p(),
        StackFrame::JS_TO_WASM => c"JsToWasmFrame".p(),
        StackFrame::WASM_JSPI => c"WasmJspiFrame".p(),
        StackFrame::WASM_DEBUG_BREAK => c"WasmDebugBreakFrame".p(),
        StackFrame::C_WASM_ENTRY => c"CWasmEntryFrame".p(),
        StackFrame::WASM_STACK_ENTRY => c"WasmStackEntryFrame".p(),
        StackFrame::WASM_STACK_EXIT => c"WasmStackExitFrame".p(),
        StackFrame::WASM_EXIT => c"WasmExitFrame".p(),
        StackFrame::WASM_LIFTOFF_SETUP => c"WasmLiftoffSetupFrame".p(),
        StackFrame::NO_FRAME_TYPE => c"NoFrameType".p(),
        _ => unreachable!(),
    }
}

impl StackFrame {
    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        print_index(accumulator, mode, index);
        (*accumulator).add(string_view::from_value(string_for_stack_frame_type(self.type_())));
        (*accumulator).add_with_args::<Ptr<rt::c_void>>(
            string_view::of(c" [pc: %p]\n"),
            Ptr::new(self.maybe_unauthenticated_pc() as *mut rt::c_void),
        );
    }
}

impl BuiltinExitFrame {
    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        let receiver = self.receiver();
        let function = self.function();
        let sfi = function.shared();
        accumulator.print_security_token_if_changed(self.isolate(), function);
        print_index(accumulator, mode, index);
        (*accumulator).add(string_view::of(c"BuiltinExitFrame "));
        if sfi.has_builtin_id() {
            // API functions have builtin code but not builtin SFIs, so don't print the
            // builtins for those.
            (*accumulator).add_with_args(string_view::of(c"[builtin: %s] "), Builtins::name(sfi.builtin_id()));
        }
        if self.is_constructor() {
            (*accumulator).add(string_view::of(c"new "));
        }
        accumulator.print_function(self.isolate(), function, receiver);
        (*accumulator).add_with_args_string_view_tagged(string_view::of(c"(this=%o"), receiver);
        // Print the parameters.
        let parameters_count = self.compute_parameters_count();
        for i in 0..parameters_count {
            (*accumulator).add_with_args_string_view_tagged(string_view::of(c",%o"), self.get_parameter(i as i32));
        }
        (*accumulator).add(string_view::of(c")\n"));
    }
}

impl ApiCallbackExitFrame {
    pub unsafe fn print_api_frame(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        is_constructor: bool,
        allow_allocation: AllowAllocation,
    ) {
        let function = self.get_function(allow_allocation);
        if !function.is_null() {
            accumulator.print_security_token_if_changed(self.isolate(), function.deref());
        }
        print_index(accumulator, mode, index);
        (*accumulator).add(string_view::of(c"ApiCallbackExitFrame "));
        if is_constructor {
            (*accumulator).add(string_view::of(c"new "));
        }
        let receiver = self.receiver();
        if function.is_null() {
            let ft_info = self.get_function_template_info();
            (*accumulator).add_with_args::<Ptr<rt::c_void>>(
                string_view::of(c"<uninstantiated FunctionTemplateInfo: %p"),
                Ptr::new(ft_info.ptr() as *mut rt::c_void),
            );
            let class_name = TaggedObject::from_tagged_impl(ft_info.class_name().base.base);
            if is_string(class_name) {
                (*accumulator).add(string_view::of(c" class_name="));
                accumulator.print_name(class_name);
            }
            (*accumulator).add(string_view::of(c">"));
        } else {
            accumulator.print_function(self.isolate(), function.deref(), receiver);
        }
        (*accumulator).add_with_args_string_view_tagged(string_view::of(c"(this=%o"), receiver);
        // Print the parameters.
        let parameters_count = self.compute_parameters_count();
        for i in 0..parameters_count {
            (*accumulator).add_with_args_string_view_tagged(string_view::of(c",%o"), self.get_parameter(i as i32));
        }
        (*accumulator).add(string_view::of(c")\n\n"));
    }

    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        self.print_api_frame(accumulator, mode, index, false, allow_allocation);
    }
}

impl ApiConstructExitFrame {
    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        self.print_api_frame(accumulator, mode, index, true, allow_allocation);
    }
}

impl ApiNamedAccessorExitFrame {
    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        print_index(accumulator, mode, index);
        (*accumulator).add(string_view::of(c"api accessor exit frame: "));
        let name = self.property_name();
        let holder = self.holder();
        (*accumulator).add_with_args_name(string_view::of(c"(holder=%o, name=%o)\n"), holder, name);
    }
}

impl ApiIndexedAccessorExitFrame {
    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        // These frames are not created yet.
        unreachable!()
    }
}

impl CommonFrame {
    /// Returns the address of the n'th expression stack element.
    pub unsafe fn get_expression_address(&self, n: i32) -> usize {
        let offset = StandardFrameConstants::EXPRESSIONS_OFFSET;
        self.fp().wrapping_add(offset as usize).wrapping_sub(n.wrapping_mul(SYSTEM_POINTER_SIZE) as usize)
    }
}

impl UnoptimizedJSFrame {
    pub unsafe fn get_expression_address(&self, n: i32) -> usize {
        let offset = UnoptimizedFrameConstants::EXPRESSIONS_OFFSET;
        self.fp().wrapping_add(offset as usize).wrapping_sub(n.wrapping_mul(SYSTEM_POINTER_SIZE) as usize)
    }
}

impl CommonFrame {
    /// Accessors.
    /// TODO(victorgomes): CommonFrames don't have context.
    pub unsafe fn context(&self) -> TaggedObject {
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base)
    }

    pub unsafe fn position(&self) -> i32 {
        let pair { first: code, second: code_offset } = self.lookup_code_and_offset();
        code.source_position(code_offset)
    }

    pub unsafe fn compute_expressions_count(&self) -> i32 {
        let base = self.dyn_get_expression_address(0);
        let limit = self.sp().wrapping_sub(SYSTEM_POINTER_SIZE as usize);
        rt::dcheck!(base >= limit); // stack grows downwards
        // Include register-allocated locals in number of expressions.
        (base.wrapping_sub(limit) / SYSTEM_POINTER_SIZE as usize) as i32
    }

    pub unsafe fn compute_caller_state(&self, state: Ptr<StackFrameState>) {
        state.m().fp = self.caller_fp();
        if state.fp == NULL_ADDRESS {
            // An empty FP signals the first frame of a stack segment. The caller is
            // on a different stack, or is unbound (suspended stack).
            // DCHECK(isolate->wasm_stacks() != nullptr); // I.e., JSPI active
            return;
        }
        state.m().sp = self.caller_sp();
        state.m().pc_address = StackFrame::resolve_return_address_location(Ptr::new(
            self.fp().wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
        ));
        state.m().callee_fp = self.fp();
        state.m().callee_pc = self.maybe_unauthenticated_pc();
        state.m().constant_pool_address =
            Ptr::new((self.fp() + CommonFrameConstants::CONSTANT_POOL_OFFSET as usize) as *mut usize);
    }

    /// Build a list with summaries for this frame including all inlined frames.
    /// The functions are ordered bottom-to-top (i.e. summaries.last() is the
    /// top-most activation; caller comes before callee).
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        // This should only be called on frames which override this method.
        unreachable!()
    }
}

pub unsafe fn visit_spill_slot(isolate: Ptr<Isolate>, v: Ptr<RootVisitor>, spill_slot: FullObjectSlot) {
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
    let value = *spill_slot.location();
    let compressed_value = value as u32;
    let is_compressed = value <= 0xFFFF_FFFF;
    if !has_smi_tag!(compressed_value) && is_compressed {
        let mut decompressed = V8HeapCompressionScheme::decompress_tagged(compressed_value);
        let local_slot = FullObjectSlot::with_ptr_ptr(decompressed.p());
        v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), local_slot);
        // Restore compression. Generated code should be able to trust that
        // compressed spill slots remain compressed.
        *spill_slot.location().m() = V8HeapCompressionScheme::compress_object(decompressed) as usize;
        return;
    }
    v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), spill_slot);
}

pub unsafe fn visit_spill_slots(
    isolate: Ptr<Isolate>,
    v: Ptr<RootVisitor>,
    first_slot_offset: FullObjectSlot,
    tagged_slots: Vector<u8>,
) {
    let slot_offset = first_slot_offset;
    for mut bits in rt::values(tagged_slots.begin(), tagged_slots.end()) {
        while bits != 0 {
            let bit = count_trailing_zeros_u8(bits) as i32;
            bits &= !1i32.wrapping_shl(bit as u32) as u8;
            let spill_slot = slot_offset.add(bit as u32);
            visit_spill_slot(isolate, v, spill_slot);
        }
        slot_offset.add_assign::<{ SLOT_DATA_SIZE_USIZE }>(BITS_PER_BYTE as u32);
    }
}

pub unsafe fn visit_wasm_parameter_slot(v: Ptr<RootVisitor>, param_slot: FullObjectSlot) {
    // Incoming Wasm parameter slots on the stack (or spilled by
    // WasmLiftoffSetupFrame / GenericWasmToJSWrapper before parameter processing)
    // may contain arbitrary upper 32 bits if an attacker redirected an indirect
    // call or passed an untagged value. Unconditionally treat the lower 32 bits
    // as a compressed tagged value and write back the sanitized 64-bit value.
    let compressed_value = *param_slot.location() as u32;
    if has_smi_tag!(compressed_value) {
        *param_slot.location().m() = compressed_value as usize;
        return;
    }
    let mut decompressed = V8HeapCompressionScheme::decompress_tagged(compressed_value);
    let local_slot = FullObjectSlot::with_ptr_ptr(decompressed.p());
    v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), local_slot);
    *param_slot.location().m() = decompressed;
}

pub unsafe fn visit_wasm_parameter_slots(v: Ptr<RootVisitor>, start: FullObjectSlot, end: FullObjectSlot) {
    let slot = start;
    while slot.lt(end.base) {
        visit_wasm_parameter_slot(v, slot);
        slot.inc::<{ SLOT_DATA_SIZE_USIZE }>();
    }
}

pub unsafe fn get_safepoint_entry_from_code_cache(
    isolate: Ptr<Isolate>,
    inner_pointer: usize,
    entry: Ptr<InnerPointerToCodeCacheEntry>,
) -> Ptr<SafepointEntry> {
    if !entry.safepoint_is_initialized() {
        rt::object!(
            table =
                SafepointTable::construct_with_isolate_gc_safe_code(isolate, inner_pointer, *entry.code.value_mut())
        );
        entry.to_safepoint();
        entry.safepoint_entry.copy_from(table.find_entry(inner_pointer));
        rt::dcheck!(entry.safepoint_entry.base.is_initialized());
    }
    entry.safepoint_entry.p()
}

pub unsafe fn get_maglev_safepoint_entry_from_code_cache(
    isolate: Ptr<Isolate>,
    inner_pointer: usize,
    entry: Ptr<InnerPointerToCodeCacheEntry>,
) -> Ptr<MaglevSafepointEntry> {
    if !entry.safepoint_is_initialized() {
        entry.to_maglev_safepoint();
        *entry.maglev_safepoint_entry().m() =
            MaglevSafepointTable::find_entry_isolate(isolate, *entry.code.value_mut(), inner_pointer);
        rt::dcheck!(entry.maglev_safepoint_entry().base.is_initialized());
        // DCHECK_EQ(entry->safepoint_kind, InnerPointerToCodeCache::Entry::MaglevSafepoint);
        // DCHECK_EQ(entry->maglev_safepoint_entry, MaglevSafepointTable::FindEntry(isolate, entry->code.value(),
        //     inner_pointer));
    }
    entry.maglev_safepoint_entry()
}

impl WasmFrame {
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // DCHECK(!iterator->IsStackFrameIteratorForProfiler());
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

        let pair = get_wasm_code_manager().lookup_code_and_safepoint(self.isolate(), self.maybe_unauthenticated_pc());
        let wasm_code = pair.first;
        let safepoint_entry = pair.second;
        // Determine the fixed header and spill slot area size.
        // The last value in the frame header is the calling PC, which should
        // not be visited.
        let mut frame_header_size = WasmFrameConstants::FIXED_FRAME_SIZE_FROM_FP;
        if wasm_code.is_liftoff() && wasm_code.frame_has_feedback_slot() {
            // Frame has Wasm feedback slot.
            frame_header_size = frame_header_size.wrapping_add(SYSTEM_POINTER_SIZE);
        }
        let spill_slot_space = wasm_code
            .stack_slots()
            .wrapping_mul(SYSTEM_POINTER_SIZE)
            .wrapping_sub(frame_header_size.wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP));
        // Fixed frame slots.
        let frame_header_base =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp().wrapping_sub(frame_header_size as usize)));
        let frame_header_limit =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp() - CommonFrameConstants::CP_SLOT_SIZE as usize));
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
        if !self.iterator.wasm_stack().is_null() {
            maybe_stack_switch = *self.iterator.wasm_stack().stack_switch_info();
        }
        let parameters_limit =
            FullObjectSlot::with_ptr(if maybe_stack_switch.has_value() && maybe_stack_switch.source_fp == self.fp() {
                maybe_stack_switch.target_sp
            } else {
                frame_header_base.address().wrapping_sub(spill_slot_space as usize)
            });
        let spill_space_end =
            FullObjectSlot::with_ptr(frame_header_base.address().wrapping_sub(spill_slot_space as usize));
        // Visit the rest of the parameters if they are tagged.
        let has_tagged_outgoing_params = !matches!(wasm_code.kind(), WasmCodeKind::WasmFunction)
            && !matches!(wasm_code.kind(), WasmCodeKind::WasmToCapiWrapper);
        if !self.in_fast_c_call() {
            if has_tagged_outgoing_params {
                let parameters_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
                v.visit_root_pointers(Root::StackRoots, Ptr::null(), parameters_base, parameters_limit);
            } else if matches!(wasm_code.kind(), WasmCodeKind::WasmFunction) && self.callee_pc() != NULL_ADDRESS {
                // If a Wasm function calls a builtin with tagged stack parameters,
                // visit those parameters. (Calls to other Wasm functions or to
                // WasmToJsWrapperCSA have their tagged stack parameters visited by the
                // callee frame instead.)
                let builtin = OffHeapInstructionStream::try_lookup_code(self.isolate(), self.callee_pc());
                if Builtins::IsBuiltinId(builtin) {
                    let descriptor = Builtins::CallInterfaceDescriptorFor(builtin);
                    rt::dcheck!(!descriptor.allow_var_args());
                    if bitand_4(descriptor.flags(), CallInterfaceDescriptorDataFlag::NoStackScan).not() {
                        let stack_params = descriptor.get_stack_parameter_count();
                        rt::dcheck!(!(builtin == builtin::WasmToJsWrapperCSA) || stack_params == 0);
                        if stack_params > 0 {
                            let parameters_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
                            v.visit_root_pointers(
                                Root::StackRoots,
                                Ptr::null(),
                                parameters_base,
                                parameters_base.add(stack_params as u32),
                            );
                        }
                    }
                }
            }
        }
        // Visit pointer spill slots and locals.
        if safepoint_entry.is_initialized() {
            // DCHECK_GE((wasm_code->stack_slots() + BITS_PER_BYTE) / BITS_PER_BYTE, safepoint_entry.tagged_slots().size());
            visit_spill_slots(self.isolate(), v, spill_space_end, safepoint_entry.tagged_slots());
        }
        // Visit tagged parameters that have been passed to the function of this
        // frame. Conceptionally these parameters belong to the parent frame. However,
        // the exact count is only known by this frame (in the presence of tail calls,
        // this information cannot be derived from the call site).
        if wasm_code.num_tagged_parameter_slots() > 0 {
            let tagged_parameter_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.caller_sp()));
            tagged_parameter_base
                .add_assign::<{ SLOT_DATA_SIZE_USIZE }>(wasm_code.first_tagged_parameter_slot() as u32);
            let tagged_parameter_limit = tagged_parameter_base.add(wasm_code.num_tagged_parameter_slots() as u32);
            visit_wasm_parameter_slots(v, tagged_parameter_base, tagged_parameter_limit);
        }
        // Visit the instance object.
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), frame_header_base, frame_header_limit);
    }
}

impl TypedFrame {
    pub unsafe fn iterate_params_of_generic_wasm_to_js_wrapper(&self, v: Ptr<RootVisitor>) {
        let maybe_sig = *memory::<usize>(self.fp().wrapping_add(WasmToJSWrapperConstants::SIGNATURE_OFFSET));
        if maybe_sig == 0 || maybe_sig == usize::MAX {
            // The signature slot was reset after processing all incoming parameters.
            // We don't have to keep them alive anymore.
            return;
        }
        let sig = Ptr::new(maybe_sig as *mut CanonicalSig);
        // DCHECK(wasm::get_type_canonicalizer()->Contains(sig));
        let allocator = LinkageLocationAllocator::new::<6, 6>(
            GP_PARAM_REGISTERS.p(),
            FP_PARAM_REGISTERS.p(),
            *SIMD128_PARAM_REGISTERS.p(),
            0,
        );
        // The first parameter is the instance data, which we don't have to scan. We
        // have to tell the LinkageLocationAllocator about it though.
        allocator.next(MachineRepresentation::TaggedPointer);
        // Parameters are separated into two groups (first all untagged, then all
        // tagged parameters). Therefore we first have to iterate over the signature
        // first to process all untagged parameters, and afterwards we can scan the
        // tagged parameters.
        let mut has_tagged_param = false;
        let range = sig.parameters();
        for type_ in rt::values(range.begin(), range.end()) {
            let param = type_.machine_representation();
            // Skip tagged parameters (e.g. any-ref).
            if is_any_tagged(param) {
                has_tagged_param = true;
                continue;
            }
            if SYSTEM_POINTER_SIZE == 8 || !matches!(param, MachineRepresentation::Word64) {
                allocator.next(param);
            } else {
                allocator.next(MachineRepresentation::Word32);
                allocator.next(MachineRepresentation::Word32);
            }
        }
        // End the untagged area, so tagged slots come after. This means, especially,
        // that tagged parameters should not fill holes in the untagged area.
        allocator.end_slot_area();
        if !has_tagged_param {
            return;
        }
        let size_of_sig: usize = 1;
        let range_2 = sig.parameters();
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            let param = type_.machine_representation();
            // Skip untagged parameters.
            if !is_any_tagged(param) {
                continue;
            }
            let l = allocator.next(param);
            if l.is_register() {
                // Calculate the slot offset.
                let mut slot_offset: i32 = 0;
                // We have to do a reverse lookup in the kGPParamRegisters array. This
                // can be optimized if necessary.
                for i in 1..rt::len(GP_PARAM_REGISTERS.p()) {
                    if GP_PARAM_REGISTERS.p().cast::<Register>().add(i).code() as i32 == l.as_register() {
                        // The first register (the instance) does not get spilled.
                        slot_offset = i as i32 - 1;
                        break;
                    }
                }
                // Caller FP + return address + signature.
                let mut param_start_offset: usize = 2 + 1;
                let param_start =
                    FullObjectSlot::with_ptr(self.fp().wrapping_add(param_start_offset * SYSTEM_POINTER_SIZE as usize));
                let tagged_slot = param_start.add(slot_offset as u32);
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
                    self.fp().wrapping_add(param_start_offset.wrapping_mul(SYSTEM_POINTER_SIZE as usize)),
                );
                let tagged_slot = param_start.add(slot_offset as u32);
                visit_wasm_parameter_slot(v, tagged_slot);
            }
        }
    }

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // DCHECK(!iterator->IsStackFrameIteratorForProfiler());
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
        let inner_pointer = self.maybe_unauthenticated_pc();
        let entry = self.isolate().inner_pointer_to_code_cache().get_cache_entry(inner_pointer);
        check!(entry.code.base.base.base.base.base.has_value(), c"entry->code.has_value()");
        let code = *entry.code.value_mut();
        let is_generic_wasm_to_js = code.is_builtin() && code.builtin_id() == builtin::WasmToJsWrapperCSA;
        // Optimized wasm-to-js frames map to the WasmFrame type.
        rt::dcheck!(self.p().cast::<StackFrame>().type_() != StackFrame::WASM_TO_JS);
        if is_generic_wasm_to_js {
            self.iterate_params_of_generic_wasm_to_js_wrapper(v);
        }
        // DCHECK(code->is_turbofanned());
        let safepoint_entry = get_safepoint_entry_from_code_cache(self.isolate(), inner_pointer, entry);
        // Determine the fixed header and spill slot area size.
        let frame_header_size = TypedFrameConstants::FIXED_FRAME_SIZE_FROM_FP;
        let spill_slots_size = (code.stack_slots() as i32)
            .wrapping_mul(SYSTEM_POINTER_SIZE)
            .wrapping_sub(frame_header_size + CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP);
        // Fixed frame slots.
        let frame_header_base =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp().wrapping_sub(frame_header_size as usize)));
        let frame_header_limit =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp() - CommonFrameConstants::CP_SLOT_SIZE as usize));
        let spill_slots_end =
            FullObjectSlot::with_ptr(frame_header_base.address().wrapping_sub(spill_slots_size as usize));
        // Visit the rest of the parameters. A fast C call has no outgoing parameters
        // to visit, and its sp() is unknown.
        if !self.in_fast_c_call() && self.has_tagged_outgoing_params(code) {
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
            if !self.iterator.wasm_stack().is_null() {
                maybe_stack_switch = *self.iterator.wasm_stack().stack_switch_info();
            }
            let parameters_limit = FullObjectSlot::with_ptr(
                if maybe_stack_switch.has_value() && maybe_stack_switch.source_fp == self.fp() {
                    maybe_stack_switch.target_sp
                } else {
                    frame_header_base.address().wrapping_sub(spill_slots_size as usize)
                },
            );
            let parameters_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
            v.visit_root_pointers(Root::StackRoots, Ptr::null(), parameters_base, parameters_limit);
        }
        // Visit pointer spill slots and locals.
        // DCHECK_GE((code->stack_slots() + BITS_PER_BYTE) / BITS_PER_BYTE, safepoint_entry.tagged_slots().size());
        visit_spill_slots(self.isolate(), v, spill_slots_end, safepoint_entry.tagged_slots());
        // Visit fixed header region.
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), frame_header_base, frame_header_limit);
        // Visit the return address in the callee and incoming arguments.
        self.iterate_pc(v, self.constant_pool_address(), code);
    }
}

impl MaglevFrame {
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // DCHECK(!iterator->IsStackFrameIteratorForProfiler());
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
        let inner_pointer = self.pc();
        let entry = self.isolate().inner_pointer_to_code_cache().get_cache_entry(inner_pointer);
        check!(entry.code.base.base.base.base.base.has_value(), c"entry->code.has_value()");
        let code = *entry.code.value_mut();
        // DCHECK(code->is_maglevved());
        let maglev_safepoint_entry = *get_maglev_safepoint_entry_from_code_cache(self.isolate(), inner_pointer, entry);
        // Fixed frame slots.
        let frame_header_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.fp().wrapping_sub(StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP as usize),
        ));
        let frame_header_limit =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp() - CommonFrameConstants::CP_SLOT_SIZE as usize));
        // Determine spill slot area count.
        let tagged_slot_count = maglev_safepoint_entry.num_tagged_slots();
        let spill_slot_count = code.stack_slots().wrapping_sub(StandardFrameConstants::FIXED_SLOT_COUNT as u32);
        // Visit the outgoing parameters if they are tagged.
        // DCHECK(code->has_tagged_outgoing_params());
        let parameters_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
        let parameters_limit =
            (*Ptr::to(&mut frame_header_base.sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(spill_slot_count)))
                .sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(maglev_safepoint_entry.num_extra_spill_slots() as u32);
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), parameters_base, parameters_limit);
        // Maglev can also spill registers, tagged and untagged, just before making
        // a call. These are distinct from normal spill slots and live between the
        // normal spill slots and the pushed parameters. Some of these are tagged,
        // as indicated by the tagged register indexes, and should be visited too.
        if maglev_safepoint_entry.num_extra_spill_slots() > 0 {
            let pushed_register_base =
                (*Ptr::to(&mut frame_header_base.sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(spill_slot_count)))
                    .sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(1);
            let mut tagged_register_indexes = maglev_safepoint_entry.tagged_register_indexes();
            while tagged_register_indexes != 0 {
                let index = count_trailing_zeros_u32(tagged_register_indexes) as i32;
                tagged_register_indexes &= !1i32.wrapping_shl(index as u32) as u32;
                let spill_slot = pushed_register_base.sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(index as u32);
                visit_spill_slot(self.isolate(), v, spill_slot);
            }
        }
        // Visit tagged spill slots.
        for i in 0..tagged_slot_count {
            let spill_slot = (*Ptr::to(&mut frame_header_base.sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(1)))
                .sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(i);
            visit_spill_slot(self.isolate(), v, spill_slot);
        }
        // Visit fixed header region (the context and JSFunction), skipping the
        // argument count since it is stored untagged.
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), frame_header_base.add(1), frame_header_limit);
        // Visit the return address in the callee and incoming arguments.
        self.iterate_pc(v, self.constant_pool_address(), code);
    }

    pub unsafe fn get_innermost_function(&self) -> DirectHandle<JSFunction> {
        rt::temp!(t, FrameSummaries);
        self.summarize(t.p(), AllowAllocation::new(true));
        DirectHandle::from_handle(t.live().frames.back_mut().as_java_script().function())
    }

    pub unsafe fn get_bytecode_offset_for_osr(&self) -> BytecodeOffset {
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let code = self.lookup_code();
        let data = self.get_deoptimization_data(code, deopt_index.p());
        if deopt_index == SafepointEntryBase::NO_DEOPT_INDEX {
            check!(data.base.is_null(), c"data.is_null()");
            fatal!(c"Missing deoptimization information for OptimizedJSFrame::Summarize.");
        }
        rt::local!(
            it = DeoptimizationFrameTranslationIterator::construct(
                data.frame_translation(),
                data.translation_index(deopt_index).value()
            )
        );
        // Search the innermost interpreter frame and get its bailout id. The
        // translation stores frames bottom up.
        let mut js_frames = it.enter_begin_opcode().js_frame_count;
        rt::dcheck!(js_frames > 0);
        let mut offset = BytecodeOffset::none();
        while js_frames > 0 {
            let frame = it.seek_next_js_frame();
            js_frames -= 1;
            if is_translation_interpreter_frame_opcode(frame) {
                offset = BytecodeOffset::new(it.next_operand());
                it.skip_operands(translation_opcode_operand_count(frame).wrapping_sub(1));
            } else {
                it.skip_operands(translation_opcode_operand_count(frame));
            }
        }
        offset
    }
}

impl CommonFrame {
    pub unsafe fn has_tagged_outgoing_params(&self, code_lookup: Tagged<GcSafeCode>) -> bool {
        // With inlined JS-to-Wasm calls, we can be in an OptimizedJSFrame and
        // directly call a Wasm function from JavaScript. In this case the Wasm frame
        // is responsible for visiting incoming potentially tagged parameters.
        // (This is required for tail-call support: If the direct callee tail-called
        // another function which then caused a GC, the caller would not be able to
        // determine where there might be tagged parameters.)
        let wasm_callee = get_wasm_code_manager().lookup_code_isolate(self.isolate(), self.callee_pc());
        if !wasm_callee.is_null() {
            return false;
        }
        if is_wasm_to_js_wrapper_csa(self.callee_pc()) {
            return false;
        }
        code_lookup.has_tagged_outgoing_params()
    }
}

impl TurbofanStubWithContextFrame {
    pub unsafe fn unchecked_code(&self) -> TaggedHeapObject {
        let code_lookup = self.isolate().heap_mut().gc_safe_try_find_code_for_inner_pointer(self.pc());
        if !code_lookup.base.base.base.base.base.has_value() {
            return TaggedHeapObject::new();
        }
        code_lookup.value_mut().base
    }
}

impl CommonFrame {
    pub unsafe fn iterate_turbofan_js_optimized_frame(&self, v: Ptr<RootVisitor>) {
        // DCHECK(!iterator->IsStackFrameIteratorForProfiler());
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
        let inner_pointer = self.maybe_unauthenticated_pc();
        let entry = self.isolate().inner_pointer_to_code_cache().get_cache_entry(inner_pointer);
        check!(entry.code.base.base.base.base.base.has_value(), c"entry->code.has_value()");
        let code = *entry.code.value_mut();
        // DCHECK(code->is_turbofanned());
        let safepoint_entry = get_safepoint_entry_from_code_cache(self.isolate(), inner_pointer, entry);
        // Determine the fixed header and spill slot area size.
        let frame_header_size = StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP;
        let spill_slot_count = (code.stack_slots() as i32).wrapping_sub(StandardFrameConstants::FIXED_SLOT_COUNT);
        // Fixed frame slots.
        let frame_header_base =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp().wrapping_sub(frame_header_size as usize)));
        let frame_header_limit =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp() - CommonFrameConstants::CP_SLOT_SIZE as usize));
        let parameters_limit = frame_header_base.sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(spill_slot_count as u32);
        if !self.in_fast_c_call() {
            // Parameters passed to the callee.
            let parameters_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
            // Visit the outgoing parameters if they are tagged.
            if self.has_tagged_outgoing_params(code) {
                v.visit_root_pointers(Root::StackRoots, Ptr::null(), parameters_base, parameters_limit);
            }
        } else {
            // There are no outgoing parameters to visit for fast C calls.
        }
        // Spill slots are in the region ]frame_header_base, parameters_limit];
        // Visit pointer spill slots and locals.
        // DCHECK_GE((code->stack_slots() + BITS_PER_BYTE) / BITS_PER_BYTE, safepoint_entry.tagged_slots().size());
        visit_spill_slots(self.isolate(), v, parameters_limit, safepoint_entry.tagged_slots());
        // Visit fixed header region (the context and JSFunction), skipping the
        // argument count since it is stored untagged.
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), frame_header_base.add(1), frame_header_limit);
        // Visit the return address in the callee and incoming arguments.
        self.iterate_pc(v, self.constant_pool_address(), code);
    }
}

impl TurbofanStubWithContextFrame {
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) { self.iterate_turbofan_js_optimized_frame(v); }
}

impl TurbofanJSFrame {
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) { self.iterate_turbofan_js_optimized_frame(v); }
}

impl StubFrame {
    pub unsafe fn unchecked_code(&self) -> TaggedHeapObject {
        let code_lookup = self.isolate().heap_mut().gc_safe_try_find_code_for_inner_pointer(self.pc());
        if !code_lookup.base.base.base.base.base.has_value() {
            return TaggedHeapObject::new();
        }
        code_lookup.value_mut().base
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found. Only
    /// TurboFan stub frames are supported.
    pub unsafe fn lookup_exception_handler_in_table(&self) -> i32 {
        let pair { first: code, second: pc_offset } = self.lookup_code_and_offset();
        // DCHECK(code->is_turbofanned());
        // DCHECK(code->has_handler_table());
        rt::local!(table = HandlerTable::construct(code));
        table.lookup_return(pc_offset)
    }

    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        ret.construct();
        let _summaries = rt::guard(ret);
        let code = self.lookup_code();
        if !matches!(code.kind(), CodeKind::BUILTIN) {
            core::mem::forget(_summaries);
            return;
        }
        // We skip most stub frames from stack traces, but a few builtins
        // specifically exist to pretend to be another builtin throwing an
        // exception.
        match code.builtin_id() {
            builtin::ThrowDataViewTypeError
            | builtin::ThrowDataViewDetachedError
            | builtin::ThrowDataViewOutOfBounds
            | builtin::ThrowIndexOfCalledOnNull
            | builtin::ThrowToLowerCaseCalledOnNull
            | builtin::WasmIntToString => {
                // When adding builtins here, also implement naming support for them.
                // DCHECK_NE(nullptr, Builtins::name_for_stack_trace(isolate(), code->builtin_id()));
                rt::local!(summary = BuiltinFrameSummary::construct(self.isolate(), code.builtin_id()));
                ret.frames.push_back_frame_summary(Ptr::to(
                    &mut rt::scoped(FrameSummary::from_builtin_frame_summary(*summary)).0,
                ));
            }
            _ => {}
        }
        core::mem::forget(_summaries);
    }
}

impl JavaScriptFrame {
    /// Debugger access.
    pub unsafe fn set_parameter_value(&self, index: i32, value: TaggedObject) {
        check_le!(-1, index, c"-1 <= index");
        check!(index == -1 || (index as u32) < self.get_actual_argument_count().max(self.dyn_compute_parameters_count()), c"index == -1 || static_cast<uint32_t>(index) < std::max(GetActualArgumentCount(), ComputeParametersCount())");
        *memory::<usize>(self.get_parameter_slot(index)).m() = value.ptr();
    }

    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn is_constructor(&self) -> bool { CommonFrameWithJSLinkage::is_construct_frame(self.caller_fp()) }
}

impl CommonFrameWithJSLinkage {
    pub unsafe fn unchecked_code(&self) -> TaggedHeapObject {
        self.function().code(IsolateForSandbox::from_isolate(self.isolate())).base
    }
}

impl TurbofanJSFrame {
    pub unsafe fn compute_parameters_count(&self) -> u32 {
        if matches!(self.gc_safe_lookup_code().kind(), CodeKind::BUILTIN) {
            let argc = *memory::<isize>(self.fp().wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize)) as u32;
            rt::dcheck!(argc >= kJSArgcReceiverSlots as u32);
            argc.wrapping_sub(kJSArgcReceiverSlots as u32)
        } else {
            CommonFrameWithJSLinkage::compute_parameters_count(self)
        }
    }
}

impl JavaScriptFrame {
    pub unsafe fn get_caller_stack_pointer(&self) -> usize {
        self.fp().wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize)
    }

    /// Return a list with {SharedFunctionInfo} objects of this frame.
    pub unsafe fn get_functions(&self, functions: Ptr<VectorSharedFunctionInfoTagged>) {
        // DCHECK(functions->empty());
        functions.push_back_move(self.function().shared());
    }

    pub unsafe fn get_functions_handle(&self, functions: Ptr<VectorSharedFunctionInfoHandle>) {
        // DCHECK(functions->empty());
        rt::scoped!(VectorSharedFunctionInfoTagged, raw_functions = VectorSharedFunctionInfoTagged::new());
        self.dyn_get_functions(raw_functions.p());
        let isolate = Isolate::Current();
        for raw_function in rt::each(raw_functions.begin_mut().__i, raw_functions.end_mut().__i) {
            functions.push_back_move(Handle_2::with_object(*raw_function, isolate));
        }
    }

    /// Returns {AbstractCode, code offset} pair for this frame's PC value.
    pub unsafe fn get_active_code_and_offset(&self) -> TupleAbstractCode {
        let mut code_offset: i32 = 0;
        let abstract_code: Tagged<AbstractCode> = if self.is_interpreted() {
            let iframe = InterpretedFrame::cast(self.p().cast());
            code_offset = iframe.get_bytecode_offset();
            cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(iframe.get_bytecode_array())
        } else if self.is_baseline() {
            // TODO(pthier): AbstractCode should fully support Baseline code.
            let baseline_frame = BaselineFrame::cast(self.p().cast());
            code_offset = baseline_frame.get_bytecode_offset();
            cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(baseline_frame.get_bytecode_array())
        } else {
            let pair { first: code, second: pc_offset } = self.lookup_code_and_offset();
            cast::<AbstractCode, Code, _, Tagged<AbstractCode>>(code)
        };
        TupleAbstractCode::new(abstract_code, code_offset)
    }
}

impl CommonFrameWithJSLinkage {
    #[inline(always)]
    pub unsafe fn dyn_is_constructor(&self) -> bool {
        ((*self.p().cast::<Ptr<CommonFrameWithJSLinkageVtable>>()).is_constructor)(self.p().raw())
    }

    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn is_constructor(&self) -> bool { Self::is_construct_frame(self.caller_fp()) }

    /// Summarize Frame
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        let pair { first: gcsafe_code, second: offset } = self.gc_safe_lookup_code_and_offset();
        let code = <DirectHandle<Code>>::with_object(
            trusted_cast::<Code, GcSafeCode, _, Tagged<Code>>(gcsafe_code),
            self.isolate(),
        );
        if matches!(code.kind(), CodeKind::BUILTIN) && code.builtin_id() == builtin::WasmMethodWrapper {
            // Skip generated method wrappers, they are not useful to see in traces.
            *ret.m() = rt::zeroed!(FrameSummaries);
            ret.construct();
            return;
        }
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                self.isolate(),
                self.receiver(),
                self.function(),
                cast::<AbstractCode, Code, _, DirectHandle<AbstractCode>>(code).deref(),
                offset,
                self.dyn_is_constructor()
            )
        );
        ret.construct_with_summary(Ptr::to(&mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0));
    }
}

impl JavaScriptFrame {
    /// Accessors.
    pub unsafe fn function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.function_slot_object())
    }

    pub unsafe fn unchecked_function(&self) -> TaggedObject {
        // During deoptimization of an optimized function, we may have yet to
        // materialize some closures on the stack. The arguments marker object
        // marks this case.
        // DCHECK(is_js_function(function_slot_object()) || ReadOnlyRoots(isolate()).arguments_marker() ==
        //     function_slot_object());
        self.function_slot_object()
    }
}

impl CommonFrameWithJSLinkage {
    /// Access the parameters.
    pub unsafe fn receiver(&self) -> TaggedObject {
        // TODO(cbruni): document this better
        self.get_parameter(-1)
    }
}

impl JavaScriptFrame {
    pub unsafe fn context(&self) -> TaggedObject {
        let offset = StandardFrameConstants::CONTEXT_OFFSET;
        let maybe_result = TaggedObject::with_usize(*memory::<usize>(self.fp().wrapping_add(offset as usize)));
        rt::dcheck!(!is_smi_object(maybe_result));
        maybe_result
    }

    pub unsafe fn script(&self) -> Tagged<Script> {
        cast::<Script, HeapObject, _, _>(self.function().shared().script())
    }
}

impl CommonFrameWithJSLinkage {
    /// Lookup exception handler for current {pc}, returns -1 if none found. Also
    /// returns data associated with the handler site specific to the frame type:
    ///  - OptimizedJSFrame  : Data is not used and will not return a value.
    ///  - UnoptimizedJSFrame: Data is the register index holding the context.
    pub unsafe fn lookup_exception_handler_in_table(
        &self,
        stack_depth: Ptr<i32>,
        prediction: Ptr<CatchPrediction>,
    ) -> i32 {
        -1
    }
}

impl JavaScriptFrame {
    pub unsafe fn print_function_and_offset(
        isolate: Ptr<Isolate>,
        function: Tagged<JSFunction>,
        code: Tagged<AbstractCode>,
        code_offset: i32,
        file: Ptr<IOFILE>,
        print_line_number: bool,
    ) {
        printf_io_file(
            file,
            c"%s".p(),
            rt::va!(code_kind_to_marker(code.kind(), code.is_context_specialized(), code.osr_offset())),
        );
        function.print_name(file);
        printf_io_file(file, c"+%d".p(), rt::va!(code_offset));
        if print_line_number {
            let shared = function.shared();
            let source_pos = code.source_position(isolate, code_offset);
            let maybe_script = TaggedObject::from_tagged_impl(shared.script().base);
            if is_script(maybe_script) {
                let script = cast::<Script, Object, _, Tagged<Script>>(maybe_script);
                let line = script.get_line_number(source_pos).wrapping_add(1);
                let script_name_raw = script.name();
                if is_string(script_name_raw) {
                    let script_name = cast::<String, Object, _, Tagged<String>>(script.name());
                    rt::scoped!(
                        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                        c_script_name = script_name.to_c_string(Ptr::null())
                    );
                    printf_io_file(file, c" at %s:%d".p(), rt::va!(c_script_name.get(), line));
                } else {
                    printf_io_file(file, c" at <unknown>:%d".p(), rt::va!(line));
                }
            } else {
                printf_io_file(file, c" at <unknown>:<unknown>".p(), rt::va!());
            }
        }
    }

    pub unsafe fn print_top(isolate: Ptr<Isolate>, file: Ptr<IOFILE>, print_args: bool, print_line_number: bool) {
        // constructor calls
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        while !it.done() {
            if it.frame().is_javascript() {
                let frame = it.frame();
                if frame.is_constructor() {
                    printf_io_file(file, c"new ".p(), rt::va!());
                }
                let function = frame.function();
                let (code, code_offset) = frame.get_active_code_and_offset().parts();
                Self::print_function_and_offset(isolate, function, code, code_offset, file, print_line_number);
                if print_args {
                    // function arguments
                    // (we are intentionally only printing the actually
                    // supplied parameters, not all parameters required)
                    printf_io_file(file, c"(this=".p(), rt::va!());
                    short_print(frame.receiver(), file);
                    let length = frame.dyn_compute_parameters_count();
                    for i in 0..length {
                        printf_io_file(file, c", ".p(), rt::va!());
                        short_print(frame.get_parameter(i as i32), file);
                    }
                    printf_io_file(file, c")".p(), rt::va!());
                }
                break;
            }
            it.advance();
        }
    }

    pub unsafe fn collect_function_and_offset_for_ic_stats(
        isolate: Ptr<Isolate>,
        function: Tagged<JSFunction>,
        code: Tagged<AbstractCode>,
        code_offset: i32,
    ) {
        let ic_stats = ICStats::instance();
        let ic_info = ic_stats.current();
        let shared = function.shared();
        ic_info.m().function_name =
            ic_stats.get_or_cache_function_name(IsolateForSandbox::from_isolate(isolate), function);
        ic_info.m().script_offset = code_offset;
        let source_pos = code.source_position(isolate, code_offset);
        let maybe_script = TaggedObject::from_tagged_impl(shared.script_with_acquire_load_tag(ACQUIRE_LOAD).base);
        if is_script(maybe_script) {
            let script = cast::<Script, Object, _, Tagged<Script>>(maybe_script);
            let mut info = ScriptPositionInfo::new();
            script.get_position_info(source_pos, info.p(), OffsetFlag::WithOffset);
            ic_info.m().line_num = info.line.wrapping_add(1);
            ic_info.m().column_num = info.column.wrapping_add(1);
            ic_info.m().script_name = ic_stats.get_or_cache_script_name(script);
        }
    }
}

impl CommonFrameWithJSLinkage {
    pub unsafe fn get_parameter(&self, index: i32) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(self.get_parameter_slot(index)))
    }

    pub unsafe fn compute_parameters_count(&self) -> u32 {
        // DCHECK(!iterator->IsStackFrameIteratorForProfiler() && isolate()->heap()->gc_state() == Heap::NOT_IN_GC);
        // Use the (trusted) parameter count from the Bytecode or Code object.
        let parameter_count: u32;
        if self.is_unoptimized_js() {
            parameter_count = UnoptimizedJSFrame::cast(self.p().cast())
                .get_bytecode_array()
                .parameter_count_without_receiver() as u32;
        } else {
            let code = self.gc_safe_lookup_code();
            parameter_count = code.parameter_count_without_receiver() as u32;
            let _cmp = code.parameter_count() != kDontAdaptArgumentsSentinel;
            rt::check!(_cmp, v8_fatal, c"code->parameter_count() != kDontAdaptArgumentsSentinel");
        }
        parameter_count
    }
}

impl JavaScriptFrame {
    pub unsafe fn get_actual_argument_count(&self) -> u32 {
        let argc = *memory::<isize>(self.fp().wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize)) as u32;
        rt::dcheck!(argc >= kJSArgcReceiverSlots as u32);
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }
}

impl JavaScriptBuiltinContinuationFrame {
    pub unsafe fn function(&self) -> Tagged<JSFunction> {
        let offset = BuiltinContinuationFrameConstants::FUNCTION_OFFSET;
        cast::<JSFunction, Object, _, _>(TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(offset as usize),
        )))
    }

    pub unsafe fn compute_parameters_count(&self) -> u32 {
        // Assert that the first allocatable register is also the argument count
        // register.
        // DCHECK_EQ(RegisterConfiguration::default()->get_allocatable_general_code(0),
        //     JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER.code());
        let argc_object = TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(BuiltinContinuationFrameConstants::ARG_C_OFFSET as usize),
        ));
        let argc = Smi::to_uint(argc_object);
        rt::dcheck!(argc >= kJSArgcReceiverSlots as u32);
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }

    pub unsafe fn get_sp_to_fp_delta(&self) -> isize {
        let height_slot =
            self.fp().wrapping_add(BuiltinContinuationFrameConstants::FRAME_S_PTO_FP_DELTA_AT_DEOPTIMIZE as usize);
        let height =
            Smi::to_int(TaggedObject::from_tagged_impl(TaggedSmi::with_ptr(*memory::<usize>(height_slot)).base))
                as isize;
        height
    }

    pub unsafe fn context(&self) -> TaggedObject {
        TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(BuiltinContinuationFrameConstants::BUILTIN_CONTEXT_OFFSET as usize),
        ))
    }
}

impl JavaScriptBuiltinContinuationWithCatchFrame {
    /// Patch in the exception object at the appropriate location into the stack
    /// frame.
    pub unsafe fn set_exception(&self, exception: TaggedObject) {
        let argc = self.compute_parameters_count();
        let exception_argument_slot = self
            .fp()
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
            .wrapping_add((argc as usize).wrapping_sub(1).wrapping_mul(SYSTEM_POINTER_SIZE as usize));
        // Only allow setting exception if previous value was the hole.
        let _cmp = cmp_eq_impl_lhs_the_hole(
            ReadOnlyRoots::from_isolate(self.isolate()).the_hole_value(),
            TaggedObject::with_usize(*memory::<usize>(exception_argument_slot)),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"ReadOnlyRoots(isolate()).the_hole_value() == Tagged<Object>(Memory<Address>(exception_argument_slot))"
        );
        *memory::<usize>(exception_argument_slot).m() = exception.ptr();
    }
}

impl JavaScriptFrameSummary {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        receiver: TaggedObject,
        function: Tagged<JSFunction>,
        abstract_code: Tagged<AbstractCode>,
        code_offset: i32,
        is_constructor: bool,
    ) {
        *self.p().cast::<FrameSummaryBase>().m() = FrameSummaryBase::new(isolate, FrameSummaryKind::JAVASCRIPT);
        self.m().receiver = Handle::<Object>::with_object_object(receiver, isolate);
        self.m().function = Handle_2::with_object(function, isolate);
        self.m().abstract_code = Handle_2::with_object(abstract_code, isolate);
        self.m().code_offset = code_offset;
        self.m().is_constructor = is_constructor;
        // DCHECK_IMPLIES(code_kind_is_optimized_js_function(abstract_code->kind()), (v8_flags.maglev_inline_api_calls &&
        //     abstract_code->kind() == CodeKind::MAGLEV && function->shared()->is_api_function()));
    }
}

impl FrameSummary {
    pub unsafe fn ensure_source_positions_available(&self) {
        if self.is_java_script() {
            self.javascript_summary().ensure_source_positions_available();
        }
    }

    pub unsafe fn are_source_positions_available(&self) -> bool {
        if self.is_java_script() {
            return self.javascript_summary().are_source_positions_available();
        }
        true
    }
}

impl JavaScriptFrameSummary {
    pub unsafe fn ensure_source_positions_available(&self) {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(self.function().shared(), self.isolate());
        SharedFunctionInfo::ensure_source_positions_available(self.isolate(), shared);
    }

    pub unsafe fn are_source_positions_available(&self) -> bool {
        if !V8_FLAGS.enable_lazy_source_positions.to_value() {
            return true;
        }
        let sfi = self.function().shared();
        sfi.has_bytecode_array() && sfi.get_bytecode_array_isolate(self.isolate()).has_source_position_table()
    }

    pub unsafe fn is_subject_to_debugging(&self) -> bool { self.function().shared().is_subject_to_debugging() }

    pub unsafe fn source_position(&self) -> i32 {
        self.abstract_code().source_position(self.isolate(), self.code_offset())
    }

    pub unsafe fn source_statement_position(&self) -> i32 {
        self.abstract_code().source_statement_position(self.isolate(), self.code_offset())
    }

    pub unsafe fn script(&self) -> Handle<Object> {
        Handle::from_handle(handle::<_, Handle_2<HeapObject>>(self.function.shared().script(), self.isolate()))
    }

    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> {
        direct_handle_tagged(self.function.native_context(), self.isolate())
    }

    pub unsafe fn create_stack_frame_info(&self) -> DirectHandle<StackFrameInfo> {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(self.function.shared(), self.isolate());
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
            self.isolate(),
        );
        let mut function_name = JSFunction::get_debug_name(
            self.isolate(),
            DirectHandle::from_handle(self.function),
            AllowAllocation::new(true),
        );
        if function_name.length() == 0 && script.is_eval() {
            function_name =
                <DirectHandle<String>>::from_handle_internalized_string(self.isolate().factory().eval_string());
        }
        let bytecode_offset = self.code_offset();
        if bytecode_offset == FUNCTION_ENTRY_BYTECODE_OFFSET {
            // For the special function entry bytecode offset (-1), which signals
            // that the stack trace was captured while the function entry was
            // executing (i.e. during the interrupt check), we cannot store this
            // sentinel in the bit field, so we just eagerly lookup the source
            // position within the script.
            SharedFunctionInfo::ensure_source_positions_available(self.isolate(), shared);
            let source_position = self.abstract_code().source_position(self.isolate(), bytecode_offset);
            return self.isolate().factory().new_stack_frame_info(
                DirectHandleSharedFunctionInfo::from_direct_handle_script(script),
                source_position,
                function_name,
                self.is_constructor(),
            );
        }
        self.isolate().factory().new_stack_frame_info(
            DirectHandleSharedFunctionInfo::from_direct_handle_shared_function_info(shared),
            bytecode_offset,
            function_name,
            self.is_constructor(),
        )
    }
}

impl WasmFrameSummary {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        instance_data: Handle_2<WasmTrustedInstanceData>,
        code: Ptr<WasmCode>,
        byte_offset: i32,
        function_index: i32,
    ) {
        *self.p().cast::<FrameSummaryBase>().m() = FrameSummaryBase::new(isolate, FrameSummaryKind::WASM);
        self.m().instance_data = instance_data;
        self.m().code = code;
        self.m().byte_offset = byte_offset;
        self.m().function_index = function_index;
    }

    pub unsafe fn receiver(&self) -> Handle<Object> { Handle::from_handle(self.isolate().global_proxy()) }

    pub unsafe fn function_index(&self) -> u32 { self.function_index as u32 }

    pub unsafe fn source_position(&self) -> i32 {
        let module = self.wasm_trusted_instance_data().module();
        get_source_position(module, self.function_index(), self.code_offset() as u32)
    }

    pub unsafe fn script(&self) -> Handle_2<Script> {
        handle(self.wasm_instance().module_object().script(), self.isolate())
    }

    pub unsafe fn wasm_instance(&self) -> DirectHandle<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(self.instance_data.has_instance_object(), c"instance_data_->has_instance_object()");
        direct_handle_tagged(self.instance_data.instance_object(), self.isolate())
    }

    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> {
        direct_handle_tagged(self.wasm_trusted_instance_data().native_context(), self.isolate())
    }

    pub unsafe fn create_stack_frame_info(&self) -> DirectHandle<StackFrameInfo> {
        let function_name = get_wasm_function_debug_name(
            self.isolate(),
            DirectHandle::from_handle(self.instance_data),
            self.function_index(),
        );
        self.isolate().factory().new_stack_frame_info(
            DirectHandleSharedFunctionInfo::from_handle_script(self.script()),
            self.source_position(),
            function_name,
            false,
        )
    }
}

impl WasmInlinedFrameSummary {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        instance_data: Handle_2<WasmTrustedInstanceData>,
        function_index: i32,
        op_wire_bytes_offset: i32,
    ) {
        *self.p().cast::<FrameSummaryBase>().m() = FrameSummaryBase::new(isolate, FrameSummaryKind::WASM_INLINED);
        self.m().instance_data = instance_data;
        self.m().function_index = function_index;
        self.m().op_wire_bytes_offset = op_wire_bytes_offset;
    }

    pub unsafe fn wasm_instance(&self) -> DirectHandle<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(self.instance_data.has_instance_object(), c"instance_data_->has_instance_object()");
        direct_handle_tagged(self.instance_data.instance_object(), self.isolate())
    }

    pub unsafe fn receiver(&self) -> Handle<Object> { Handle::from_handle(self.isolate().global_proxy()) }

    pub unsafe fn function_index(&self) -> u32 { self.function_index as u32 }

    pub unsafe fn source_position(&self) -> i32 {
        let module = self.instance_data.module();
        get_source_position(module, self.function_index(), self.code_offset() as u32)
    }

    pub unsafe fn script(&self) -> Handle_2<Script> {
        handle(self.wasm_instance().module_object().script(), self.isolate())
    }

    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> {
        direct_handle_tagged(self.wasm_trusted_instance_data().native_context(), self.isolate())
    }

    pub unsafe fn create_stack_frame_info(&self) -> DirectHandle<StackFrameInfo> {
        let function_name = get_wasm_function_debug_name(
            self.isolate(),
            DirectHandle::from_handle(self.instance_data),
            self.function_index(),
        );
        self.isolate().factory().new_stack_frame_info(
            DirectHandleSharedFunctionInfo::from_handle_script(self.script()),
            self.source_position(),
            function_name,
            false,
        )
    }
}

impl BuiltinFrameSummary {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, builtin: Builtin) {
        *self.p().cast::<FrameSummaryBase>().m() = FrameSummaryBase::new(isolate, FrameSummaryKind::BUILTIN);
        self.m().builtin = builtin;
    }

    pub unsafe fn receiver(&self) -> Handle<Object> { Handle::from_handle(self.isolate().factory().undefined_value()) }

    pub unsafe fn script(&self) -> Handle<Object> { Handle::from_handle(self.isolate().factory().undefined_value()) }

    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> {
        DirectHandle::from_handle(self.isolate().native_context())
    }

    pub unsafe fn create_stack_frame_info(&self) -> DirectHandle<StackFrameInfo> {
        let name_str = <DirectHandle<String>>::from_handle(self.isolate().factory().new_string_from_ascii_checked(
            Builtins::NameForStackTrace(self.isolate(), self.builtin),
            AllocationType::Young,
        ));
        self.isolate().factory().new_stack_frame_info(
            DirectHandleSharedFunctionInfo::from_handle_script(cast::<Script, Object, _, _>(self.script())),
            self.source_position(),
            name_str,
            false,
        )
    }
}

impl FrameSummary {
    pub unsafe fn destroy(&self) {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => {}
            FrameSummaryKind::BUILTIN => {}
            FrameSummaryKind::WASM => {}
            FrameSummaryKind::WASM_INLINED => {}
        }
    }

    pub unsafe fn get_innermost(ret: Ptr<Self>, frame: Ptr<CommonFrame>) {
        rt::local!(summaries, FrameSummaries);
        frame.dyn_summarize(summaries, AllowAllocation::new(true));
        let _summaries = rt::guard(summaries);
        rt::dcheck!(0 < summaries.size());
        *ret.m() = *summaries.frames.back_mut();
    }

    pub unsafe fn get(ret: Ptr<Self>, frame: Ptr<CommonFrame>, index: i32) {
        rt::dcheck!(0 <= index);
        rt::local!(summaries, FrameSummaries);
        frame.dyn_summarize(summaries, AllowAllocation::new(true));
        let _summaries = rt::guard(summaries);
        rt::dcheck!(summaries.size() > index);
        *ret.m() = *summaries.frames.index_mut(index as usize);
    }

    /// Dispatched accessors.
    pub unsafe fn receiver(&self) -> Handle<Object> {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().receiver(),
            FrameSummaryKind::WASM => self.wasm_summary().receiver(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().receiver(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().receiver(),
        }
    }

    pub unsafe fn code_offset(&self) -> i32 {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().code_offset(),
            FrameSummaryKind::WASM => self.wasm_summary().code_offset(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().code_offset(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().code_offset(),
        }
    }

    pub unsafe fn is_constructor(&self) -> bool {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().is_constructor(),
            FrameSummaryKind::WASM => self.wasm_summary().is_constructor(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().is_constructor(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().is_constructor(),
        }
    }

    pub unsafe fn is_subject_to_debugging(&self) -> bool {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().is_subject_to_debugging(),
            FrameSummaryKind::WASM => self.wasm_summary().is_subject_to_debugging(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().is_subject_to_debugging(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().is_subject_to_debugging(),
        }
    }

    pub unsafe fn script(&self) -> Handle<Object> {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().script(),
            FrameSummaryKind::WASM => Handle::<Object>::from_handle(self.wasm_summary().script()),
            FrameSummaryKind::WASM_INLINED => Handle::<Object>::from_handle(self.wasm_inlined_summary().script()),
            FrameSummaryKind::BUILTIN => self.builtin_summary().script(),
        }
    }

    pub unsafe fn source_position(&self) -> i32 {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().source_position(),
            FrameSummaryKind::WASM => self.wasm_summary().source_position(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().source_position(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().source_position(),
        }
    }

    pub unsafe fn source_statement_position(&self) -> i32 {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().source_statement_position(),
            FrameSummaryKind::WASM => self.wasm_summary().source_statement_position(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().source_statement_position(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().source_statement_position(),
        }
    }

    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().native_context(),
            FrameSummaryKind::WASM => self.wasm_summary().native_context(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().native_context(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().native_context(),
        }
    }

    pub unsafe fn create_stack_frame_info(&self) -> DirectHandle<StackFrameInfo> {
        match self.base().kind() {
            FrameSummaryKind::JAVASCRIPT => self.javascript_summary().create_stack_frame_info(),
            FrameSummaryKind::WASM => self.wasm_summary().create_stack_frame_info(),
            FrameSummaryKind::WASM_INLINED => self.wasm_inlined_summary().create_stack_frame_info(),
            FrameSummaryKind::BUILTIN => self.builtin_summary().create_stack_frame_info(),
        }
    }
}

impl OptimizedJSFrame {
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        rt::dcheck!(JavaScriptFrame::is_optimized(self));
        rt::object!(summaries = FrameSummaries::construct());
        // Delegate to JS frame in absence of deoptimization info.
        // TODO(turbofan): Revisit once we support deoptimization across the board.
        let code = <DirectHandle<Code>>::with_object(self.lookup_code(), self.isolate());
        if matches!(code.kind(), CodeKind::BUILTIN) || matches!(code.kind(), CodeKind::FOR_TESTING_JS) {
            CommonFrameWithJSLinkage::summarize(self, ret, allow_allocation);
            return;
        }
        // DCHECK_NE(code->kind(), CodeKind::FOR_TESTING);
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let data = self.get_deoptimization_data(code.deref(), deopt_index.p());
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
            if code.is_maglevved() || !*allow_allocation.to_ref() {
                let mut abstract_code = <DirectHandle<AbstractCode>>::with_object(
                    cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(
                        self.function().shared().get_bytecode_array_isolate(self.isolate()),
                    ),
                    self.isolate(),
                );
                rt::local!(
                    summary = JavaScriptFrameSummary::construct(
                        self.isolate(),
                        self.receiver(),
                        self.function(),
                        abstract_code.deref(),
                        FUNCTION_ENTRY_BYTECODE_OFFSET,
                        self.is_constructor()
                    )
                );
                summaries.frames.push_back_frame_summary(Ptr::to(
                    &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
                ));
                ret.construct_move(summaries);
                return;
            }
            check!(data.base.is_null(), c"data.is_null()");
            fatal!(c"Missing deoptimization information for OptimizedJSFrame::Summarize.");
        }
        // Lightweight walk: iterate frame headers only, resolving just the
        // function and receiver from the live frame via ResolveTaggedValue.
        // This avoids the expensive TranslatedState::Init + Prepare path that
        // would parse every value in every inlined frame.

        let literal_array = data.literal_array();
        // Lightweight walk: resolve function and receiver from live frame headers
        // and build JavaScriptFrameSummary objects directly.
        let mut needs_full_walk = false;
        {
            rt::local!(
                it = DeoptimizationFrameTranslationIterator::construct(
                    data.frame_translation(),
                    data.translation_index(deopt_index).value()
                )
            );
            let mut is_constructor = self.is_constructor();
            let mut remaining = it.enter_begin_opcode().total_frame_count;
            while remaining > 0 {
                let opcode = it.seek_next_frame();
                remaining -= 1;
                if matches!(
                    opcode,
                    TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME | TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME
                ) {
                    is_constructor = true;
                    it.skip_operands(translation_opcode_operand_count(opcode));
                    continue;
                }
                if !is_translation_js_frame_opcode(opcode) {
                    // Wasm-inlined-into-JS frames need the full TranslatedState
                    // machinery to produce WasmFrameSummary entries.
                    if matches!(opcode, TranslationOpcode::WASM_INLINED_INTO_JS_FRAME) {
                        needs_full_walk = true;
                        break;
                    }
                    it.skip_operands(translation_opcode_operand_count(opcode));
                    continue;
                }
                let is_builtin_cont = matches!(
                    opcode,
                    TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
                        | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME
                );
                let bytecode_offset = it.next_operand();
                let sfi_id = it.next_operand();
                let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(literal_array.get(sfi_id));
                // Skip remaining header operands to reach the values.
                it.skip_operands(translation_opcode_operand_count(opcode).wrapping_sub(2));
                // Resolve closure and receiver from the live frame.  The closure is
                // always tagged (LITERAL or TAGGED_STACK_SLOT), but the receiver is
                // just parameter 0 of the (possibly inlined) frame and may be encoded
                // in any representation the optimizer chose (e.g. DOUBLE_STACK_SLOT
                // for an unboxed Float64). Fall back to the full materialization path
                // in that case.
                let function_obj = TranslatedState::try_resolve_tagged_value(it.cast(), self.fp(), literal_array);
                // DCHECK(function_obj.has_value());
                // DCHECK(is_js_function(*function_obj));
                let receiver_obj = TranslatedState::try_resolve_tagged_value(it.cast(), self.fp(), literal_array);
                if !receiver_obj.base.has_value() {
                    needs_full_walk = true;
                    break;
                }
                let abstract_code: Tagged<AbstractCode>;
                let code_offset: i32;
                if is_builtin_cont {
                    code_offset = 0;
                    abstract_code = cast::<AbstractCode, Code, _, Tagged<AbstractCode>>(
                        self.isolate()
                            .builtins()
                            .code(Builtins::GetBuiltinFromBytecodeOffset(BytecodeOffset::new(bytecode_offset))),
                    );
                } else {
                    code_offset = bytecode_offset;
                    abstract_code = cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(
                        sfi.get_bytecode_array_isolate(self.isolate()),
                    );
                }
                rt::local!(
                    summary = JavaScriptFrameSummary::construct(
                        self.isolate(),
                        *receiver_obj.deref_mut_2(),
                        cast::<JSFunction, Object, _, _>(*function_obj.deref_mut_2()),
                        abstract_code,
                        code_offset,
                        is_constructor
                    )
                );
                summaries.frames.push_back_frame_summary(Ptr::to(
                    &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
                ));
                is_constructor = false;
            }
            if !needs_full_walk && is_constructor {
                summaries.m().top_frame_is_construct_call = true;
            }
        }
        if needs_full_walk {
            self.summarize_full(ret, data, deopt_index, allow_allocation);
            return;
        }
        ret.construct_move(summaries);
    }

    /// Full TranslatedState-based walk, used as fallback when the lightweight
    /// path in summarize() encounters frames it cannot handle (e.g.
    /// wasm-inlined-into-JS frames).
    pub unsafe fn summarize_full(
        &self,
        ret: Ptr<FrameSummaries>,
        data: Tagged<DeoptimizationData>,
        deopt_index: i32,
        allow_allocation: AllowAllocation,
    ) {
        ret.construct();
        let _summaries = rt::guard(ret);
        rt::dcheck!(deopt_index != SafepointEntryBase::NO_DEOPT_INDEX);
        rt::dcheck!(!data.base.is_null());
        // Prepare iteration over translation.  We must not materialize values here
        // because we do not deoptimize the function.
        rt::object!(translated = TranslatedState::construct_with_frame(self.p().cast()));
        translated.prepare(self.fp());
        // We create the summary in reverse order because the frames
        // in the deoptimization translation are ordered bottom-to-top.
        let mut is_constructor = self.is_constructor();
        let mut it = translated.begin();
        while it != translated.end() {
            if TranslatedFrame::is_java_script_frame(it.kind()) {
                let shared_info = it.shared_info();
                // The translation commands are ordered and the function is always
                // at the first position, and the receiver is next.
                let translated_values = it.begin();
                // Get the correct function in the optimized frame.
                check!(
                    !translated_values.arrow_mut().is_materialized_object(),
                    c"!translated_values->IsMaterializedObject()"
                );
                let function_obj = translated_values.arrow_mut().get_raw_value();
                check!(is_js_function(function_obj), c"IsJSFunction(function_obj)");
                let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(direct_handle_tagged::<
                    Object,
                    _,
                    Handle<Object>,
                >(
                    function_obj, self.isolate()
                ));
                translated_values.post_inc(0);
                // Get the correct receiver in the optimized frame.
                check!(
                    !translated_values.arrow_mut().is_materialized_object(),
                    c"!translated_values->IsMaterializedObject()"
                );
                // Check get_raw_value() against arguments_marker() first to see whether
                // calling GetValue() allocates.
                let receiver_obj = translated_values.arrow_mut().get_raw_value();
                let receiver: DirectHandle<Object, Handle<Object>> =
                    if receiver_obj.eq(ReadOnlyRoots::from_isolate(self.isolate()).arguments_marker().base.base.base)
                        && !*allow_allocation.to_ref()
                    {
                        // Calling GetValue() would definitely trigger allocation but with
                        // `never_allocate` allocations are not allowed. Simply pick `undefined`
                        // as receiver instead even though it is off. `never_allocate` is
                        // currently only used for OOM stacks, where we don't even emit the
                        // receiver but want to see as many stack frames as possible.
                        DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                            self.isolate().factory().undefined_value(),
                        )
                    } else {
                        DirectHandle::<Object, Handle<Object>>::from_handle(translated_values.arrow_mut().get_value())
                    };
                translated_values.post_inc(0);
                // Determine the underlying code object and the position within it from
                // the translation corresponding to the frame type in question.
                let abstract_code: DirectHandle<AbstractCode>;
                let code_offset: u32;
                if TranslatedFrame::is_java_script_builtin_continuation_frame(it.kind()) {
                    code_offset = 0;
                    abstract_code =
                        <DirectHandle<AbstractCode>>::from_handle(
                            cast::<AbstractCode, Code, _, Handle_2<AbstractCode>>(
                                self.isolate()
                                    .builtins()
                                    .code_handle(Builtins::GetBuiltinFromBytecodeOffset(it.bytecode_offset())),
                            ),
                        );
                } else {
                    rt::dcheck!(matches!(it.kind(), TranslatedFrameKind::UnoptimizedFunction));
                    code_offset = it.bytecode_offset().to_int() as u32;
                    abstract_code = direct_handle_tagged::<AbstractCode, _, Handle_2<AbstractCode>>(
                        shared_info.abstract_code(self.isolate()),
                        self.isolate(),
                    );
                }
                // Append full summary of the encountered JS frame.
                rt::local!(
                    summary = JavaScriptFrameSummary::construct(
                        self.isolate(),
                        receiver.deref_object(),
                        function.deref(),
                        abstract_code.deref(),
                        code_offset as i32,
                        is_constructor
                    )
                );
                ret.frames.push_back_frame_summary(Ptr::to(
                    &mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0,
                ));
                is_constructor = false;
            } else if matches!(it.kind(), TranslatedFrameKind::ConstructCreateStub)
                || matches!(it.kind(), TranslatedFrameKind::ConstructInvokeStub)
            {
                // The next encountered JS frame will be marked as a constructor call.
                rt::dcheck!(!is_constructor);
                is_constructor = true;
            } else if matches!(it.kind(), TranslatedFrameKind::WasmInlinedIntoJS) {
                let shared_info = it.shared_info();
                rt::dcheck!(!matches!(StackFrame::isolate(self).heap_mut().gc_state(), HeapState::MARK_COMPACT));
                let function_data = shared_info.wasm_exported_function_data();
                let instance = Handle_2::with_object(function_data.instance_data(), self.isolate());
                let func_index = function_data.function_index();
                rt::local!(
                    summary = WasmInlinedFrameSummary::construct(
                        self.isolate(),
                        instance,
                        func_index,
                        it.bytecode_offset().to_int()
                    )
                );
                ret.frames.push_back_frame_summary(Ptr::to(
                    &mut rt::scoped(FrameSummary::from_wasm_inlined_frame_summary(*summary)).0,
                ));
            }
            it = it.add(1);
        }
        if is_constructor {
            // If {is_constructor} is true, then we haven't inlined the constructor in
            // the optimized frames and the previous visited frame (top of the inlined
            // frames) is a construct call.
            ret.m().top_frame_is_construct_call = true;
        }
        core::mem::forget(_summaries);
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn lookup_exception_handler_in_table(&self, data: Ptr<i32>, prediction: Ptr<CatchPrediction>) -> i32 {
        // We cannot perform exception prediction on optimized code. Instead, we need
        // to use FrameSummary to find the corresponding code offset in unoptimized
        // code to perform prediction there.
        rt::dcheck!(prediction.is_null());
        let pair { first: code, second: mut pc_offset } = self.lookup_code_and_offset();
        rt::local!(table = HandlerTable::construct(code));
        if table.number_of_return_entries() == 0 {
            return -1;
        }
        rt::dcheck!(data.is_null()); // Data is not used and will not return a value.
        // When the return pc has been replaced by a trampoline there won't be
        // a handler for this trampoline. Thus we need to use the return pc that
        // _used to be on the stack to get the right ExceptionHandler.
        if code_kind_can_deoptimize(code.kind()) {
            if !code.marked_for_deoptimization() {
                // Lazy deoptimize the function in case the handler table entry flags that
                // it wants to be lazily deoptimized on throw. This allows the optimizing
                // compiler to omit catch blocks that were never reached in practice.
                let optimized_exception_handler = table.lookup_return(pc_offset);
                if optimized_exception_handler != HandlerTable::LAZY_DEOPT {
                    return optimized_exception_handler;
                }
                Deoptimizer::deoptimize_function(self.function(), LazyDeoptimizeReason::ExceptionCaught, code);
            }
            // DCHECK(code->marked_for_deoptimization());
            pc_offset = self.find_return_pc_for_trampoline(code, pc_offset);
        }
        table.lookup_return(pc_offset)
    }
}

impl MaglevFrame {
    pub unsafe fn find_return_pc_for_trampoline(&self, code: Tagged<Code>, trampoline_pc: i32) -> i32 {
        // DCHECK_EQ(code->kind(), CodeKind::MAGLEV);
        // DCHECK(code->marked_for_deoptimization());
        rt::local!(safepoints = MaglevSafepointTable::construct_with_isolate(self.isolate(), self.pc(), code));
        safepoints.find_return_pc(trampoline_pc)
    }
}

impl TurbofanJSFrame {
    pub unsafe fn find_return_pc_for_trampoline(&self, code: Tagged<Code>, trampoline_pc: i32) -> i32 {
        // DCHECK_EQ(code->kind(), CodeKind::TURBOFAN_JS);
        // DCHECK(code->marked_for_deoptimization());
        rt::object!(safepoints = SafepointTable::construct_with_isolate(self.isolate(), self.pc(), code));
        safepoints.find_return_pc(trampoline_pc)
    }
}

impl OptimizedJSFrame {
    /// Like get_deoptimization_data, but takes an explicit PC instead of reading
    /// it from the frame.  Can be used without a live frame.
    pub unsafe fn get_deoptimization_data_for_pc(
        isolate: Ptr<Isolate>,
        code: Tagged<Code>,
        pc: usize,
        deopt_index: Ptr<i32>,
    ) -> Tagged<DeoptimizationData> {
        // DCHECK(code->contains(isolate, pc));
        // DCHECK(code_kind_can_deoptimize(code->kind()));
        if code.is_maglevved() {
            rt::local!(table = MaglevSafepointTable::construct_with_isolate(isolate, pc, code));
            let safepoint_entry = table.find_entry(pc);
            if safepoint_entry.has_deoptimization_index() {
                *deopt_index.m() = safepoint_entry.deoptimization_index();
                return code.deoptimization_data();
            }
        } else {
            rt::object!(table = SafepointTable::construct_with_isolate(isolate, pc, code));
            let safepoint_entry = table.find_entry_no_stack_slots(pc);
            if safepoint_entry.has_deoptimization_index() {
                *deopt_index.m() = safepoint_entry.deoptimization_index();
                return code.deoptimization_data();
            }
        }
        *deopt_index.m() = SafepointEntryBase::NO_DEOPT_INDEX;
        Tagged::new()
    }

    pub unsafe fn get_deoptimization_data(
        &self,
        code: Tagged<Code>,
        deopt_index: Ptr<i32>,
    ) -> Tagged<DeoptimizationData> {
        rt::dcheck!(JavaScriptFrame::is_optimized(self));
        let pc = self.maybe_unauthenticated_pc();
        // DCHECK(code->contains(isolate(), pc));
        Self::get_deoptimization_data_for_pc(self.isolate(), code, pc, deopt_index)
    }

    /// Return a list with {SharedFunctionInfo} objects of this frame.
    /// The functions are ordered bottom-to-top (i.e. functions.last()
    /// is the top-most activation)
    pub unsafe fn get_functions(&self, functions: Ptr<VectorSharedFunctionInfoTagged>) {
        // DCHECK(functions->empty());
        rt::dcheck!(JavaScriptFrame::is_optimized(self));
        // Delegate to JS frame in absence of turbofan deoptimization.
        // TODO(turbofan): Revisit once we support deoptimization across the board.
        let code = self.lookup_code();
        if matches!(code.kind(), CodeKind::BUILTIN) {
            JavaScriptFrame::get_functions(self, functions);
            return;
        }
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let data = self.get_deoptimization_data(code, deopt_index.p());
        rt::dcheck!(!data.base.is_null());
        rt::dcheck!(SafepointEntryBase::NO_DEOPT_INDEX != deopt_index);
        let literal_array = data.literal_array();
        rt::local!(
            it = DeoptimizationFrameTranslationIterator::construct(
                data.frame_translation(),
                data.translation_index(deopt_index).value()
            )
        );
        let mut jsframe_count = it.enter_begin_opcode().js_frame_count;
        // We insert the frames in reverse order because the frames
        // in the deoptimization translation are ordered bottom-to-top.
        while jsframe_count != 0 {
            let opcode = it.seek_next_js_frame();
            it.next_operand(); // Skip bailout id.
            jsframe_count = jsframe_count.wrapping_sub(1);
            // The second operand of the frame points to the function.
            let shared = literal_array.get(it.next_operand());
            functions.push_back_move(cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(shared));
            // Skip over remaining operands to advance to the next opcode.
            it.skip_operands(translation_opcode_operand_count(opcode).wrapping_sub(2));
        }
    }

    pub unsafe fn stack_slot_offset_relative_to_fp(slot_index: i32) -> i32 {
        CommonFrameConstants::CALLER_SP_OFFSET
            .wrapping_sub(slot_index.wrapping_add(1).wrapping_mul(SYSTEM_POINTER_SIZE))
    }
}

impl UnoptimizedJSFrame {
    /// Accessors.
    pub unsafe fn position(&self) -> i32 {
        let code = self.get_bytecode_array();
        let code_offset = self.get_bytecode_offset();
        code.source_position(code_offset)
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn lookup_exception_handler_in_table(
        &self,
        context_register: Ptr<i32>,
        prediction: Ptr<CatchPrediction>,
    ) -> i32 {
        rt::local!(table = HandlerTable::construct_from_bytecode_array(self.get_bytecode_array()));
        let handler_index = table.lookup_handler_index_for_range(self.get_bytecode_offset());
        if handler_index != HandlerTable::NO_HANDLER_FOUND {
            let index = handler_index as u32;
            if !context_register.is_null() {
                *context_register.m() = table.get_range_data(index);
            }
            if !prediction.is_null() {
                *prediction.m() = table.get_range_prediction(index);
            }
            table.mark_handler_used(index);
            return table.get_range_handler(index);
        }
        handler_index
    }

    /// Returns the frame's current bytecode array.
    pub unsafe fn get_bytecode_array(&self) -> Tagged<BytecodeArray> {
        let index = UnoptimizedFrameConstants::BYTECODE_ARRAY_EXPRESSION_INDEX;
        rt::dcheck!(
            UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP
                == UnoptimizedFrameConstants::EXPRESSIONS_OFFSET - index * SYSTEM_POINTER_SIZE
        );
        trusted_cast::<BytecodeArray, Object, _, _>(self.get_expression(index))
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
        return register_index < bytecode_array.register_count();
    }
    if bytecode_array.parameter_count() > 0 {
        let max_param_reg = bytecode_register::Register::from_parameter_index(0).index();
        let min_param_reg =
            bytecode_register::Register::from_parameter_index(bytecode_array.parameter_count() as i32 - 1).index();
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
    pub unsafe fn read_interpreter_register(&self, register_index: i32) -> TaggedObject {
        let bytecode_array = self.get_bytecode_array();
        sbxcheck!(
            is_valid_interpreter_register_index(bytecode_array, register_index),
            c"IsValidInterpreterRegisterIndex(bytecode_array, register_index)"
        );
        let index = UnoptimizedFrameConstants::REGISTER_FILE_EXPRESSION_INDEX;
        rt::dcheck!(
            UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
                == UnoptimizedFrameConstants::EXPRESSIONS_OFFSET - index * SYSTEM_POINTER_SIZE
        );
        self.get_expression(index + register_index)
    }

    /// Build a list with summaries for this frame including all inlined frames.
    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        let abstract_code = <DirectHandle<AbstractCode>>::with_object(
            cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(self.get_bytecode_array()),
            self.isolate(),
        );
        rt::local!(
            summary = JavaScriptFrameSummary::construct(
                self.isolate(),
                self.receiver(),
                self.function(),
                abstract_code.deref(),
                self.get_bytecode_offset(),
                self.is_constructor()
            )
        );
        ret.construct_with_summary(Ptr::to(&mut rt::scoped(FrameSummary::from_java_script_frame_summary(*summary)).0));
    }
}

impl InterpretedFrame {
    /// Returns the current offset into the bytecode stream.
    pub unsafe fn get_bytecode_offset(&self) -> i32 {
        let index = InterpreterFrameConstants::BYTECODE_OFFSET_EXPRESSION_INDEX;
        rt::dcheck!(
            InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP
                == UnoptimizedFrameConstants::EXPRESSIONS_OFFSET - index * SYSTEM_POINTER_SIZE
        );
        let raw_offset = Smi::to_int(self.get_expression(index));
        raw_offset.wrapping_sub(BytecodeArray::HEADER_SIZE).wrapping_add(HEAP_OBJECT_TAG)
    }

    /// Updates the current offset into the bytecode stream, mainly used for stack
    /// unwinding to continue execution at a different bytecode offset.
    pub unsafe fn patch_bytecode_offset(&self, new_offset: i32) {
        let index = InterpreterFrameConstants::BYTECODE_OFFSET_EXPRESSION_INDEX;
        rt::dcheck!(
            InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP
                == UnoptimizedFrameConstants::EXPRESSIONS_OFFSET - index * SYSTEM_POINTER_SIZE
        );
        let raw_offset = (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG).wrapping_add(new_offset);
        self.set_expression(index, TaggedObject::from_tagged_impl(Smi::from_int(raw_offset).base));
    }

    /// Updates the frame's BytecodeArray with |bytecode_array|. Used by the
    /// debugger to swap execution onto a BytecodeArray patched with breakpoints.
    pub unsafe fn patch_bytecode_array(&self, bytecode_array: Tagged<BytecodeArray>) {
        let index = UnoptimizedFrameConstants::BYTECODE_ARRAY_EXPRESSION_INDEX;
        rt::dcheck!(
            UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP
                == UnoptimizedFrameConstants::EXPRESSIONS_OFFSET - index * SYSTEM_POINTER_SIZE
        );
        self.set_expression(index, TaggedObject::from_tagged_impl(bytecode_array.base.base));
    }

    /// Returns the original (non-debug) BytecodeArray associated with this frame's
    /// SharedFunctionInfo after verifying that the frame's current BytecodeArray
    /// is consistent with it.
    pub unsafe fn get_original_bytecode_array(&self) -> Tagged<BytecodeArray> {
        let bytecodes = self.function().shared().get_bytecode_arrays(self.isolate());
        let p = bytecodes.active();
        let a = self.get_bytecode_array();
        let _cmp = cmp_eq_impl_5(*p, a);
        rt::check!(_cmp, v8_fatal, c"bytecodes.active == GetBytecodeArray()");
        bytecodes.original().read_unaligned()
    }
}

impl BaselineFrame {
    /// Returns the current offset into the bytecode stream.
    pub unsafe fn get_bytecode_offset(&self) -> i32 {
        let code = self.lookup_code();
        code.get_bytecode_offset_for_baseline_pc(self.pc(), self.get_bytecode_array())
    }

    pub unsafe fn get_pc_for_bytecode_offset(&self, bytecode_offset: i32) -> isize {
        let code = self.lookup_code();
        code.get_baseline_start_pc_for_bytecode_offset(bytecode_offset, self.get_bytecode_array()) as isize
    }

    pub unsafe fn patch_context(&self, value: Tagged<Context>) {
        *memory::<usize>(self.fp().wrapping_add(StandardFrameConstants::CONTEXT_OFFSET as usize)).m() =
            value.base.base.ptr();
    }
}

impl BuiltinFrame {
    pub unsafe fn function(&self) -> Tagged<JSFunction> {
        let offset = BuiltinFrameConstants::FUNCTION_OFFSET;
        cast::<JSFunction, Object, _, _>(TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(offset as usize),
        )))
    }

    pub unsafe fn compute_parameters_count(&self) -> u32 {
        let offset = BuiltinFrameConstants::LENGTH_OFFSET;
        let argc = Smi::to_uint(TaggedObject::with_usize(*memory::<usize>(self.fp().wrapping_add(offset as usize))));
        rt::dcheck!(argc >= kJSArgcReceiverSlots as u32);
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }
}

impl TypedFrame {
    pub unsafe fn compute_caller_state(&self, state: Ptr<StackFrameState>) {
        CommonFrame::compute_caller_state(self, state);
        self.unwind_wasm_return_from_segment(state);
    }

    pub unsafe fn unwind_wasm_return_from_segment(&self, state: Ptr<StackFrameState>) {
        if V8_FLAGS.wasm_growable_stacks.to_value()
            && !self.iterator.wasm_stack().is_null()
            && state.fp != NULL_ADDRESS
            && *state.pc_address != NULL_ADDRESS
        {
            let mut raw_pc = *state.pc_address;
            let trampoline = Builtins::EntryOf(builtin::WasmReturnFromSegment, self.isolate());
            let mut current_fp = self.fp();
            while raw_pc == trampoline {
                let old_fp = self.iterator.wasm_stack().get_parent_segment_old_fp(current_fp);
                let _cmp = cmp_ne_impl_usize(old_fp, 0);
                rt::check!(_cmp, v8_fatal, c"old_fp != 0");
                state.m().pc_address = StackFrame::resolve_return_address_location(Ptr::new(
                    old_fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
                ));
                raw_pc = *state.pc_address;
                current_fp = old_fp;
            }
            if current_fp != self.fp() {
                state.m().sp = current_fp.wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize);
            }
        }
    }
}

impl WasmFrame {
    /// Printing support.
    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        print_index(accumulator, mode, index);
        if self.wasm_code().index() == ANONYMOUS_FUNC_INDEX {
            (*accumulator).add_with_args::<Ptr<rt::c_void>>(
                string_view::of(c"Anonymous wasm wrapper [pc: %p]\n"),
                Ptr::new(self.maybe_unauthenticated_pc() as *mut rt::c_void),
            );
            return;
        }
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        (*accumulator).add(if self.is_wasm_to_js() {
            string_view::of(c"Wasm-to-JS [")
        } else {
            string_view::of(c"Wasm [")
        });
        accumulator.print_name(self.script().name());
        let top_summary: WasmFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(self.p().cast()));
            *t.as_wasm()
        };
        let func_index = top_summary.function_index() as i32;
        let raw_func_name = self.module_object().get_raw_function_name(func_index);
        let max_printed_function_name: i32 = 64;
        rt::local!(func_name, [i8; 65]);
        let func_name_len = max_printed_function_name.min(raw_func_name.length());
        rt::memcpy(func_name.cast::<rt::c_void>(), raw_func_name.begin().cast::<rt::c_void>(), func_name_len as usize);
        *func_name.cast::<i8>().offset(func_name_len as isize).m() = 0;
        let pos = top_summary.source_position();
        let module = self.dyn_trusted_instance_data().module();
        let func_code_offset = module.functions.index(func_index as usize).code.offset() as i32;
        (*accumulator).add_with_args_2::<_, Ptr<i8>, Ptr<rt::c_void>, Ptr<rt::c_void>>(
            string_view::of(c"], function #%u ('%s'), pc=%p (+0x%x), pos=%d (+%d) instance=%p\n"),
            func_index,
            func_name.cast(),
            Ptr::new(self.maybe_unauthenticated_pc() as *mut rt::c_void),
            self.maybe_unauthenticated_pc().wrapping_sub(top_summary.code().instruction_start()) as i32,
            pos,
            pos.wrapping_sub(func_code_offset),
            Ptr::new(self.dyn_trusted_instance_data().ptr() as *mut rt::c_void),
        );
        if !matches!(mode, StackFramePrintMode::OVERVIEW) {
            (*accumulator).add(string_view::of(c"\n"));
        }
    }

    pub unsafe fn wasm_code(&self) -> Ptr<WasmCode> {
        get_wasm_code_manager().lookup_code_isolate(self.isolate(), self.maybe_unauthenticated_pc())
    }

    /// Accessors.
    pub unsafe fn wasm_instance(&self) -> Tagged<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(
            self.dyn_trusted_instance_data().has_instance_object(),
            c"trusted_instance_data()->has_instance_object()"
        );
        self.dyn_trusted_instance_data().instance_object()
    }

    pub unsafe fn trusted_instance_data(&self) -> Tagged<WasmTrustedInstanceData> {
        let trusted_data = TaggedObject::with_usize(*memory::<usize>(
            self.fp().wrapping_add(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize),
        ));
        trusted_cast::<WasmTrustedInstanceData, Object, _, _>(trusted_data)
    }

    pub unsafe fn native_module(&self) -> Ptr<NativeModule> { self.dyn_trusted_instance_data().native_module() }

    pub unsafe fn module_object(&self) -> Tagged<WasmModuleObject> { self.dyn_trusted_instance_data().module_object() }

    pub unsafe fn script(&self) -> Tagged<Script> { self.module_object().script() }

    pub unsafe fn get_innermost_source_position_and_function_index(&self) -> TupleSourcePosition {
        let code = self.wasm_code();
        let offset = self.maybe_unauthenticated_pc().wrapping_sub(code.instruction_start()) as i32;
        let pos = code.get_source_position_before(offset);
        let mut func_index = code.index();
        if pos.is_inlined() {
            func_index = *get_0(Ptr::to(&mut code.get_inlining_position(pos.inlining_id())));
        }
        TupleSourcePosition::new(pos, func_index)
    }

    /// Returns the module-relative byte position in the module of the innermost
    /// inlined frame. This method is handle-free; use FrameSummary for more
    /// comprehensive information.
    pub unsafe fn position(&self) -> i32 {
        let (pos, func_index) = self.get_innermost_source_position_and_function_index().parts();
        get_source_position(self.dyn_trusted_instance_data().module(), func_index as u32, pos.script_offset() as u32)
    }

    /// Returns the function index of the innermost inlined frame.
    /// This method is handle-free; use FrameSummary for more comprehensive
    /// information.
    pub unsafe fn get_innermost_function_index(&self) -> i32 {
        let code = self.wasm_code();
        if !code.is_null() && code.is_liftoff() {
            return code.index();
        }
        *tuple::get_source_position(Ptr::to(&mut self.get_innermost_source_position_and_function_index()))
    }

    pub unsafe fn is_inspectable(&self) -> bool { self.wasm_code().is_inspectable() }

    pub unsafe fn context(&self) -> TaggedObject {
        TaggedObject::from_tagged_impl(self.dyn_trusted_instance_data().native_context().base.base)
    }

    pub unsafe fn summarize(&self, ret: Ptr<FrameSummaries>, allow_allocation: AllowAllocation) {
        ret.construct();
        let _summaries = rt::guard(ret);
        // The {WasmCode*} escapes this scope via the {FrameSummary}, which is fine,
        // since this code object is part of our stack.
        let code = self.wasm_code();
        let offset = self.maybe_unauthenticated_pc().wrapping_sub(code.instruction_start()) as i32;
        let instance_data = Handle_2::with_object(self.dyn_trusted_instance_data(), self.isolate());
        // Push regular non-inlined summary.
        let mut pos = code.get_source_position_before(offset);
        let mut child_was_tail_call = false;
        // Add summaries for each inlined function at the current location.
        while pos.is_inlined() {
            // Use current pc offset as the code offset for inlined functions.
            // This is not fully correct but there isn't a real code offset of a stack
            // frame for an inlined function as the inlined function is not a true
            // function with a defined start and end in the generated code.
            let (func_index, was_tail_call, caller_pos) = code.get_inlining_position(pos.inlining_id()).parts();
            if !child_was_tail_call {
                rt::local!(
                    summary = WasmFrameSummary::construct(
                        self.isolate(),
                        instance_data,
                        code,
                        pos.script_offset(),
                        func_index
                    )
                );
                ret.frames.push_back_frame_summary(Ptr::to(&mut rt::scoped(FrameSummary::new(*summary)).0));
            }
            pos = caller_pos;
            child_was_tail_call = was_tail_call;
        }
        if !child_was_tail_call {
            let func_index = code.index();
            rt::local!(
                summary =
                    WasmFrameSummary::construct(self.isolate(), instance_data, code, pos.script_offset(), func_index)
            );
            ret.frames.push_back_frame_summary(Ptr::to(&mut rt::scoped(FrameSummary::new(*summary)).0));
        }
        // The caller has to be on top.
        reverse(ret.frames.begin_mut(), ret.frames.end_mut());
        core::mem::forget(_summaries);
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn lookup_exception_handler_in_table(&self) -> i32 {
        let code = get_wasm_code_manager().lookup_code_isolate(self.isolate(), self.maybe_unauthenticated_pc());
        if !code.is_anonymous() && code.handler_table_size() > 0 {
            rt::local!(table = HandlerTable::construct_from_wasm_code(code));
            let pc_offset = self.maybe_unauthenticated_pc().wrapping_sub(code.instruction_start()) as i32;
            return table.lookup_return(pc_offset);
        }
        -1
    }
}

impl WasmDebugBreakFrame {
    /// GC support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        rt::dcheck!(CommonFrame::caller_pc(self) != 0);
        let safepoint_entry =
            get_wasm_code_manager().lookup_code_and_safepoint(self.isolate(), self.caller_pc()).second;
        if !safepoint_entry.is_initialized() {
            // Trap handler traps from non-debugging code also enter a WASM_DEBUG_BREAK
            // frame via kWasmTrapHandlerThrowTrap, but do not emit safepoints with
            // callee-saved registers. In that case, there are no tagged registers to
            // iterate. Debugging code, however, must always have an initialized
            // safepoint.
            // DCHECK(!code || !code->for_debugging());
            return;
        }
        let mut tagged_register_indexes = safepoint_entry.tagged_register_indexes();
        while tagged_register_indexes != 0 {
            let reg_code = count_trailing_zeros_u32(tagged_register_indexes) as i32;
            tagged_register_indexes &= !1i32.wrapping_shl(reg_code as u32) as u32;
            let spill_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
                self.fp().wrapping_add(WasmDebugBreakFrameConstants::get_pushed_gp_register_offset(reg_code) as usize),
            ));
            v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), spill_slot);
        }
    }

    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        print_index(accumulator, mode, index);
        (*accumulator).add(string_view::of(c"WasmDebugBreak"));
        if !matches!(mode, StackFramePrintMode::OVERVIEW) {
            (*accumulator).add(string_view::of(c"\n"));
        }
    }
}

impl WasmToJsFrame {
    pub unsafe fn wasm_instance(&self) -> Tagged<WasmInstanceObject> {
        // WasmToJsFrames hold the {WasmImportData} object in the instance slot.
        // Load the instance from there.
        let import_data = trusted_cast::<WasmImportData, Object, _, Tagged<WasmImportData>>(TaggedObject::with_usize(
            *memory::<usize>(self.fp().wrapping_add(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize)),
        ));
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(
            import_data.importing_instance_data().has_instance_object(),
            c"import_data->importing_instance_data()->has_instance_object()"
        );
        import_data.importing_instance_data().instance_object()
    }

    pub unsafe fn trusted_instance_data(&self) -> Tagged<WasmTrustedInstanceData> {
        self.wasm_instance().trusted_data(IsolateForSandbox::from_isolate(self.isolate()))
    }
}

impl JsToWasmFrame {
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {}
}

impl WasmJspiFrame {
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        //  See JsToWasmFrame layout.
        //  We cannot DCHECK that the pc matches the expected builtin code here,
        //  because the return address is on a different stack.
        // The [fp + BuiltinFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET] on the stack is a
        // value indicating how many values should be scanned from the top.
        let scan_count =
            *memory::<isize>(self.fp().wrapping_add(WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET as usize));
        let spill_slot_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
        let spill_slot_limit = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.sp().wrapping_add(scan_count.wrapping_mul(SYSTEM_POINTER_SIZE as isize) as usize),
        ));
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), spill_slot_base, spill_slot_limit);
        // Also visit fixed spill slots that contain references.
        let instance_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.fp().wrapping_add(WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET as usize),
        ));
        v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), instance_slot);
        let result_array_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.fp().wrapping_add(WasmJspiFrameConstants::RESULT_ARRAY_OFFSET as usize),
        ));
        v.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), result_array_slot);
    }
}

impl WasmStackEntryFrame {
    pub unsafe fn wasm_code(&self) -> Ptr<WasmCode> {
        get_wasm_stack_entry_wrapper_cache().lookup(self.maybe_unauthenticated_pc())
    }
}

impl WasmJspiFrame {
    pub unsafe fn get_state_for_jump_buffer(jmpbuf: Ptr<JumpBuffer>, state: Ptr<StackFrameState>) {
        rt::dcheck!(jmpbuf.fp != NULL_ADDRESS);
        ExitFrame::fill_state(jmpbuf.fp, jmpbuf.sp, state);
        state.m().pc_address = jmpbuf.pc.p();
        state.m().is_stack_exit_frame = true;
        rt::dcheck!(*state.pc_address != NULL_ADDRESS);
    }
}

impl WasmLiftoffSetupFrame {
    pub unsafe fn get_declared_function_index(&self) -> i32 {
        let func_index = TaggedObject::with_usize(*memory::<usize>(
            self.sp().wrapping_add(WasmLiftoffSetupFrameConstants::DECLARED_FUNCTION_INDEX_OFFSET as usize),
        ));
        Smi::to_int(func_index)
    }

    pub unsafe fn get_native_module(&self) -> Ptr<NativeModule> {
        *memory::<Ptr<NativeModule>>(self.sp() + WasmLiftoffSetupFrameConstants::NATIVE_MODULE_OFFSET as usize)
    }

    pub unsafe fn wasm_instance_data_slot(&self) -> FullObjectSlot {
        FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.sp().wrapping_add(WasmLiftoffSetupFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize),
        ))
    }

    pub unsafe fn calling_pc(&self) -> usize {
        StackFrame::read_pc(Ptr::new(
            self.fp().wrapping_add(WasmLiftoffSetupFrameConstants::CALLING_PC_OFFSET as usize) as *mut usize,
        ))
    }

    pub unsafe fn compute_caller_state(&self, state: Ptr<StackFrameState>) {
        TypedFrame::compute_caller_state(self, state);
        // Unlike {calling_pc}, which only runs at safepoints, this can run on a
        // profiler tick: the setup builtin sets the frame marker a few instructions
        // before it signs and spills the calling PC, so the slot can still be
        // unsigned here. Don't authenticate it; {callee_pc} is only a lookup key,
        // never a branch target.
        state.m().callee_pc = StackFrame::unauthenticated_pc_with_pc_address(Ptr::new(
            self.fp().wrapping_add(WasmLiftoffSetupFrameConstants::CALLING_PC_OFFSET as usize) as *mut usize,
        ));
    }

    /// Garbage collection support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        let spilled_instance_slot = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.fp().wrapping_add(WasmLiftoffSetupFrameConstants::INSTANCE_SPILL_OFFSET as usize),
        ));
        v.dyn_visit_root_pointer(Root::StackRoots, c"spilled wasm instance".p(), spilled_instance_slot);
        v.dyn_visit_root_pointer(Root::StackRoots, c"wasm instance data".p(), self.wasm_instance_data_slot());
        let native_module = self.get_native_module();
        let func_index =
            self.get_declared_function_index().wrapping_add(native_module.module().num_imported_functions as i32);
        // Scan the spill slots of the parameter registers. Parameters in WebAssembly
        // get reordered such that first all value parameters get put into registers.
        // If there are more registers than value parameters, the remaining registers
        // are used for reference parameters. Therefore we can determine which
        // registers get used for which parameters by counting the number of value
        // parameters and the number of reference parameters.
        let mut num_int_params: i32 = 0;
        let mut num_ref_params: i32 = 0;
        let sig = native_module.module().functions.index(func_index as usize).sig;
        let range = sig.parameters();
        for param in rt::values(range.begin(), range.end()) {
            if WASM_I32.eq(param) {
                num_int_params = num_int_params.wrapping_add(1);
            } else if WASM_I64.eq(param) {
                num_int_params = num_int_params.wrapping_add(if SYSTEM_POINTER_SIZE == 8 { 1 } else { 2 });
            } else if param.is_ref() {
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
            let spill_slot = FullObjectSlot::with_ptr(self.fp().wrapping_add(
                *PARAMETER_SPILLS_OFFSET.p().cast::<i32>().offset(num_int_params_in_registers.wrapping_add(i) as isize)
                    as usize,
            ));
            visit_wasm_parameter_slot(v, spill_slot);
        }
        // Next we scan the slots of stack parameters.
        let wasm_code = get_wasm_code_manager().lookup_code_isolate(self.isolate(), self.calling_pc());
        let first_tagged_stack_slot = wasm_code.first_tagged_parameter_slot() as u32;
        let num_tagged_stack_slots = wasm_code.num_tagged_parameter_slots() as u32;
        // Visit tagged parameters that have been passed to the function of this
        // frame. Conceptionally these parameters belong to the parent frame.
        // However, the exact count is only known by this frame (in the presence of
        // tail calls, this information cannot be derived from the call site).
        if num_tagged_stack_slots > 0 {
            let tagged_parameter_base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.caller_sp()));
            tagged_parameter_base.add_assign::<{ SLOT_DATA_SIZE_USIZE }>(first_tagged_stack_slot);
            let tagged_parameter_limit = tagged_parameter_base.add(num_tagged_stack_slots);
            visit_wasm_parameter_slots(v, tagged_parameter_base, tagged_parameter_limit);
        }
    }
}

pub unsafe fn print_function_source(accumulator: Ptr<StringStream>, shared: Tagged<SharedFunctionInfo>) {
    if V8_FLAGS.max_stack_trace_source_length.to_value() != 0 {
        rt::object!(os = ostringstream::construct());
        print_str(
            print_source_code_of(
                print_str(os.cast(), c"--------- s o u r c e   c o d e ---------\n".p()),
                Ptr::to(&mut SourceCodeOf::new(shared, V8_FLAGS.max_stack_trace_source_length.to_value())),
            ),
            c"\n-----------------------------------------\n".p(),
        );
        rt::object!(string, t = os.str());
        (*accumulator).add(string_view::from_value(t.c_str()));
    }
}

impl JavaScriptFrame {
    /// Printing support.
    pub unsafe fn print(
        &self,
        accumulator: Ptr<StringStream>,
        mode: StackFramePrintMode,
        index: i32,
        allow_allocation: AllowAllocation,
    ) {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(self.function().shared(), self.isolate());
        if *allow_allocation.to_ref() {
            SharedFunctionInfo::ensure_source_positions_available(self.isolate(), shared);
        }
        let no_gc = DisallowGarbageCollection::new();
        let receiver = self.receiver();
        let function = self.function();
        accumulator.print_security_token_if_changed(self.isolate(), function);
        print_index(accumulator, mode, index);
        self.print_frame_kind(accumulator);
        if self.is_constructor() {
            (*accumulator).add(string_view::of(c"new "));
        }
        accumulator.print_function(self.isolate(), function, receiver);
        (*accumulator).add_with_args_string_view_tagged::<_, JSFunction>(string_view::of(c" [%p]"), function);
        // Get scope information for nicer output, if possible. If code is nullptr, or
        // doesn't contain scope info, scope_info will return 0 for the number of
        // parameters, stack local variables, context local variables, stack slots,
        // or context slots.
        let scope_info = shared.scope_info();
        let script_obj = TaggedObject::from_tagged_impl(shared.script().base);
        if is_script(script_obj) {
            let script = cast::<Script, Object, _, Tagged<Script>>(script_obj);
            (*accumulator).add(string_view::of(c" ["));
            accumulator.print_name(script.name());
            if self.is_interpreted() {
                let iframe = InterpretedFrame::cast(self.p().cast());
                let bytecodes = iframe.get_bytecode_array();
                let offset = iframe.get_bytecode_offset();
                let source_pos = bytecodes.source_position(offset);
                let line = script.get_line_number(source_pos).wrapping_add(1);
                (*accumulator).add_with_args_void_i32(
                    string_view::of(c":%d] [bytecode=%p offset=%d]"),
                    line,
                    Ptr::new(bytecodes.base.base.ptr() as *mut rt::c_void),
                    offset,
                );
            } else {
                let function_start_pos = shared.start_position();
                let line = script.get_line_number(function_start_pos).wrapping_add(1);
                (*accumulator).add_with_args_void_string_view(
                    string_view::of(c":~%d] [pc=%p]"),
                    line,
                    Ptr::new(self.maybe_unauthenticated_pc() as *mut rt::c_void),
                );
            }
        }
        (*accumulator).add_with_args_string_view_tagged(string_view::of(c"(this=%o"), receiver);
        // Print the parameters.
        let parameters_count = self.dyn_compute_parameters_count();
        for i in 0..parameters_count {
            (*accumulator).add(string_view::of(c","));
            (*accumulator).add_with_args_string_view_tagged(string_view::of(c"%o"), self.get_parameter(i as i32));
        }
        (*accumulator).add(string_view::of(c")"));
        if matches!(mode, StackFramePrintMode::OVERVIEW) {
            (*accumulator).add(string_view::of(c"\n"));
            return;
        }
        if self.is_optimized() {
            (*accumulator).add(string_view::of(c" {\n// optimized frame\n"));
            print_function_source(accumulator, shared.deref());
            (*accumulator).add(string_view::of(c"}\n"));
            return;
        }
        (*accumulator).add(string_view::of(c" {\n"));
        // Compute the number of locals and expression stack elements.
        let heap_locals_count = scope_info.context_local_count();
        let expressions_count = self.compute_expressions_count();
        // Try to get hold of the context of this frame.
        let mut context = <Tagged<Context>>::new();
        if is_context(self.context()) {
            context = cast::<Context, Object, _, Tagged<Context>>(self.context());
            while context.is_with_context() {
                context = context.previous();
                rt::dcheck!(!context.base.is_null());
            }
        }
        // Print heap-allocated local variables.
        if heap_locals_count > 0 {
            (*accumulator).add(string_view::of(c"  // heap-allocated locals\n"));
        }
        let range = ScopeInfo::iterate_local_names_tagged(scope_info, no_gc);
        let begin = range.begin();
        let end = range.end();
        while ne(begin, end) {
            let it = begin.deref();
            (*accumulator).add(string_view::of(c"  var "));
            accumulator.print_name(TaggedObject::from_tagged_impl(it.name().base.base));
            (*accumulator).add(string_view::of(c" = "));
            if !context.base.is_null() {
                let slot_index = (ContextField::MIN_CONTEXT_SLOTS as i32).wrapping_add(it.index());
                if slot_index < context.length() {
                    (*accumulator).add_with_args_string_view_tagged(
                        string_view::of(c"%o"),
                        context.get(slot_index, RELAXED_LOAD),
                    );
                } else {
                    (*accumulator).add(string_view::of(c"// warning: missing context slot - inconsistent frame?"));
                }
            } else {
                (*accumulator).add(string_view::of(c"// warning: no context found - inconsistent frame?"));
            }
            (*accumulator).add(string_view::of(c"\n"));
            begin.inc();
        }
        // Print the expression stack.
        if 0 < expressions_count {
            (*accumulator).add(string_view::of(c"  // expression stack (top to bottom)\n"));
        }
        let mut i = expressions_count.wrapping_sub(1);
        while i >= 0 {
            (*accumulator).add_with_args_tagged(string_view::of(c"  [%02d] : %o\n"), i, self.get_expression(i));
            i -= 1;
        }
        print_function_source(accumulator, shared.deref());
        (*accumulator).add(string_view::of(c"}\n\n"));
    }
}

impl EntryFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        self.iterate_pc(v, self.constant_pool_address(), self.gc_safe_lookup_code());
    }
}

impl CommonFrame {
    /// Iterate over expression stack including stack handlers, locals,
    /// and parts of the fixed part including context and code fields.
    pub unsafe fn iterate_expressions(&self, v: Ptr<RootVisitor>) {
        let last_object_offset = StandardFrameConstants::LAST_OBJECT_OFFSET;
        let marker =
            *memory::<isize>(self.fp().wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize));
        let base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
        let limit =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp().wrapping_add(last_object_offset as usize)).add(1));
        check!(StackFrame::is_type_marker(marker as usize), c"StackFrame::IsTypeMarker(marker)");
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), base, limit);
    }
}

impl JavaScriptFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // The frame contains the actual argument count (intptr) that should not be
        // visited.
        let argc = FullObjectSlot::with_ptr_ptr(memory::<usize>(
            self.fp().wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize),
        ));
        let last_object_offset = StandardFrameConstants::LAST_OBJECT_OFFSET;
        let base = FullObjectSlot::with_ptr_ptr(memory::<usize>(self.sp()));
        let limit =
            FullObjectSlot::with_ptr_ptr(memory::<usize>(self.fp().wrapping_add(last_object_offset as usize)).add(1));
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), base, argc);
        v.visit_root_pointers(Root::StackRoots, Ptr::null(), argc.add(1), limit);
        self.iterate_pc(v, self.constant_pool_address(), self.gc_safe_lookup_code());
    }
}

impl InternalFrame {
    /// Garbage collection support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        let code = self.gc_safe_lookup_code();
        self.iterate_pc(v, self.constant_pool_address(), code);
        // Internal frames typically do not receive any arguments, hence their stack
        // only contains tagged pointers.
        // We are misusing the has_tagged_outgoing_params flag here to tell us whether
        // the full stack frame contains only tagged pointers or only raw values.
        // This is used for the WasmCompileLazy builtin, where we actually pass
        // untagged arguments and also store untagged values on the stack.
        if code.has_tagged_outgoing_params() {
            self.iterate_expressions(v);
        }
    }
}

// -------------------------------------------------------------------------

/// Predictably converts PC to uint32 by calculating offset of the PC in
/// from the embedded builtins start or from respective MemoryChunk.
pub unsafe fn pc_address_for_hashing(isolate: Ptr<Isolate>, address: usize) -> u32 {
    let mut hashable_address: u32 = 0;
    if OffHeapInstructionStream::try_get_address_for_hashing(isolate, address, hashable_address.p()) {
        return hashable_address;
    }
    object_address_for_hashing(address)
}

impl InnerPointerToCodeCache {
    pub unsafe fn get_cache_entry(&self, inner_pointer: usize) -> Ptr<InnerPointerToCodeCacheEntry> {
        rt::dcheck!(is_power_of_two_i32(Self::INNER_POINTER_TO_CODE_CACHE_SIZE));
        let hash = hash32(pc_address_for_hashing(self.isolate, inner_pointer));
        let index = hash & (Self::INNER_POINTER_TO_CODE_CACHE_SIZE - 1) as u32;
        let entry = self.cache(index as i32);
        if entry.inner_pointer == inner_pointer {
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
            // DCHECK_EQ(entry->code, isolate->heap()->gc_safe_find_code_for_inner_pointer(inner_pointer));
        } else {
            self.m().is_empty = false;
            // Because this code may be interrupted by a profiling signal that
            // also queries the cache, we cannot update inner_pointer before the code
            // has been set. Otherwise, we risk trying to use a cache entry before
            // the code has been computed.
            entry.code.assign_value(self.isolate.heap_mut().gc_safe_find_code_for_inner_pointer(inner_pointer));
            entry.reset_safepoint();
            entry.m().inner_pointer = inner_pointer;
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
        &self,
        parameters_count_with_receiver: i32,
        translation_height: i32,
        is_topmost: bool,
        pad_arguments: bool,
        frame_info_kind: FrameInfoKind,
    ) {
        let locals_count = translation_height;
        self.m().register_stack_slot_count = UnoptimizedFrameConstants::register_stack_slot_count(locals_count) as u32;
        let maybe_additional_slots: i32 = if is_topmost || matches!(frame_info_kind, FrameInfoKind::Conservative) {
            THE_ACCUMULATOR + TOP_OF_STACK_PADDING
        } else {
            0
        };
        self.m().frame_size_in_bytes_without_fixed = self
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
        self.m().frame_size_in_bytes = self.frame_size_in_bytes_without_fixed.wrapping_add(fixed_frame_size as u32);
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
    pub unsafe fn construct(&self, translation_height: i32, is_topmost: bool, frame_info_kind: FrameInfoKind) {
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
        self.m().frame_size_in_bytes_without_fixed = adjusted_height.wrapping_mul(SYSTEM_POINTER_SIZE) as u32;
        self.m().frame_size_in_bytes =
            self.frame_size_in_bytes_without_fixed.wrapping_add(ConstructFrameConstants::FIXED_FRAME_SIZE as u32);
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
    pub unsafe fn construct(&self, is_topmost: bool) {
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
        self.m().frame_size_in_bytes_without_fixed = adjusted_height.wrapping_mul(SYSTEM_POINTER_SIZE) as u32;
        self.m().frame_size_in_bytes =
            self.frame_size_in_bytes_without_fixed.wrapping_add(FastConstructFrameConstants::FIXED_FRAME_SIZE as u32);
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
        &self,
        translation_height: i32,
        continuation_descriptor: Ptr<CallInterfaceDescriptor>,
        register_config: Ptr<RegisterConfiguration>,
        is_topmost: bool,
        deopt_kind: DeoptimizeKind,
        continuation_mode: BuiltinContinuationMode,
        frame_info_kind: FrameInfoKind,
    ) {
        let is_conservative = matches!(frame_info_kind, FrameInfoKind::Conservative);
        // Note: This is according to the Translation's notion of 'parameters' which
        // differs to that of the SharedFunctionInfo, e.g. by including the receiver.
        let parameters_count = translation_height;
        self.m().frame_has_result_stack_slot = !is_topmost || matches!(deopt_kind, DeoptimizeKind::Lazy);
        let result_slot_count: i32 = if self.frame_has_result_stack_slot || is_conservative { 1 } else { 0 };
        let exception_slot_count: i32 =
            if builtin_continuation_mode_is_with_catch(continuation_mode) || is_conservative { 1 } else { 0 };
        let allocatable_register_count = register_config.num_allocatable_general_registers();
        let padding_slot_count = BuiltinContinuationFrameConstants::padding_slot_count(allocatable_register_count);
        let register_parameter_count = continuation_descriptor.get_register_parameter_count();
        self.m().translated_stack_parameter_count = parameters_count.wrapping_sub(register_parameter_count) as u32;
        self.m().stack_parameter_count = self
            .translated_stack_parameter_count
            .wrapping_add(result_slot_count as u32)
            .wrapping_add(exception_slot_count as u32);
        let stack_param_pad_count = argument_padding_slots(self.stack_parameter_count as i32);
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
        self.m().frame_size_in_bytes = (SYSTEM_POINTER_SIZE as u32)
            .wrapping_mul(
                self.stack_parameter_count
                    .wrapping_add(stack_param_pad_count as u32)
                    .wrapping_add(allocatable_register_count as u32)
                    .wrapping_add(padding_slot_count as u32)
                    .wrapping_add(push_result_count as u32),
            )
            .wrapping_add(BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE as u32);
        self.m().frame_size_in_bytes_above_fp = SYSTEM_POINTER_SIZE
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/frames.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
