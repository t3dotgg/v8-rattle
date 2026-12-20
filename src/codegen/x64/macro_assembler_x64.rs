// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/macro-assembler-x64.cc, src/codegen/x64/macro-assembler-x64.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_INDEX_SHIFT, EXTERNAL_POINTER_PAYLOAD_MASK,
    EXTERNAL_POINTER_SHIFTED_TAG_MASK, EXTERNAL_POINTER_TABLE_ENTRY_SIZE, EXTERNAL_POINTER_TAG_SHIFT, HEAP_OBJECT_TAG,
    Internals, NULL_TRUSTED_POINTER_HANDLE, SANDBOXED_POINTER_SHIFT, SMI_SHIFT_SIZE, SMI_TAG, SMI_TAG_MASK,
    SMI_TAG_SIZE, SMI_VALUE_SIZE, TRUSTED_POINTER_HANDLE_SHIFT, TRUSTED_POINTER_TABLE_ENTRY_SIZE,
    smi_values_are32_bits,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{OptionalMoveBaseU32Pair, optional, optional_2};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_106_VALUE, SOURCE_LOCATION_IMPL_393_VALUE, SOURCE_LOCATION_IMPL_447_VALUE,
    SOURCE_LOCATION_IMPL_804_VALUE, SOURCE_LOCATION_IMPL_824_VALUE, source_location,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::lib::utility::pair;
use crate::lib::variant::{UnionZone, __traits, variant_2};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BitField, BitFieldUnion};
use crate::src::base::bits::{count_leading_zeros64, count_trailing_zeros, count_trailing_zeros64};
use crate::src::base::bounds::is_in_range_root_index;
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::iterator::reversed_ref;
use crate::src::base::logging::{check, cmp_eq_impl_11, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{CodeObjectRequired, JSDispatchHandle};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerBuffer, AssemblerOptions, BuiltinCallJumpMode, SlotDescriptor,
};
use crate::src::codegen::bailout_reason::{AbortReason, get_abort_reason};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{TrustedPointerWriteBarrierDescriptor, WriteBarrierDescriptor};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler::{
    ArgumentAdaptionMode, ComparisonMode, FrameScope, InvokeType, JumpMode, ReadOnlyCheck, SetIsolateDataSlots,
    SmiCheck,
};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register::should_pad_arguments;
use crate::src::codegen::reglist::ALLOCATABLE_DOUBLE_REGISTERS;
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseIterator, RegListBaseReverseIterator};
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    Addsd, Addss, Movd, STACK_SAVED_SAVED_FP_SIZE, SharedMacroAssembler, SharedMacroAssemblerBase, Vaddsd, Vaddss,
    Vmovd,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Immediate64, MaskingType, OpMask, Operand, ScaleFactor, negate_condition,
    use_apx_setzucc, use_avx10_1,
};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, C_ARG_REGS, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER, JAVA_SCRIPT_CALL_CODE_START_REGISTER,
    JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, JAVA_SCRIPT_CALL_TARGET_REGISTER,
    JS_FUNCTION_REGISTER, NO_REG, PTR_COMPR_CAGE_BASE_REGISTER, R11, R12, R15, R8, R9, RAX, RBP, RBX, RCX, RDI, RDX,
    REGISTER_PASSED_ARGUMENTS, ROOT_REGISTER, RSI, RSP, Register, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER, TaggedRegister,
    WASM_IMPLICIT_ARG_REGISTER, XMMRegister, YMMRegister,
};
use crate::src::codegen::x64::reglist_x64::CALLER_SAVED;
use crate::src::common::globals::{
    ArgvMode, BITS_PER_BYTE, BITS_PER_BYTE_LOG2, BITS_PER_SYSTEM_POINTER, BYTE_SIZE, CLEARED_WEAK_HEAP_OBJECT_LOWER32,
    CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, CallJumpMode, DOUBLE_SIZE, DeoptimizeKind, INT64_SIZE,
    JS_DISPATCH_HANDLE_SHIFT, JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2, NOT_INTERCEPTED_SENTINEL, PC_ON_STACK_SIZE,
    SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, SaveFPRegsMode, StubCallMode, TAGGED_SIZE, TAGGED_SIZE_LOG2,
    WEAK_HEAP_OBJECT_MASK, WasmCodePointer, ZAP_VALUE,
};
use crate::src::copies::base::bits::{
    count_leading_zeros_u32, count_leading_zeros_usize, count_population_u32, count_population_usize,
    count_trailing_zeros_u32,
};
use crate::src::copies::base::logging::{cmp_eq_impl_xmm_register, cmp_eq_impl_ymm_register};
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants};
use crate::src::execution::frames::{StackFrame, StackFrameType, StackHandlerConstants};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_constants::MemoryChunkConstants;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::logging::counters::StatsCounter;
use crate::src::maglev::x64::maglev_assembler_x64::Push;
use crate::src::numbers::conversions::{
    FP32_MAX_FP16_REPRESENTABLE, FP32_MIN_FP16_ZERO_REPRESENTABLE, FP32_SUBNORMAL_THRESHOLD_OF_FP16,
    FP32_WITHOUT_SIGN_MASK, double_to_smi_integer,
};
use crate::src::objects::casting::cast;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    InstanceType, unique_map_of_instance_type, unique_map_range_of_instance_type_range,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::InterpreterData;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::{FunctionId, Runtime, RuntimeFunction};
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::sandbox::trusted_pointer_tag::{
    ALL_TRUSTED_POINTER_TAGS, CODE_TRUSTED_POINTER_TAG, TRUSTED_POINTER_TABLE_TAG_SHIFT, TrustedPointerTag,
    compute_untagging_mask_for_fast_trusted_pointer_tag, is_fast_trusted_pointer_tag_range,
};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::utils::{FeedbackSlot, is_int32, is_uint16, is_uint32_isize};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTable;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::is_shared_external_pointer_type, include::v8_internal::smi_values_are31_bits,
    src::base::bits::is_power_of_two_i32, src::codegen::register::are_aliased, src::common::globals::FP_ON_STACK_SIZE,
    src::common::globals::INT32_SIZE, src::copies::base::macros::is_aligned_i32_i32,
    src::deoptimizer::x64::deoptimizer_x64::EAGER_DEOPT_EXIT_SIZE,
    src::deoptimizer::x64::deoptimizer_x64::LAZY_DEOPT_EXIT_SIZE, src::roots::roots::RootsTable,
    src::utils::utils::is_int8,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiIndex {
    pub reg: Register,
    pub scale: ScaleFactor,
}

impl SmiIndex {
    #[inline]
    pub unsafe fn new(index_register: Register, scale: ScaleFactor) -> Self { Self { reg: index_register, scale } }
}

/// TODO(victorgomes): Move definition to macro-assembler.h, once all other
/// platforms are updated.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackLimitKind {
    InterruptStackLimit,
    RealStackLimit,
}

/// Convenient class to access arguments below the stack pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackArgumentsAccessor {
    pub argc: Register,
}

impl StackArgumentsAccessor {
    /// argc = the number of arguments not including the receiver.
    #[inline]
    // DCHECK_NE(argc, no_reg);
    pub unsafe fn new(argc: Register) -> Self { Self { argc } }

    /// Argument 0 is the receiver (despite argc not including the receiver).
    #[inline]
    pub unsafe fn index(this: *const Self, index: i32) -> Operand { Self::get_argument_operand(this, index) }

    #[inline]
    pub unsafe fn get_receiver_operand(this: *const Self) -> Operand { Self::get_argument_operand(this, 0) }
}

/// When generating a TSAN-aware load, we sometimes pass the register of the base
/// object of the load, if the object is shared. If the register holds the
/// compressed object value, we must decompress it before passing it to the
/// runtime function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedBaseTsanArgument {
    pub reg: Register,
    pub must_decompress_reg: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssembler {
    pub base: SharedMacroAssembler,
}

impl MacroAssembler {
    #[inline]
    pub unsafe fn construct_zone_zone(
        this: *mut Self,
        p1: variant_2<__traits<*mut Zone, *mut AccountingAllocator>, UnionZone>,
        p2: AssemblerOptions,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_2(this as *mut SharedMacroAssembler, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = rt::table!(MACRO_ASSEMBLER_VTABLE);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: *mut Isolate,
        p2: CodeObjectRequired,
        p3: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct(this as *mut SharedMacroAssembler, p1, p2, p3);
        *(this as *mut *const rt::Table) = rt::table!(MACRO_ASSEMBLER_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_zone(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_2<__traits<*mut Zone, *mut AccountingAllocator>, UnionZone>,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_2(this as *mut SharedMacroAssembler, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = rt::table!(MACRO_ASSEMBLER_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_zone_assembler_options(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_2<__traits<*mut Zone, *mut AccountingAllocator>, UnionZone>,
        p3: AssemblerOptions,
        p4: CodeObjectRequired,
        p5: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_zone(this as *mut SharedMacroAssembler, p1, p2, p3, p4, p5);
        *(this as *mut *const rt::Table) = rt::table!(MACRO_ASSEMBLER_VTABLE);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_assembler_options(
        this: *mut Self,
        p1: *mut Isolate,
        p2: *const AssemblerOptions,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_2(this as *mut SharedMacroAssembler, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = rt::table!(MACRO_ASSEMBLER_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedMacroAssembler::destroy(this as *mut SharedMacroAssembler); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PushArrayOrder {
    Normal,
    Reverse,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsolateRootLocation {
    InScratchRegister,
    InRootRegister,
}

impl MacroAssembler {
    #[inline]
    pub unsafe fn push_return_address_from(this: *mut Self, src: Register) {
        Assembler::pushq(this as *mut Assembler, src);
    }

    #[inline]
    pub unsafe fn pop_return_address_to(this: *mut Self, dst: Register) {
        Assembler::popq(this as *mut Assembler, dst);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, index: TaggedTaggedIndex) {
        Self::push_immediate(this, Immediate::new(index.base.ptr() as i32));
    }

    #[inline]
    pub unsafe fn cmp_tagged(this: *mut Self, src1: Register, src2: Register) {
        Assembler::cmp_tagged(this as *mut Assembler, src1, src2);
    }

    #[inline]
    pub unsafe fn jump_if(this: *mut Self, cond: Condition, a: Register, b: i32, dest: *mut Label) {
        Assembler::cmpl(this as *mut Assembler, a, Immediate::new(b));
        Assembler::j(this as *mut Assembler, cond, dest, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn jump_if_equal(this: *mut Self, a: Register, b: i32, dest: *mut Label) {
        Self::jump_if(this, Condition::Equal, a, b, dest);
    }

    #[inline]
    pub unsafe fn jump_if_less_than(this: *mut Self, a: Register, b: i32, dest: *mut Label) {
        Self::jump_if(this, Condition::Less, a, b, dest);
    }

    #[inline]
    pub unsafe fn jump_if_unsigned_less_than(this: *mut Self, a: Register, b: i32, dest: *mut Label) {
        Self::jump_if(this, Condition::Below, a, b, dest);
    }

    #[inline]
    pub unsafe fn move_(this: *mut Self, dst: Register, x: isize) {
        if x == 0 {
            Assembler::xorl_register(this as *mut Assembler, dst, dst);
            // The following shorter sequence for uint8 causes performance
            // regressions:
            // xorl(dst, dst); movb(dst, Immediate(static_cast<uint32_t>(x)));
        } else if is_uint32_isize(x) {
            Assembler::movl(this as *mut Assembler, dst, Immediate::new(x as i32));
        } else if is_int32(x) {
            // "movq reg64, imm32" is sign extending.
            Assembler::movq_immediate_register(this as *mut Assembler, dst, Immediate::new(x as i32));
        } else {
            Assembler::movq(this as *mut Assembler, dst, Immediate64::new(x));
        }
    }

    #[inline]
    pub unsafe fn move_operand(this: *mut Self, dst: Operand, source: TaggedSmi) {
        let constant = Self::get_smi_constant(this, source);
        Assembler::movq_register(this as *mut Assembler, dst, constant);
    }

    #[inline]
    pub unsafe fn move_tagged_index(this: *mut Self, dst: Register, source: TaggedTaggedIndex) {
        Self::move_(this, dst, source.base.ptr() as isize);
    }

    #[inline]
    pub unsafe fn move_xmm_register(this: *mut Self, dst: XMMRegister, src: f32) {
        Self::move_xmm_register_u32(this, dst, bit_cast::<u32, _>(&raw const src));
    }

    #[inline]
    pub unsafe fn move_xmm_register_f64(this: *mut Self, dst: XMMRegister, src: f64) {
        Self::move_xmm_register_usize(this, dst, bit_cast::<usize, _>(&raw const src));
    }

    /// Loads a pointer into a register with a relocation mode.
    #[inline]
    pub unsafe fn move_usize(this: *mut Self, dst: Register, ptr: usize, rmode: RelocInfoMode) {
        // This method must not be used with heap object references. The stored
        // address is not GC safe. Use the handle version instead.
        rt::dcheck!(matches!(rmode, RelocInfoMode::NO_INFO) || rmode as i32 > RelocInfoMode::LAST_GCED_ENUM as i32);
        Assembler::movq(this as *mut Assembler, dst, Immediate64::new_usize(ptr, rmode));
    }

    #[inline]
    pub unsafe fn as_mem_operand(this: *mut Self, id: IsolateFieldId) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase));
        rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::get_offset(id)));
        *v
    }

    #[inline]
    pub unsafe fn external_reference_as_operand(this: *mut Self, id: IsolateFieldId) -> Operand {
        Self::external_reference_as_operand_external_reference(this, ExternalReference::create(id), NO_REG)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, reg: Register) { Assembler::call_register(this as *mut Assembler, reg); }

    #[inline]
    pub unsafe fn call_label(this: *mut Self, target: *mut Label) { Assembler::call(this as *mut Assembler, target); }

    /// Calls Abort(msg) if the condition cc is not satisfied.
    /// Use --debug_code to enable.
    #[inline]
    pub unsafe fn assert(this: *mut Self, cc: Condition, reason: AbortReason) {}

    /// Abort execution if a 64 bit register containing a 32 bit payload does not
    /// have zeros in the top 32 bits, enabled via --debug-code.
    #[inline]
    pub unsafe fn assert_zero_extended(this: *mut Self, reg: Register) {}

    #[inline]
    pub unsafe fn canonicalize_nan(this: *mut Self, reg: XMMRegister) {
        Self::canonicalize_nan_with_src(this, reg, reg);
    }

    #[inline]
    pub unsafe fn allocate_stack_space(this: *mut Self, bytes: Register) {
        Assembler::subq_ps_register_register(this as *mut Assembler, RSP, bytes);
    }

    #[inline]
    pub unsafe fn allocate_stack_space_i32(this: *mut Self, bytes: i32) {
        rt::dcheck!(bytes >= 0);
        if bytes == 0 {
            return;
        }
        Assembler::subq_ps_immediate(this as *mut Assembler, RSP, Immediate::new(bytes));
    }

    #[inline]
    pub unsafe fn initialize_root_register(this: *mut Self) {
        let isolate_root =
            ExternalReference::isolate_root(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase));
        Self::move_external_reference(this, ROOT_REGISTER, isolate_root);
        Self::load_root_relative(this, PTR_COMPR_CAGE_BASE_REGISTER, IsolateData::cage_base_offset());
    }

    /// Define an exception handler and bind a label.
    #[inline]
    pub unsafe fn bind_exception_handler(this: *mut Self, label: *mut Label) { Self::bind_jump_target(this, label); }

    /// Bind a jump target and mark it as a valid code entry.
    #[inline]
    pub unsafe fn bind_jump_target(this: *mut Self, label: *mut Label) {
        Assembler::bind(this as *mut Assembler, label);
        Self::code_entry(this);
    }

    /// Load a code pointer field.
    /// These are special versions of trusted pointers that, when the sandbox is
    /// enabled, reference code objects through the trusted pointer table.
    #[inline]
    pub unsafe fn load_code_pointer_field(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        scratch: Register,
    ) {
        Self::load_trusted_pointer_field(
            this,
            destination,
            field_operand,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            scratch,
        );
    }

    /// Compare the object in a register to a value and jump if they are equal.
    #[inline]
    pub unsafe fn jump_if_root(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_equal: *mut Label,
        if_equal_distance: LabelDistance,
    ) {
        Self::compare_root_register(this, with, index, ComparisonMode::Default);
        Assembler::j(this as *mut Assembler, Condition::Equal, if_equal, if_equal_distance);
    }

    /// Compare the object in a register to a value and jump if they are not equal.
    #[inline]
    pub unsafe fn jump_if_not_root(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_not_equal: *mut Label,
        if_not_equal_distance: LabelDistance,
    ) {
        Self::compare_root_register(this, with, index, ComparisonMode::Default);
        Assembler::j(this as *mut Assembler, Condition::NotEqual, if_not_equal, if_not_equal_distance);
    }

    #[inline]
    pub unsafe fn jump_if_js_any_is_primitive(
        this: *mut Self,
        heap_object: Register,
        scratch: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Self::jump_if_js_any_is_not_primitive(
            this,
            heap_object,
            scratch,
            target,
            distance,
            Condition::UNSIGNED_LESS_THAN,
        );
    }

    #[inline]
    pub unsafe fn decode_field<const N: i32, const M: i32>(this: *mut Self, reg: Register) {
        if N != 0 {
            Assembler::shrq_register(this as *mut Assembler, reg, Immediate::new(N));
        }
        Assembler::andq_register_immediate(this as *mut Assembler, reg, Immediate::new(M));
    }
}

pub const DECODE_FIELD_SHIFT_U32: i32 = BIT_FIELD_SHIFT_0;

pub const DECODE_FIELD_SHIFT_I32: i32 = BIT_FIELD_SHIFT_0;

pub const DECODE_FIELD_SHIFT_U32_BIT_FIELD_UNION: i32 = BitFieldUnion::SHIFT;

pub const DECODE_FIELD_SHIFT_ELEMENTS_KIND: i32 = BIT_FIELD_SHIFT_2;

pub const DECODE_FIELD_MASK_U32_BIT_FIELD_UNION: i32 = BitFieldUnion::MASK >> BitFieldUnion::SHIFT;

pub const DECODE_FIELD_MASK_ELEMENTS_KIND: i32 =
    BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as i32 >> BIT_FIELD_SHIFT_2;

pub const DECODE_FIELD_MASK_U32: i32 = BitField::<u32, 0, 3, u8>::MASK_U32 as i32 >> BIT_FIELD_SHIFT_0;

pub const DECODE_FIELD_MASK_I32: i32 = (<BitField<i32, 0, 10>>::MASK_I32 >> BIT_FIELD_SHIFT_0) as i32;

impl MacroAssembler {
    // ---------------------------------------------------------------------------
    // Support functions.

    /// Load the global proxy from the current context.
    #[inline]
    pub unsafe fn load_global_proxy(this: *mut Self, dst: Register) {
        Self::load_native_context_slot(this, dst, ContextField::GLOBAL_PROXY_INDEX as i32);
    }

    /// Convenience function: Same as above, but takes the fid instead.
    #[inline]
    pub unsafe fn call_runtime(this: *mut Self, fid: FunctionId) {
        let function = Runtime::function_for_id(fid);
        Self::call_runtime_runtime_function(this, function, (*function).nargs as i32);
    }

    /// Convenience function: Same as above, but takes the fid instead.
    #[inline]
    pub unsafe fn call_runtime_with_num_arguments(this: *mut Self, fid: FunctionId, num_arguments: i32) {
        Self::call_runtime_runtime_function(this, Runtime::function_for_id(fid), num_arguments);
    }

    pub const SMI_SHIFT: i32 = SMI_TAG_SIZE + SMI_SHIFT_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerVtable {
    pub destroy: unsafe fn(*mut MacroAssembler),
    pub delete: unsafe fn(*mut MacroAssembler),
    pub aborted_code_generation: unsafe fn(*mut MacroAssembler),
    pub patch_in_heap_number_request: unsafe fn(*mut MacroAssembler, usize, usize),
    pub load_from_constants_table: unsafe fn(*mut MacroAssembler, u8, i32),
    pub load_root_register_offset: unsafe fn(*mut MacroAssembler, u8, isize),
    pub load_root_relative: unsafe fn(*mut MacroAssembler, u8, i32),
    pub store_root_relative: unsafe fn(*mut MacroAssembler, i32, u8),
    pub load_root: unsafe fn(*mut MacroAssembler, u8, u16),
}

impl rt::Destroy for MacroAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MacroAssembler) { MacroAssembler::destroy(this) }
}

pub static MACRO_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MacroAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerVtable {
        destroy: MacroAssembler::destroy,
        delete: |p0| unsafe {
            MacroAssembler::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        aborted_code_generation: |p0| unsafe { AssemblerBase::aborted_code_generation(p0 as *mut AssemblerBase) },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            Assembler::patch_in_heap_number_request(p0 as *mut Assembler, p1, rt::same_bytes(p2))
        },
        load_from_constants_table: |p0, p1, p2| unsafe {
            MacroAssembler::load_from_constants_table(p0, rt::same_bytes(p1), p2)
        },
        load_root_register_offset: |p0, p1, p2| unsafe {
            MacroAssembler::load_root_register_offset(p0, rt::same_bytes(p1), p2)
        },
        load_root_relative: |p0, p1, p2| unsafe { MacroAssembler::load_root_relative(p0, rt::same_bytes(p1), p2) },
        store_root_relative: |p0, p1, p2| unsafe { MacroAssembler::store_root_relative(p0, p1, rt::same_bytes(p2)) },
        load_root: |p0, p1, p2| unsafe { MacroAssembler::load_root(p0, rt::same_bytes(p1), RootIndex::from_raw(p2)) },
    },
},));

rt::forward!(MacroAssembler as Push<TaggedTaggedIndex>: push(this: *mut Self, index: TaggedTaggedIndex) = Self::push);

// -----------------------------------------------------------------------------
// Static helper functions.

/// Generate an Operand for loading a field from an object.
#[inline]
pub unsafe fn field_operand(object: Register, offset: i32) -> Operand {
    rt::local!(v = Operand::construct(object, offset.wrapping_sub(HEAP_OBJECT_TAG)));
    *v
}

/// For compatibility with platform-independent code.
#[inline]
pub unsafe fn field_mem_operand(object: Register, offset: i32) -> Operand {
    rt::local!(v = Operand::construct(object, offset.wrapping_sub(HEAP_OBJECT_TAG)));
    *v
}

/// Generate an Operand for loading a field from an object. Object pointer is a
/// compressed pointer when pointer compression is enabled.
#[inline]
pub unsafe fn field_operand_tagged_register(mut object: TaggedRegister, offset: i32) -> Operand {
    rt::local!(
        v = Operand::construct_with_index(
            PTR_COMPR_CAGE_BASE_REGISTER,
            TaggedRegister::reg(&raw mut object),
            ScaleFactor::Times1,
            offset.wrapping_sub(HEAP_OBJECT_TAG)
        )
    );
    *v
}

/// Generate an Operand for loading an indexed field from an object.
#[inline]
pub unsafe fn field_operand_register(object: Register, index: Register, scale: ScaleFactor, offset: i32) -> Operand {
    rt::local!(v = Operand::construct_with_index(object, index, scale, offset.wrapping_sub(HEAP_OBJECT_TAG)));
    *v
}

/// Provides access to exit frame stack space (not GC-ed).
#[inline]
pub unsafe fn exit_frame_stack_slot_operand(offset: i32) -> Operand {
    rt::local!(v = Operand::construct(RSP, offset));
    *v
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveCycleState {
    /// Whether a move in the cycle needs the scratch or double scratch register.
    pub pending_scratch_register_use: bool,
    pub pending_double_scratch_register_use: bool,
}

impl MoveCycleState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { pending_scratch_register_use: false, pending_double_scratch_register_use: false }
    }
}

impl StackArgumentsAccessor {
    // Satisfy cpplint check, but don't include platform-specific header. It is
    // included recursively via macro-assembler.h.

    pub unsafe fn get_argument_operand(this: *const Self, index: i32) -> Operand {
        rt::dcheck!(index >= 0);
        // arg[0] = rsp + PC_ON_STACK_SIZE;
        // arg[i] = arg[0] + i * SYSTEM_POINTER_SIZE;
        rt::local!(v = Operand::construct(RSP, PC_ON_STACK_SIZE.wrapping_add(index.wrapping_mul(SYSTEM_POINTER_SIZE))));
        *v
    }
}

impl MacroAssembler {
    // Control-flow integrity:

    /// Define a function entrypoint which will emit a landing pad instruction if
    /// required by the build config.
    pub unsafe fn code_entry(this: *mut Self) { Assembler::endbr64(this as *mut Assembler); }

    /// Define an exception handler.
    pub unsafe fn exception_handler(this: *mut Self) {
        Self::code_entry(this);
        // Exception handlers are always invoked in sandboxed execution mode.
        Self::assert_in_sandboxed_execution_mode(this);
        // In case we're currently assembling the code of an unsandboxed builtin
        // (e.g. run_microtasks), we now need to exit sandboxed execution mode.
        if matches!(
            MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase),
            CodeSandboxingMode::Unsandboxed
        ) {
            Self::exit_sandbox(this);
        }
    }

    /// Loads and stores the value of an external reference.
    /// Special case code for load and store to take advantage of
    /// load_rax/store_rax if possible/necessary.
    /// For other operations, just use:
    ///   Operand operand = external_reference_as_operand(extref);
    ///   operation(operand, ..);
    pub unsafe fn load(this: *mut Self, destination: Register, source: ExternalReference) {
        if (*(this as *mut MacroAssemblerBase)).root_array_available
            && (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access
        {
            let delta = MacroAssemblerBase::root_register_offset_for_external_reference(
                MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                &raw const source,
            );
            if is_int32(delta) {
                Assembler::movq_operand(this as *mut Assembler, destination, {
                    rt::local!(v = Operand::construct(ROOT_REGISTER, delta as i32));
                    *v
                });
                return;
            }
        }
        // Safe code.
        if destination.base.eq(RAX.base)
            && !(*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            Assembler::load_rax(this as *mut Assembler, source);
        } else {
            Assembler::movq_operand(
                this as *mut Assembler,
                destination,
                Self::external_reference_as_operand_external_reference(this, source, SCRATCH_REGISTER),
            );
        }
    }

    pub unsafe fn store(this: *mut Self, destination: ExternalReference, source: Register) {
        if (*(this as *mut MacroAssemblerBase)).root_array_available
            && (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access
        {
            let delta = MacroAssemblerBase::root_register_offset_for_external_reference(
                MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                &raw const destination,
            );
            if is_int32(delta) {
                Assembler::movq_register(
                    this as *mut Assembler,
                    {
                        rt::local!(v = Operand::construct(ROOT_REGISTER, delta as i32));
                        *v
                    },
                    source,
                );
                return;
            }
        }
        // Safe code.
        if source.base.eq(RAX.base) && !(*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            Assembler::store_rax(this as *mut Assembler, destination);
        } else {
            Assembler::movq_register(
                this as *mut Assembler,
                Self::external_reference_as_operand_external_reference(this, destination, SCRATCH_REGISTER),
                source,
            );
        }
    }

    pub unsafe fn load_from_constants_table(this: *mut Self, destination: Register, constant_index: i32) {
        rt::dcheck!(RootsTable::is_immortal_immovable(RootIndex::BuiltinsConstantsTable));
        Self::load_root(this, destination, RootIndex::BuiltinsConstantsTable);
        Self::load_tagged_field(
            this,
            destination,
            field_operand(destination, <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(constant_index)),
        );
    }

    pub unsafe fn load_root_register_offset(this: *mut Self, destination: Register, offset: isize) {
        rt::dcheck!(is_int32(offset));
        if offset == 0 {
            Self::move_register(this, destination, ROOT_REGISTER);
        } else {
            Assembler::leaq(this as *mut Assembler, destination, {
                rt::local!(v = Operand::construct(ROOT_REGISTER, offset as i32));
                *v
            });
        }
    }

    pub unsafe fn load_root_relative(this: *mut Self, destination: Register, offset: i32) {
        Assembler::movq_operand(this as *mut Assembler, destination, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, offset));
            *v
        });
    }

    pub unsafe fn store_root_relative(this: *mut Self, offset: i32, value: Register) {
        Assembler::movq_register(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(ROOT_REGISTER, offset));
                *v
            },
            value,
        );
    }

    /// Loads the address of the external reference into the destination
    /// register.
    pub unsafe fn load_address(this: *mut Self, destination: Register, source: ExternalReference) {
        if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
            if source.is_isolate_field_id() {
                Assembler::leaq(this as *mut Assembler, destination, {
                    rt::local!(
                        v = Operand::construct(
                            ROOT_REGISTER,
                            ExternalReference::offset_from_root_register(&raw const source)
                        )
                    );
                    *v
                });
                return;
            }
            if (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access {
                let delta = MacroAssemblerBase::root_register_offset_for_external_reference(
                    MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                    &raw const source,
                );
                if is_int32(delta) {
                    Assembler::leaq(this as *mut Assembler, destination, {
                        rt::local!(v = Operand::construct(ROOT_REGISTER, delta as i32));
                        *v
                    });
                    return;
                }
            } else if (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code {
                MacroAssemblerBase::indirect_load_external_reference(
                    this as *mut MacroAssemblerBase,
                    destination,
                    source,
                );
                return;
            }
        }
        Self::move_external_reference(this, destination, source);
    }

    /// Operand pointing to an external reference.
    /// May emit code to set up the scratch register. The operand is
    /// only guaranteed to be correct as long as the scratch register
    /// isn't changed.
    /// If the operand is used more than once, use a scratch register
    /// that is guaranteed not to be clobbered.
    pub unsafe fn external_reference_as_operand_external_reference(
        this: *mut Self,
        reference: ExternalReference,
        scratch: Register,
    ) -> Operand {
        if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
            if reference.is_isolate_field_id() {
                return {
                    rt::local!(
                        v = Operand::construct(
                            ROOT_REGISTER,
                            ExternalReference::offset_from_root_register(&raw const reference)
                        )
                    );
                    *v
                };
            }
            if (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access {
                let delta = MacroAssemblerBase::root_register_offset_for_external_reference(
                    MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                    &raw const reference,
                );
                if is_int32(delta) {
                    return {
                        rt::local!(v = Operand::construct(ROOT_REGISTER, delta as i32));
                        *v
                    };
                }
            }
            if (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code {
                if MacroAssemblerBase::is_addressable_through_root_register(
                    MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                    &raw const reference,
                ) {
                    // Some external references can be efficiently loaded as an offset from
                    // ROOT_REGISTER.
                    let offset = MacroAssemblerBase::root_register_offset_for_external_reference(
                        MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                        &raw const reference,
                    );
                    check!(is_int32(offset), c"is_int32(offset)");
                    return {
                        rt::local!(v = Operand::construct(ROOT_REGISTER, offset as i32));
                        *v
                    };
                } else {
                    // Otherwise, do a memory load from the external reference table.
                    Assembler::movq_operand(this as *mut Assembler, scratch, {
                        rt::local!(
                            v = Operand::construct(
                                ROOT_REGISTER,
                                MacroAssemblerBase::root_register_offset_for_external_reference_table_entry(
                                    MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                                    &raw const reference
                                )
                            )
                        );
                        *v
                    });
                    return {
                        rt::local!(v = Operand::construct(scratch, 0));
                        *v
                    };
                }
            }
        }
        Self::move_external_reference(this, scratch, reference);
        {
            rt::local!(v = Operand::construct(scratch, 0));
            *v
        }
    }

    /// Pushes the address of the external reference onto the stack.
    pub unsafe fn push_address(this: *mut Self, source: ExternalReference, scratch: Register) {
        Self::load_address(this, scratch, source);
        Self::push_register(this, scratch);
    }

    /// Operations on roots in the root-array.
    pub unsafe fn root_as_operand(this: *mut Self, index: RootIndex) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase));
        rt::local!(
            v = Operand::construct(ROOT_REGISTER, MacroAssemblerBase::root_register_offset_for_root_index(index))
        );
        *v
    }

    pub unsafe fn load_tagged_root(this: *mut Self, destination: Register, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Assembler::mov_tagged(
                this as *mut Assembler,
                destination,
                Immediate::new(MacroAssemblerBase::read_only_root_ptr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
        Assembler::movq_operand(this as *mut Assembler, destination, Self::root_as_operand(this, index));
    }

    pub unsafe fn store_tagged_root(this: *mut Self, destination: Operand, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Self::store_tagged_field(
                this,
                destination,
                Immediate::new(MacroAssemblerBase::read_only_root_ptr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        Self::load_tagged_root(this, SCRATCH_REGISTER, index);
        Self::store_tagged_field_register(this, destination, SCRATCH_REGISTER);
    }

    pub unsafe fn load_root(this: *mut Self, destination: Register, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Self::decompress_tagged_u32(
                this,
                destination,
                MacroAssemblerBase::read_only_root_ptr(this as *mut MacroAssemblerBase, index),
            );
            return;
        }
        rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
        Assembler::movq_operand(this as *mut Assembler, destination, Self::root_as_operand(this, index));
    }

    /// Operations on roots in the root-array.
    /// Load a root value where the index (or part of it) is variable.
    /// The variable_offset register is added to the fixed_offset value
    /// to get the index into the root-array.
    pub unsafe fn push_root(this: *mut Self, index: RootIndex) {
        rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
        Self::push_operand(this, Self::root_as_operand(this, index));
    }

    pub unsafe fn compare_root_register(this: *mut Self, with: Register, index: RootIndex, mode: ComparisonMode) {
        if matches!(mode, ComparisonMode::FullPointer)
            || !is_in_range_root_index(
                index,
                RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT,
                RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT,
            )
        {
            // Some smi roots contain system pointer size values like stack limits.
            Assembler::cmpq_register_operand(this as *mut Assembler, with, Self::root_as_operand(this, index));
            return;
        }
        Self::compare_tagged_root(this, with, index);
    }

    pub unsafe fn compare_tagged_root(this: *mut Self, with: Register, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Assembler::cmp_tagged(
                this as *mut Assembler,
                with,
                Immediate::new(MacroAssemblerBase::read_only_root_ptr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
        // Some smi roots contain system pointer size values like stack limits.
        rt::dcheck!(is_in_range_root_index(
            index,
            RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT,
            RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT
        ));
        Assembler::cmp_tagged(this as *mut Assembler, with, Self::root_as_operand(this, index));
    }

    pub unsafe fn compare_root(this: *mut Self, with: Operand, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Assembler::cmp_tagged(
                this as *mut Assembler,
                with,
                Immediate::new(MacroAssemblerBase::read_only_root_ptr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
        rt::dcheck!(!Operand::address_uses_register(&raw const with, SCRATCH_REGISTER));
        if is_in_range_root_index(
            index,
            RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT,
            RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT,
        ) {
            Assembler::mov_tagged(this as *mut Assembler, SCRATCH_REGISTER, Self::root_as_operand(this, index));
            Assembler::cmp_tagged(this as *mut Assembler, with, SCRATCH_REGISTER);
        } else {
            // Some smi roots contain system pointer size values like stack limits.
            Assembler::movq_operand(this as *mut Assembler, SCRATCH_REGISTER, Self::root_as_operand(this, index));
            Assembler::cmpq(this as *mut Assembler, with, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn load_compressed_map(this: *mut Self, destination: Register, object: Register) {
        {
            rt::check!(true, v8_fatal, c"COMPRESS_POINTERS_BOOL");
        }
        Assembler::mov_tagged(
            this as *mut Assembler,
            destination,
            field_operand(object, offset_of!(HeapObject, map) as i32),
        );
    }

    pub unsafe fn load_map(this: *mut Self, destination: Register, object: Register) {
        Self::load_tagged_field(this, destination, field_operand(object, offset_of!(HeapObject, map) as i32));
    }

    pub unsafe fn load_feedback_cell(this: *mut Self, dst: Register, closure: Register) {
        Self::load_tagged_field(this, dst, field_operand(closure, offset_of!(JSFunction, feedback_cell) as i32));
    }

    pub unsafe fn load_feedback_vector_from_cell(
        this: *mut Self,
        dst: Register,
        feedback_cell: Register,
        scratch: Register,
        fbv_undef: *mut Label,
        distance: LabelDistance,
    ) {
        let mut done = Label::new();
        Self::load_tagged_field(this, dst, field_operand(feedback_cell, offset_of!(FeedbackCell, value) as i32));
        // Check if feedback vector is valid.
        Self::is_object_type(this, dst, instance_types::FEEDBACK_VECTOR_TYPE, scratch);
        Assembler::j(this as *mut Assembler, Condition::Equal, &raw mut done, LabelDistance::Near);
        // Not valid, load undefined.
        Self::load_root(this, dst, RootIndex::UndefinedValue);
        Assembler::jmp(this as *mut Assembler, fbv_undef, distance);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    pub unsafe fn load_feedback_vector(
        this: *mut Self,
        dst: Register,
        closure: Register,
        fbv_undef: *mut Label,
        distance: LabelDistance,
    ) {
        Self::load_feedback_cell(this, dst, closure);
        Self::load_feedback_vector_from_cell(this, dst, dst, RCX, fbv_undef, distance);
    }

    pub unsafe fn load_interpreter_data_bytecode_array(
        this: *mut Self,
        destination: Register,
        interpreter_data: Register,
    ) {
        Self::load_protected_pointer_field(
            this,
            destination,
            field_operand(interpreter_data, offset_of!(InterpreterData, bytecode_array) as i32),
        );
    }

    pub unsafe fn load_interpreter_data_interpreter_trampoline(
        this: *mut Self,
        destination: Register,
        interpreter_data: Register,
    ) {
        Self::load_protected_pointer_field(
            this,
            destination,
            field_operand(interpreter_data, offset_of!(InterpreterData, interpreter_trampoline) as i32),
        );
    }

    // ---------------------------------------------------------------------------
    // Pointer compression support

    /// Loads a field containing any tagged value and decompresses it if necessary.
    pub unsafe fn load_tagged_field(this: *mut Self, destination: Register, field_operand: Operand) {
        Self::decompress_tagged(this, destination, field_operand);
    }

    /// Loads a field containing any tagged value but does not decompress it when
    /// pointer compression is enabled.
    pub unsafe fn load_tagged_field_tagged_register(
        this: *mut Self,
        mut destination: TaggedRegister,
        field_operand: Operand,
    ) {
        Self::load_tagged_field_without_decompressing(this, TaggedRegister::reg(&raw mut destination), field_operand);
    }

    pub unsafe fn load_tagged_field_without_decompressing(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
    ) {
        Assembler::mov_tagged(this as *mut Assembler, destination, field_operand);
    }

    /// Loads a field containing a Smi and decompresses it if pointer compression
    /// is enabled.
    pub unsafe fn load_tagged_signed_field(this: *mut Self, destination: Register, field_operand: Operand) {
        Self::decompress_tagged_signed(this, destination, field_operand);
    }

    /// Loads a field containing any tagged value, decompresses it if necessary and
    /// pushes the full pointer to the stack. When pointer compression is enabled,
    /// uses |scratch| to decompress the value.
    pub unsafe fn push_tagged_field(this: *mut Self, field_operand: Operand, scratch: Register) {
        rt::dcheck!(!Operand::address_uses_register(&raw const field_operand, scratch));
        Self::decompress_tagged(this, scratch, field_operand);
        Self::push_register(this, scratch);
    }

    /// Loads a field containing smi value and untags it.
    pub unsafe fn smi_untag_field(this: *mut Self, dst: Register, src: Operand) {
        Self::smi_untag_with_src_operand(this, dst, src);
    }

    pub unsafe fn smi_untag_field_unsigned(this: *mut Self, dst: Register, src: Operand) {
        Self::smi_untag_unsigned_with_src(this, dst, src);
    }

    /// Compresses tagged value if necessary and stores it to given on-heap
    /// location.
    pub unsafe fn store_tagged_field(this: *mut Self, dst_field_operand: Operand, value: Immediate) {
        Assembler::movl(this as *mut Assembler, dst_field_operand, value);
    }

    pub unsafe fn store_tagged_field_register(this: *mut Self, dst_field_operand: Operand, value: Register) {
        Assembler::movl(this as *mut Assembler, dst_field_operand, value);
    }

    pub unsafe fn store_tagged_signed_field(this: *mut Self, dst_field_operand: Operand, value: TaggedSmi) {
        if smi_values_are32_bits() {
            Self::move_smi(this, SCRATCH_REGISTER, value);
            Assembler::movq_register(this as *mut Assembler, dst_field_operand, SCRATCH_REGISTER);
        } else {
            Self::store_tagged_field(this, dst_field_operand, Immediate::from_smi(value));
        }
    }

    pub unsafe fn atomic_store_tagged_field(this: *mut Self, dst_field_operand: Operand, value: Register) {
        Assembler::movl(this as *mut Assembler, SCRATCH_REGISTER, value);
        Assembler::xchgl(this as *mut Assembler, SCRATCH_REGISTER, dst_field_operand);
    }

    /// The following macros work even when pointer compression is not enabled.
    pub unsafe fn decompress_tagged_signed(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movl(this as *mut Assembler, destination, field_operand);
    }

    pub unsafe fn decompress_tagged(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movl(this as *mut Assembler, destination, field_operand);
        Assembler::orq_register_register(this as *mut Assembler, destination, PTR_COMPR_CAGE_BASE_REGISTER);
    }

    pub unsafe fn decompress_tagged_register(this: *mut Self, destination: Register, source: Register) {
        Assembler::movl(this as *mut Assembler, destination, source);
        Assembler::orq_register_register(this as *mut Assembler, destination, PTR_COMPR_CAGE_BASE_REGISTER);
    }

    pub unsafe fn decompress_tagged_u32(this: *mut Self, destination: Register, immediate: u32) {
        Assembler::leaq(this as *mut Assembler, destination, {
            rt::local!(v = Operand::construct(PTR_COMPR_CAGE_BASE_REGISTER, immediate as i32));
            *v
        });
    }

    pub unsafe fn decompress_protected(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movl(this as *mut Assembler, destination, field_operand);
        rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
        Assembler::orq_register_operand(this as *mut Assembler, destination, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::trusted_cage_base_offset()));
            *v
        });
    }

    /// Notify the garbage collector that we wrote a pointer into an object.
    /// |object| is the object being stored into, |value| is the object being
    /// stored.  value and scratch registers are clobbered by the operation.
    /// The offset is the offset from the start of the object, not the offset from
    /// the tagged HeapObject pointer.  For use with field_operand(reg, off).
    pub unsafe fn record_write_field(
        this: *mut Self,
        object: Register,
        offset: i32,
        value: Register,
        slot_address: Register,
        save_fp: SaveFPRegsMode,
        smi_check: SmiCheck,
        ro_check: ReadOnlyCheck,
        slot: SlotDescriptor,
    ) {
        rt::dcheck!(!are_aliased(object, value, slot_address));
        // First, check if a write barrier is even needed. The tests below
        // catch stores of Smis and read-only objects.
        let mut done = Label::new();
        if matches!(ro_check, ReadOnlyCheck::Inline) {
            Self::maybe_jump_if_read_only_or_small_smi(this, value, &raw mut done);
        }
        // Skip barrier if writing a smi.
        if matches!(smi_check, SmiCheck::Inline) {
            Self::jump_if_smi(this, value, &raw mut done, LabelDistance::Far);
        }
        // Although the object register is tagged, the offset is relative to the start
        // of the object, so the offset must be a multiple of TAGGED_SIZE.
        rt::dcheck!(is_aligned_i32_i32(offset, TAGGED_SIZE));
        Assembler::leaq(this as *mut Assembler, slot_address, field_operand(object, offset));
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            let mut ok = Label::new();
            Assembler::testb_immediate(this as *mut Assembler, slot_address, Immediate::new(TAGGED_SIZE - 1));
            Assembler::j(this as *mut Assembler, Condition::ZERO, &raw mut ok, LabelDistance::Near);
            Assembler::int3(this as *mut Assembler);
            Assembler::bind(this as *mut Assembler, &raw mut ok);
        }
        Self::record_write(this, object, slot_address, value, save_fp, SmiCheck::Omit, ReadOnlyCheck::Omit, slot);
        Assembler::bind(this as *mut Assembler, &raw mut done);
        // Clobber clobbered input registers when running with the debug-code flag
        // turned on to provoke errors.
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            Self::move_usize(this, value, ZAP_VALUE, RelocInfoMode::NO_INFO);
            Self::move_usize(this, slot_address, ZAP_VALUE, RelocInfoMode::NO_INFO);
        }
    }

    // ---------------------------------------------------------------------------
    // V8 Sandbox support

    /// Enter/exit sandboxed execution mode for the current thread.
    ///
    /// When in sandboxed mode, and if hardware sandboxing support is active,
    /// out-of-sandbox memory cannot be written to (but can be read from). See
    /// SandboxHardwareSupport for more details.
    pub unsafe fn enter_sandbox(this: *mut Self) {}

    pub unsafe fn exit_sandbox(this: *mut Self) {}

    pub unsafe fn assert_in_sandboxed_execution_mode(this: *mut Self) {}

    /// Helper functions for temporarily switching sandboxed execution mode if the
    /// current code runs in the a different sandboxing mode than the call target.
    ///
    /// These are mostly useful inside shared routines that are used for both
    /// sandboxed- and unsandboxed code. Examples include call_builtin and
    /// call_c_function which may both need to temporarily switch out of sandboxed
    /// execution mode.
    /// switch_sandboxing_mode_before_call_if_needed will return the old sandboxing mode
    /// which must then be passed into switch_sandboxing_mode_after_call_if_needed.
    /// These function will also change the global sandboxing_mode(). As such,
    /// there must not be any control-flow transfers in between the two function
    /// calls.
    ///
    /// TODO(428152530): In the future, we might want to replace this mechanism
    /// and instead use dedicated trampolines that perform the mode switching.
    pub unsafe fn switch_sandboxing_mode_to(this: *mut Self, mode: CodeSandboxingMode) {
        match mode {
            CodeSandboxingMode::Sandboxed => {
                Self::enter_sandbox(this);
            }
            CodeSandboxingMode::Unsandboxed => {
                Self::exit_sandbox(this);
            }
        }
    }

    pub unsafe fn switch_sandboxing_mode_before_call_if_needed(
        this: *mut Self,
        target_sandboxing_mode: CodeSandboxingMode,
    ) -> CodeSandboxingMode {
        let previous_sandboxing_mode = MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase);
        if MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase) != target_sandboxing_mode {
            Self::switch_sandboxing_mode_to(this, target_sandboxing_mode);
            (*(this as *mut MacroAssemblerBase)).sandboxing_mode = target_sandboxing_mode;
        }
        previous_sandboxing_mode
    }

    pub unsafe fn switch_sandboxing_mode_after_call_if_needed(
        this: *mut Self,
        previous_sandboxing_mode: CodeSandboxingMode,
    ) {
        if MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase) != previous_sandboxing_mode {
            Self::switch_sandboxing_mode_to(this, previous_sandboxing_mode);
            (*(this as *mut MacroAssemblerBase)).sandboxing_mode = previous_sandboxing_mode;
        }
    }

    /// Transform a sandboxed_pointer from/to its encoded form, which is used when
    /// the pointer is stored on the heap and ensures that the pointer will always
    /// point into the sandbox.
    pub unsafe fn encode_sandboxed_pointer(this: *mut Self, value: Register) {
        Assembler::subq_ps_register_register(this as *mut Assembler, value, PTR_COMPR_CAGE_BASE_REGISTER);
        Assembler::shlq_register(this as *mut Assembler, value, Immediate::new(SANDBOXED_POINTER_SHIFT as i32));
    }

    pub unsafe fn decode_sandboxed_pointer(this: *mut Self, value: Register) {
        Assembler::shrq_register(this as *mut Assembler, value, Immediate::new(SANDBOXED_POINTER_SHIFT as i32));
        Assembler::addq_register_register(this as *mut Assembler, value, PTR_COMPR_CAGE_BASE_REGISTER);
    }

    /// Load and decode a sandboxed_pointer from the heap.
    pub unsafe fn load_sandboxed_pointer_field(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movq_operand(this as *mut Assembler, destination, field_operand);
        Self::decode_sandboxed_pointer(this, destination);
    }

    /// Encode and store a sandboxed_pointer to the heap.
    pub unsafe fn store_sandboxed_pointer_field(this: *mut Self, dst_field_operand: Operand, value: Register) {
        // DCHECK(!are_aliased(value, SCRATCH_REGISTER));
        rt::dcheck!(!Operand::address_uses_register(&raw const dst_field_operand, SCRATCH_REGISTER));
        Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, value);
        Self::encode_sandboxed_pointer(this, SCRATCH_REGISTER);
        Assembler::movq_register(this as *mut Assembler, dst_field_operand, SCRATCH_REGISTER);
    }

    /// Loads a field containing off-heap pointer and does necessary decoding
    /// if pointer compression is enabled.
    pub unsafe fn load_external_pointer_field(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        tag_range: CppHeapPointerTagRange,
        scratch: Register,
        isolate_root_location: IsolateRootLocation,
    ) {
        // DCHECK(!are_aliased(destination, scratch));
        // DCHECK(!tag_range.IsEmpty());
        rt::dcheck!(!is_shared_external_pointer_type(tag_range));
        rt::dcheck!(!Operand::address_uses_register(&raw const field_operand, scratch));
        if matches!(isolate_root_location, IsolateRootLocation::InRootRegister) {
            rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
            // TODO(saelo): consider using an ExternalReference here.
            Assembler::movq_operand(this as *mut Assembler, scratch, {
                rt::local!(
                    v = Operand::construct(
                        ROOT_REGISTER,
                        IsolateData::external_pointer_table_offset()
                            + Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET
                    )
                );
                *v
            });
        } else {
            rt::dcheck!(matches!(isolate_root_location, IsolateRootLocation::InScratchRegister));
            Assembler::movq_operand(this as *mut Assembler, scratch, {
                rt::local!(
                    v = Operand::construct(
                        scratch,
                        IsolateData::external_pointer_table_offset()
                            + Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET
                    )
                );
                *v
            });
        }
        Assembler::movl(this as *mut Assembler, destination, field_operand);
        Assembler::shrq_register(
            this as *mut Assembler,
            destination,
            Immediate::new(EXTERNAL_POINTER_INDEX_SHIFT as i32),
        );
        const { assert!(EXTERNAL_POINTER_TABLE_ENTRY_SIZE == 8) };
        Assembler::movq_operand(this as *mut Assembler, destination, {
            rt::local!(v = Operand::construct_with_index(scratch, destination, ScaleFactor::Times8, 0));
            *v
        });
        // We don't expect to see empty fields here. If this is ever needed, consider
        // using an dedicated empty value entry for those tags instead (i.e. an entry
        // with the right tag and nullptr payload).
        // Although interceptor callbacks can be empty in general, once we decide
        // to generate a code loading a callback value it's guaranteed that the
        // external pointer handle is not empty.
        // DCHECK(!external_pointer_can_be_empty(tag_range) ||
        //     ANY_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG_RANGE.Contains(tag_range));
        if tag_range.size() == 1 {
            // The common and simple case: we expect exactly one tag.
            Assembler::movq(this as *mut Assembler, scratch, destination);
            Assembler::shrq_register(
                this as *mut Assembler,
                scratch,
                Immediate::new(EXTERNAL_POINTER_TAG_SHIFT as i32),
            );
            Assembler::andl_register_immediate(
                this as *mut Assembler,
                scratch,
                Immediate::new(EXTERNAL_POINTER_SHIFTED_TAG_MASK as i32),
            );
            Assembler::cmpl(this as *mut Assembler, scratch, Immediate::new(tag_range.first as i32));
            Self::sbx_check(this, Condition::Equal, AbortReason::ExternalPointerTagMismatch);
            Assembler::movq(this as *mut Assembler, scratch, Immediate64::new(EXTERNAL_POINTER_PAYLOAD_MASK as isize));
            Assembler::andq_register_register(this as *mut Assembler, destination, scratch);
        } else {
            // Not currently supported. Implement once needed.
            // DCHECK_NE(tag_range, ANY_EXTERNAL_POINTER_TAG_RANGE);
            unreachable!();
        }
    }

    /// Load a trusted pointer field.
    /// When the sandbox is enabled, these are indirect pointers using the trusted
    /// pointer table. Otherwise they are regular tagged fields.
    pub unsafe fn load_trusted_pointer_field(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        tag_range: CppHeapPointerTagRange,
        scratch: Register,
    ) {
        // DCHECK(!are_aliased(destination, scratch));
        let handle = scratch;
        Assembler::movl(this as *mut Assembler, handle, field_operand);
        Self::resolve_trusted_pointer_handle(this, destination, handle, tag_range);
    }

    /// As above, but for kUnknownTrustedPointerTag. The type of the loaded object
    /// is unknown, so this helper will check for a series of expected types and
    /// jump to the given labels if the loaded object has a matching type. If the
    /// field is null (with enabled sandbox) or a Smi (with disabled sandbox) and
    /// the provided is_unavailable label is not a nullptr, then the helper will
    /// jump there. If the field is valid and the object has one of the expected
    /// types, then the helper will jump to the corresponding label. In all other
    /// cases, the destination register will be zeroed and execution continues as
    /// fall-through.
    pub unsafe fn load_trusted_unknown_pointer_field(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        scratch: Register,
        cases: *const initializer_list<tuple<InstanceType, *mut Label, LabelDistance>>,
        mut is_unavailable: *mut Label,
    ) {
        // DCHECK(!are_aliased(destination, scratch));
        let mut zero_and_fallthrough = Label::new();
        let mut done = Label::new();
        // The label is_unavailable will be used if the field is null (with enabled
        // sandbox) or a Smi (with disabled sandbox). In these two cases, if the
        // label is a nullptr, then we zero the destination register and fall through.
        if is_unavailable.is_null() {
            is_unavailable = &raw mut zero_and_fallthrough;
        }
        let handle = scratch;
        Assembler::movl(this as *mut Assembler, handle, field_operand);
        const { assert!(NULL_TRUSTED_POINTER_HANDLE == 0) };
        Assembler::testl(this as *mut Assembler, handle, handle);
        Assembler::j(this as *mut Assembler, Condition::ZERO, is_unavailable, LabelDistance::Near);
        Self::resolve_trusted_pointer_handle(this, destination, handle, ALL_TRUSTED_POINTER_TAGS);
        Self::load_compressed_map(this, scratch, destination);
        for at_1 in rt::each((*cases).begin(), (*cases).end()) {
            let parts = at_1;
            let type_ = &raw const (*parts).__base.base___tuple_leaf.__value;
            let label = &raw const (*parts).__base.base___tuple_leaf_.__value;
            let distance = &raw const (*parts).__base.base___tuple_leaf__.__value;
            Self::compare_instance_type_with_unique_compressed_map(this, scratch, *type_);
            Assembler::j(this as *mut Assembler, Condition::Equal, *label, *distance);
        }
        Assembler::jmp(this as *mut Assembler, &raw mut done, LabelDistance::Near);
        Assembler::bind(this as *mut Assembler, &raw mut zero_and_fallthrough);
        Assembler::xorq_register_register(this as *mut Assembler, destination, destination);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    /// Store a trusted pointer field.
    pub unsafe fn store_trusted_pointer_field(this: *mut Self, dst_field_operand: Operand, value: Register) {
        Assembler::movl(
            this as *mut Assembler,
            SCRATCH_REGISTER,
            field_operand(value, offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32),
        );
        Assembler::movl(this as *mut Assembler, dst_field_operand, SCRATCH_REGISTER);
    }

    /// Retrieve the heap object referenced by the given trusted pointer handle.
    pub unsafe fn resolve_trusted_pointer_handle(
        this: *mut Self,
        destination: Register,
        handle: Register,
        tag_range: CppHeapPointerTagRange,
    ) {
        // DCHECK(!are_aliased(handle, destination));
        Assembler::shrl_register(this as *mut Assembler, handle, Immediate::new(TRUSTED_POINTER_HANDLE_SHIFT as i32));
        const { assert!(TRUSTED_POINTER_TABLE_ENTRY_SIZE == 8) };
        rt::dcheck!((*(this as *mut MacroAssemblerBase)).root_array_available);
        Assembler::movq_operand(this as *mut Assembler, destination, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::trusted_pointer_table_offset()));
            *v
        });
        Assembler::movq_operand(this as *mut Assembler, destination, {
            rt::local!(v = Operand::construct_with_index(destination, handle, ScaleFactor::Times8, 0));
            *v
        });
        if is_fast_trusted_pointer_tag_range(tag_range) {
            let mask = compute_untagging_mask_for_fast_trusted_pointer_tag(tag_range);
            Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, Immediate64::new(mask as isize));
            Assembler::andq_register_register(this as *mut Assembler, destination, SCRATCH_REGISTER);
        } else {
            let scratch = SCRATCH_REGISTER;
            Assembler::movq(this as *mut Assembler, scratch, destination);
            Assembler::shrq_register(
                this as *mut Assembler,
                scratch,
                Immediate::new(TRUSTED_POINTER_TABLE_TAG_SHIFT as i32),
            );
            let mut done = Label::new();
            if tag_range.size() == 1 {
                Assembler::cmpl(this as *mut Assembler, scratch, Immediate::new(tag_range.first as i32));
                Assembler::j(this as *mut Assembler, Condition::Equal, &raw mut done, LabelDistance::Near);
            } else {
                Assembler::subl(this as *mut Assembler, scratch, Immediate::new(tag_range.first as i32));
                Assembler::cmpl(
                    this as *mut Assembler,
                    scratch,
                    Immediate::new(tag_range.last as i32 - tag_range.first as i32),
                );
                Assembler::j(this as *mut Assembler, Condition::BelowEqual, &raw mut done, LabelDistance::Near);
            }
            Assembler::xorq_register_register(this as *mut Assembler, destination, destination);
            Assembler::bind(this as *mut Assembler, &raw mut done);
            let untag_shift =
                BITS_PER_SYSTEM_POINTER.wrapping_sub((TRUSTED_POINTER_TABLE_TAG_SHIFT as i32).wrapping_sub(1));
            Assembler::shlq_register(this as *mut Assembler, destination, Immediate::new(untag_shift));
            Assembler::shrq_register(this as *mut Assembler, destination, Immediate::new(untag_shift));
        }
    }

    pub unsafe fn load_entrypoint_from_js_dispatch_table(
        this: *mut Self,
        destination: Register,
        dispatch_handle: Register,
    ) {
        rt::dcheck!(!are_aliased(destination, dispatch_handle, SCRATCH_REGISTER));
        check!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase), c"root_array_available()");
        Assembler::movq_operand(
            this as *mut Assembler,
            SCRATCH_REGISTER,
            Self::external_reference_as_operand(this, IsolateFieldId::JSDispatchTable),
        );
        Assembler::movq(this as *mut Assembler, destination, dispatch_handle);
        Assembler::shrl_register(this as *mut Assembler, destination, Immediate::new(JS_DISPATCH_HANDLE_SHIFT as i32));
        Assembler::shll_register(
            this as *mut Assembler,
            destination,
            Immediate::new(JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2),
        );
        Assembler::movq_operand(this as *mut Assembler, destination, {
            rt::local!(
                v = Operand::construct_with_index(
                    SCRATCH_REGISTER,
                    destination,
                    ScaleFactor::Times1,
                    JSDispatchEntry::ENTRYPOINT_OFFSET as i32
                )
            );
            *v
        });
    }

    pub unsafe fn load_parameter_count_from_js_dispatch_table(
        this: *mut Self,
        destination: Register,
        dispatch_handle: Register,
    ) {
        rt::dcheck!(!are_aliased(destination, dispatch_handle, SCRATCH_REGISTER));
        check!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase), c"root_array_available()");
        Assembler::movq_operand(
            this as *mut Assembler,
            SCRATCH_REGISTER,
            Self::external_reference_as_operand(this, IsolateFieldId::JSDispatchTable),
        );
        Assembler::movq(this as *mut Assembler, destination, dispatch_handle);
        Assembler::shrl_register(this as *mut Assembler, destination, Immediate::new(JS_DISPATCH_HANDLE_SHIFT as i32));
        Assembler::shll_register(
            this as *mut Assembler,
            destination,
            Immediate::new(JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2),
        );
        const { assert!(JSDispatchEntry::PARAMETER_COUNT_MASK == 0xffff) };
        Assembler::movzxwq_operand(this as *mut Assembler, destination, {
            rt::local!(
                v = Operand::construct_with_index(
                    SCRATCH_REGISTER,
                    destination,
                    ScaleFactor::Times1,
                    JSDispatchEntry::PARAMETER_COUNT_OFFSET as i32
                )
            );
            *v
        });
    }

    pub unsafe fn load_entrypoint_and_parameter_count_from_js_dispatch_table(
        this: *mut Self,
        entrypoint: Register,
        parameter_count: Register,
        dispatch_handle: Register,
    ) {
        // DCHECK(!are_aliased(entrypoint, parameter_count, dispatch_handle, SCRATCH_REGISTER));
        check!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase), c"root_array_available()");
        Assembler::movq_operand(
            this as *mut Assembler,
            SCRATCH_REGISTER,
            Self::external_reference_as_operand(this, IsolateFieldId::JSDispatchTable),
        );
        let offset = parameter_count;
        Assembler::movq(this as *mut Assembler, offset, dispatch_handle);
        Assembler::shrl_register(this as *mut Assembler, offset, Immediate::new(JS_DISPATCH_HANDLE_SHIFT as i32));
        Assembler::shll_register(this as *mut Assembler, offset, Immediate::new(JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2));
        Assembler::movq_operand(this as *mut Assembler, entrypoint, {
            rt::local!(
                v = Operand::construct_with_index(
                    SCRATCH_REGISTER,
                    offset,
                    ScaleFactor::Times1,
                    JSDispatchEntry::ENTRYPOINT_OFFSET as i32
                )
            );
            *v
        });
        const { assert!(JSDispatchEntry::PARAMETER_COUNT_MASK == 0xffff) };
        Assembler::movzxwq_operand(this as *mut Assembler, parameter_count, {
            rt::local!(
                v = Operand::construct_with_index(
                    SCRATCH_REGISTER,
                    offset,
                    ScaleFactor::Times1,
                    JSDispatchEntry::PARAMETER_COUNT_OFFSET as i32
                )
            );
            *v
        });
    }

    pub unsafe fn push_dispatch_handle(this: *mut Self, dispatch_handle: Register, scratch: Register) {
        rt::dcheck!(!are_aliased(dispatch_handle, scratch, SCRATCH_REGISTER));
        Assembler::andl_register_immediate(
            this as *mut Assembler,
            dispatch_handle,
            Immediate::new(!((1 << JS_DISPATCH_HANDLE_SHIFT) - 1)),
        );
        Self::load_parameter_count_from_js_dispatch_table(this, scratch, dispatch_handle);
        Assembler::shlq_register(this as *mut Assembler, scratch, Immediate::new(32));
        Assembler::orq_register_register(this as *mut Assembler, dispatch_handle, scratch);
        Self::push_register(this, dispatch_handle);
        // No need to smi_tag since dispatch handles always look like Smis.
        const { assert!(JS_DISPATCH_HANDLE_SHIFT > 0) };
    }

    pub unsafe fn pop_dispatch_handle(this: *mut Self, dispatch_handle: Register, scratch: Register) {
        rt::dcheck!(!are_aliased(dispatch_handle, scratch, SCRATCH_REGISTER));
        Self::pop(this, dispatch_handle);
        Self::load_parameter_count_from_js_dispatch_table(this, scratch, dispatch_handle);
        Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, dispatch_handle);
        Assembler::shrq_register(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(32));
        Assembler::movl(this as *mut Assembler, dispatch_handle, dispatch_handle);
        Assembler::cmpq(this as *mut Assembler, scratch, SCRATCH_REGISTER);
        Self::sbx_check(this, Condition::Equal, AbortReason::JSSignatureMismatch);
    }

    pub unsafe fn load_protected_pointer_field(this: *mut Self, destination: Register, field_operand: Operand) {
        rt::dcheck!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase));
        Self::decompress_protected(this, destination, field_operand);
    }

    pub unsafe fn call_ephemeron_key_barrier(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        // DCHECK(!are_aliased(object, slot_address));
        let registers = WriteBarrierDescriptor::compute_saved_registers(object, slot_address);
        Self::push_all(this, registers);
        let object_parameter = WriteBarrierDescriptor::object_register();
        let slot_address_parameter = WriteBarrierDescriptor::slot_address_register();
        Self::move_pair(this, slot_address_parameter, slot_address, object_parameter, object);
        Self::call_builtin(this, Builtins::EphemeronKeyBarrier(fp_mode));
        Self::pop_all(this, registers);
    }

    pub unsafe fn call_trusted_pointer_barrier(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
        tag: TrustedPointerTag,
    ) {
        // DCHECK(!are_aliased(object, slot_address));
        // TODO(saelo) if necessary, we could introduce a "SaveRegisters version of
        // this function and make this code not save clobbered registers. It's
        // probably not currently worth the effort though since stores to indirect
        // pointer fields are fairly rare.
        let registers = TrustedPointerWriteBarrierDescriptor::compute_saved_registers(object, slot_address);
        Self::push_all(this, registers);
        let object_parameter = TrustedPointerWriteBarrierDescriptor::object_register();
        let slot_address_parameter = TrustedPointerWriteBarrierDescriptor::slot_address_register();
        Self::move_pair(this, slot_address_parameter, slot_address, object_parameter, object);
        let tag_parameter = TrustedPointerWriteBarrierDescriptor::trusted_pointer_tag_register();
        Self::move_(this, tag_parameter, tag as isize);
        Self::call_builtin(this, Builtins::TrustedPointerBarrier(fp_mode));
        Self::pop_all(this, registers);
    }

    pub unsafe fn call_record_write_stub_save_registers(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
        mode: StubCallMode,
    ) {
        // DCHECK(!are_aliased(object, slot_address));
        let registers = WriteBarrierDescriptor::compute_saved_registers(object, slot_address);
        Self::push_all(this, registers);
        let object_parameter = WriteBarrierDescriptor::object_register();
        let slot_address_parameter = WriteBarrierDescriptor::slot_address_register();
        Self::move_pair(this, object_parameter, object, slot_address_parameter, slot_address);
        Self::call_record_write_stub(this, object_parameter, slot_address_parameter, fp_mode, mode);
        Self::pop_all(this, registers);
    }

    pub unsafe fn call_record_write_stub(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
        mode: StubCallMode,
    ) {
        // Use call_record_write_stub_save_registers if the object and slot registers
        // need to be caller saved.
        // DCHECK_EQ(WriteBarrierDescriptor::object_register(), object);
        // DCHECK_EQ(WriteBarrierDescriptor::slot_address_register(), slot_address);
        if matches!(mode, StubCallMode::CallWasmRuntimeStub) {
            // Use {near_call} for direct Wasm call within a module.
            let wasm_target = WasmCode::get_record_write_builtin(fp_mode);
            // TODO(429142815): replace with a DCHECK_EQ(sandboxing_mode(),
            // target_sandboxing_mode()) once write barrier builtins can run in
            // sandboxed execution mode.
            let previous_mode =
                Self::switch_sandboxing_mode_before_call_if_needed(this, Builtins::SandboxingModeOf(wasm_target));
            Assembler::near_call(this as *mut Assembler, wasm_target as isize, RelocInfoMode::WASM_STUB_CALL);
            Self::switch_sandboxing_mode_after_call_if_needed(this, previous_mode);
        } else {
            Self::call_builtin(this, Builtins::RecordWrite(fp_mode));
        }
    }

    pub unsafe fn call_verify_skipped_write_barrier_stub_save_registers(
        this: *mut Self,
        object: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        Self::push_caller_saved(this, fp_mode, NO_REG);
        Self::call_verify_skipped_write_barrier_stub(this, object, value);
        Self::pop_caller_saved(this, fp_mode, NO_REG);
    }

    pub unsafe fn call_verify_skipped_write_barrier_stub(this: *mut Self, object: Register, value: Register) {
        Self::move_pair(this, (*C_ARG_REGS.p())[0], object, (*C_ARG_REGS.p())[1], value);
        Self::prepare_call_c_function(this, 2);
        Self::call_c_function(
            this,
            ExternalReference::verify_skipped_write_barrier(),
            2,
            SetIsolateDataSlots::Yes,
            ptr::null_mut(),
        );
    }

    pub unsafe fn call_verify_skipped_trusted_write_barrier_stub_save_registers(
        this: *mut Self,
        object: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        Self::push_caller_saved(this, fp_mode, NO_REG);
        Self::call_verify_skipped_trusted_write_barrier_stub(this, object, value);
        Self::pop_caller_saved(this, fp_mode, NO_REG);
    }

    pub unsafe fn call_verify_skipped_trusted_write_barrier_stub(this: *mut Self, object: Register, value: Register) {
        Self::move_pair(this, (*C_ARG_REGS.p())[0], object, (*C_ARG_REGS.p())[1], value);
        Self::prepare_call_c_function(this, 2);
        Self::call_c_function(
            this,
            ExternalReference::verify_skipped_trusted_write_barrier(),
            2,
            SetIsolateDataSlots::Yes,
            ptr::null_mut(),
        );
    }

    // ---------------------------------------------------------------------------
    // GC Support

    /// Performs a fast check for whether `value` is a read-only object or a small
    /// Smi. Only enabled in some configurations.
    pub unsafe fn maybe_jump_if_read_only_or_small_smi(this: *mut Self, value: Register, dest: *mut Label) {
        // Quick check for Read-only and small Smi values.
        // This optimization requires contiguous compressed RO space to ensure RO
        // space is at the beginning of the cage; otherwise, objects from other spaces
        // could alias with low addresses.
        const {
            assert!(
                ((crate::static_roots::LastAllocatedRoot + 0x3ffff) & 0xfffc0000) as i32 as usize
                    <= CONTIGUOUS_READ_ONLY_RESERVATION_SIZE
            )
        };
        Self::jump_if_unsigned_less_than(this, value, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as i32, dest);
    }

    /// For page containing |object| mark region covering |address|
    /// dirty. |object| is the object being stored into, |value| is the
    /// object being stored. The address and value registers are clobbered by the
    /// operation.  record_write filters out smis so it does not update
    /// the write barrier if the value is a smi.
    pub unsafe fn record_write(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
        smi_check: SmiCheck,
        ro_check: ReadOnlyCheck,
        slot: SlotDescriptor,
    ) {
        rt::dcheck!(!are_aliased(object, slot_address, value));
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return;
        }
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            let mut ok = Label::new();
            if slot.contains_trusted_pointer() {
                Self::push_register(this, object); // Use object register as scratch
                let scratch = object;
                Self::push_register(this, slot_address); // Use slot address register to load the value into
                let value_in_slot = slot_address;
                Self::load_trusted_pointer_field(
                    this,
                    value_in_slot,
                    {
                        rt::local!(v = Operand::construct(slot_address, 0));
                        *v
                    },
                    CppHeapPointerTagRange::new(slot.trusted_pointer_tag()),
                    scratch,
                );
                Assembler::cmp_tagged(this as *mut Assembler, value, value_in_slot);
                // These pops don't affect the flag registers, so we can do them before
                // the conditional jump below.
                Self::pop(this, slot_address);
                Self::pop(this, object);
            } else {
                Assembler::cmp_tagged::<_, Operand>(this as *mut Assembler, value, {
                    rt::local!(v = Operand::construct(slot_address, 0));
                    *v
                });
            }
            Assembler::j(this as *mut Assembler, Condition::Equal, &raw mut ok, LabelDistance::Near);
            Assembler::int3(this as *mut Assembler);
            Assembler::bind(this as *mut Assembler, &raw mut ok);
        }
        // First, check if a write barrier is even needed. The tests below
        // catch stores of smis and read-only objects, as well as stores into the
        // young generation.
        let mut done = Label::new();
        if matches!(ro_check, ReadOnlyCheck::Inline) {
            Self::maybe_jump_if_read_only_or_small_smi(this, value, &raw mut done);
        }
        if matches!(smi_check, SmiCheck::Inline) {
            // Skip barrier if writing a smi.
            Self::jump_if_smi(this, value, &raw mut done, LabelDistance::Far);
        }
        if slot.contains_trusted_pointer() {
            // The indirect pointer write barrier is only enabled during marking.
            Self::jump_if_not_marking(this, &raw mut done, LabelDistance::Far);
        } else {
            Self::check_page_flag(
                this,
                value,
                /* Used as scratch. */ value,
                MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                Condition::ZERO,
                &raw mut done,
                LabelDistance::Far,
            );
            Self::check_page_flag(
                this,
                object,
                /* Used as scratch. */ value,
                MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                Condition::ZERO,
                &raw mut done,
                LabelDistance::Far,
            );
        }
        if slot.contains_direct_pointer() {
            Self::call_record_write_stub(this, object, slot_address, fp_mode, StubCallMode::CallBuiltinPointer);
        } else {
            rt::dcheck!(slot.contains_trusted_pointer());
            Self::call_trusted_pointer_barrier(this, object, slot_address, fp_mode, slot.trusted_pointer_tag());
        }
        Assembler::bind(this as *mut Assembler, &raw mut done);
        // Clobber clobbered registers when running with the debug-code flag
        // turned on to provoke errors.
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            Self::move_usize(this, slot_address, ZAP_VALUE, RelocInfoMode::NO_INFO);
            Self::move_usize(this, value, ZAP_VALUE, RelocInfoMode::NO_INFO);
        }
    }

    /// Like assert(), but always enabled.
    pub unsafe fn check(this: *mut Self, cc: Condition, reason: AbortReason) {
        let mut l = Label::new();
        Assembler::j(this as *mut Assembler, cc, &raw mut l, LabelDistance::Near);
        Self::abort(this, reason);
        // Control will not return here.
        Assembler::bind(this as *mut Assembler, &raw mut l);
    }

    /// Same as Check() but expresses that the check is needed for the sandbox.
    pub unsafe fn sbx_check(this: *mut Self, cc: Condition, reason: AbortReason) { Self::check(this, cc, reason); }

    pub unsafe fn check_stack_alignment(this: *mut Self) {
        let frame_alignment = OS::activation_frame_alignment();
        let frame_alignment_mask = frame_alignment.wrapping_sub(1);
        if frame_alignment > SYSTEM_POINTER_SIZE {
            rt::dcheck!(is_power_of_two_i32(frame_alignment));
            let mut alignment_as_expected = Label::new();
            Assembler::testq_register_immediate(this as *mut Assembler, RSP, Immediate::new(frame_alignment_mask));
            Assembler::j(this as *mut Assembler, Condition::ZERO, &raw mut alignment_as_expected, LabelDistance::Near);
            // Abort if stack is not aligned.
            Assembler::int3(this as *mut Assembler);
            Assembler::bind(this as *mut Assembler, &raw mut alignment_as_expected);
        }
    }

    pub unsafe fn align_stack_pointer(this: *mut Self) {
        let frame_alignment = OS::activation_frame_alignment();
        if frame_alignment > 0 {
            rt::dcheck!(is_power_of_two_i32(frame_alignment));
            rt::dcheck!(is_int8(frame_alignment as isize));
            Assembler::andq_register_immediate(this as *mut Assembler, RSP, Immediate::new(-frame_alignment));
        }
    }

    /// Print a message to stdout and abort execution.
    pub unsafe fn abort(this: *mut Self, reason: AbortReason) {
        if FlagValues::CODE_COMMENTS.to_value() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::of(c"Abort message:"),
                SourceLocation::new(),
            );
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::from_value(get_abort_reason(reason)),
                SourceLocation::new(),
            );
        }
        // Without debug code, save the code size and just trap.
        if !FlagValues::DEBUG_CODE.to_value() || FlagValues::TRAP_ON_ABORT.to_value() {
            Assembler::int3(this as *mut Assembler);
            return;
        }
        if MacroAssemblerBase::should_abort_hard(this as *const MacroAssemblerBase) {
            // We don't care if we constructed a frame. Just pretend we did.
            let _assume_frame = rt::scoped(FrameScope::new(this, StackFrame::NO_FRAME_TYPE));
            Self::move_(this, (*C_ARG_REGS.p())[0], reason as isize);
            Self::prepare_call_c_function(this, 1);
            Self::load_address(this, RAX, ExternalReference::abort_with_reason());
            Assembler::call_register(this as *mut Assembler, RAX);
            return;
        }
        Self::move_smi(this, RDX, Smi::from_int(reason as i32));
        {
            // We don't actually want to generate a pile of code for this, so just
            // claim there is a stack frame, without generating one.
            let _scope = rt::scoped(FrameScope::new(this, StackFrame::NO_FRAME_TYPE));
            if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
                // Generate an indirect call via builtins entry table here in order to
                // ensure that the interpreter_entry_return_pc_offset is the same for
                // InterpreterEntryTrampoline and InterpreterEntryTrampolineForProfiling
                // when v8_flags.debug_code is enabled.
                Self::call_operand(this, Self::entry_from_builtin_as_operand(this, builtin::Abort));
            } else {
                Self::call_builtin(this, builtin::Abort);
            }
        }
        // Control will not return here.
        Assembler::int3(this as *mut Assembler);
    }

    // ---------------------------------------------------------------------------
    // Runtime calls

    /// Call a runtime routine.
    pub unsafe fn call_runtime_runtime_function(this: *mut Self, f: *const RuntimeFunction, num_arguments: i32) {
        // If the expected number of arguments of the runtime function is
        // constant, we check that the actual number of arguments match the
        // expectation.
        check!((*f).nargs < 0 || (*f).nargs as i32 == num_arguments, c"f->nargs < 0 || f->nargs == num_arguments");
        // TODO(1236192): Most runtime routines don't need the number of
        // arguments passed in because it is constant. At some point we
        // should remove this need and make the runtime routine entry code
        // smarter.
        Self::move_(this, RAX, num_arguments as isize);
        Self::load_address(this, RBX, ExternalReference::create_runtime_function(f));
        let switch_to_central = (*AssemblerBase::options(this as *const AssemblerBase)).is_wasm;
        Self::call_builtin(this, Builtins::RuntimeCEntry((*f).result_size as i32, switch_to_central));
    }

    /// Convenience function: tail call a runtime routine (jump)
    pub unsafe fn tail_call_runtime(this: *mut Self, fid: FunctionId) {
        let function = Runtime::function_for_id(fid);
        rt::dcheck!(1 == (*function).result_size);
        if (*function).nargs >= 0 {
            Self::move_(this, RAX, (*function).nargs as isize);
        }
        Self::jump_to_external_reference(this, &ExternalReference::create_function_id(fid), false);
    }

    /// Jump to a runtime routines
    pub unsafe fn jump_to_external_reference(this: *mut Self, ext: *const ExternalReference, builtin_exit_frame: bool) {
        // Set the entry point and jump to the C entry runtime stub.
        Self::load_address(this, RBX, *ext);
        Self::tail_call_builtin(this, Builtins::CEntry(1, ArgvMode::Stack, builtin_exit_frame, false));
    }

    /// TODO(olivf): Rename to GenerateTailCallToUpdatedFunction.
    pub unsafe fn generate_tail_call_to_returned_code(this: *mut Self, function_id: FunctionId, jump_mode: JumpMode) {
        {
            let _scope = rt::scoped(FrameScope::new(this, StackFrame::INTERNAL));
            // Push a copy of the target function, the new target, the actual argument
            // count, and the dispatch handle.
            Self::push_register(this, JAVA_SCRIPT_CALL_TARGET_REGISTER);
            Self::push_register(this, JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            Self::smi_tag(this, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            Self::push_register(this, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            Self::push_dispatch_handle(this, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            // Function is also the parameter to the runtime call.
            Self::push_register(this, JAVA_SCRIPT_CALL_TARGET_REGISTER);
            Self::call_runtime_with_num_arguments(this, function_id, 1);
            // Restore target function, new target, actual argument count and dispatch
            // handle.

            Self::pop_dispatch_handle(this, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            Self::pop(this, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            Self::smi_untag_unsigned(this, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            Self::pop(this, JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            Self::pop(this, JAVA_SCRIPT_CALL_TARGET_REGISTER);
        }
        Self::load_entrypoint_from_js_dispatch_table(this, RCX, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER);
        rt::dcheck!(matches!(jump_mode, JumpMode::Jump));
        Assembler::jmp_register(this as *mut Assembler, RCX, false);
    }

    /// Calculate how much stack space (in bytes) are required to store caller
    /// registers excluding those specified in the arguments.
    pub unsafe fn required_stack_size_for_caller_saved(
        this: *const Self,
        fp_mode: SaveFPRegsMode,
        exclusion: Register,
    ) -> i32 {
        let mut bytes: i32 = 0;
        let saved_regs = CALLER_SAVED.sub_register(exclusion);
        let count = saved_regs.count() as i32;
        bytes = bytes.wrapping_add(SYSTEM_POINTER_SIZE.wrapping_mul(count));
        // R12 to r15 are callee save on all platforms.
        if matches!(fp_mode, SaveFPRegsMode::Save) {
            let fp_bytes = STACK_SAVED_SAVED_FP_SIZE.wrapping_mul(ALLOCATABLE_DOUBLE_REGISTERS.count() as i32);
            bytes = bytes.wrapping_add(fp_bytes);
        }
        bytes
    }

    // push_caller_saved and pop_caller_saved do not arrange the registers in any
    // particular order so they are not useful for calls that can cause a GC.
    // The caller can exclude a register that does not need to be saved and
    // restored.

    /// Push caller saved registers on the stack, and return the number of bytes
    /// stack pointer is adjusted.
    pub unsafe fn push_caller_saved(this: *mut Self, fp_mode: SaveFPRegsMode, exclusion: Register) -> i32 {
        let mut bytes: i32 = 0;
        bytes = bytes.wrapping_add(Self::push_all(this, CALLER_SAVED.sub_register(exclusion)));
        if matches!(fp_mode, SaveFPRegsMode::Save) {
            bytes = bytes.wrapping_add(Self::push_all_xmm_register(
                this,
                ALLOCATABLE_DOUBLE_REGISTERS,
                STACK_SAVED_SAVED_FP_SIZE,
            ));
        }
        bytes
    }

    /// Restore caller saved registers from the stack, and return the number of
    /// bytes stack pointer is adjusted.
    pub unsafe fn pop_caller_saved(this: *mut Self, fp_mode: SaveFPRegsMode, exclusion: Register) -> i32 {
        let mut bytes: i32 = 0;
        if matches!(fp_mode, SaveFPRegsMode::Save) {
            bytes = bytes.wrapping_add(Self::pop_all_xmm_register(
                this,
                ALLOCATABLE_DOUBLE_REGISTERS,
                STACK_SAVED_SAVED_FP_SIZE,
            ));
        }
        bytes = bytes.wrapping_add(Self::pop_all(this, CALLER_SAVED.sub_register(exclusion)));
        bytes
    }

    pub unsafe fn push_all(this: *mut Self, registers: RegListBase<Register>) -> i32 {
        let mut bytes: i32 = 0;
        let mut begin = registers.begin();
        let end = registers.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            Assembler::pushq(this as *mut Assembler, reg);
            bytes = bytes.wrapping_add(SYSTEM_POINTER_SIZE);
            RegListBaseIterator::inc(&raw mut begin);
        }
        bytes
    }

    pub unsafe fn pop_all(this: *mut Self, registers: RegListBase<Register>) -> i32 {
        let mut bytes: i32 = 0;
        let range = reversed_ref(registers);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseReverseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseReverseIterator::deref(&raw mut begin);
            Assembler::popq(this as *mut Assembler, reg);
            bytes = bytes.wrapping_add(SYSTEM_POINTER_SIZE);
            RegListBaseReverseIterator::inc(&raw mut begin);
        }
        bytes
    }

    pub unsafe fn push_all_xmm_register(
        this: *mut Self,
        registers: RegListBase<XMMRegister>,
        stack_slot_size: i32,
    ) -> i32 {
        if registers.is_empty() {
            return 0;
        }
        let delta = stack_slot_size.wrapping_mul(registers.count() as i32);
        Self::allocate_stack_space_i32(this, delta);
        let mut slot: i32 = 0;
        let mut begin = registers.begin();
        let end = registers.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            if stack_slot_size == DOUBLE_SIZE {
                SharedMacroAssemblerBase::movsd::<Operand, _>(
                    this as *mut SharedMacroAssemblerBase,
                    {
                        rt::local!(v = Operand::construct(RSP, slot));
                        *v
                    },
                    reg,
                );
            } else {
                rt::dcheck!(stack_slot_size == 2 * DOUBLE_SIZE);
                SharedMacroAssemblerBase::movdqu::<Operand, _>(
                    this as *mut SharedMacroAssemblerBase,
                    {
                        rt::local!(v = Operand::construct(RSP, slot));
                        *v
                    },
                    reg,
                );
            }
            slot = slot.wrapping_add(stack_slot_size);
            RegListBaseIterator::inc(&raw mut begin);
        }
        // DCHECK_EQ(slot, stack_slot_size * registers.Count());
        delta
    }

    pub unsafe fn pop_all_xmm_register(
        this: *mut Self,
        registers: RegListBase<XMMRegister>,
        stack_slot_size: i32,
    ) -> i32 {
        if registers.is_empty() {
            return 0;
        }
        let mut slot: i32 = 0;
        let mut begin = registers.begin();
        let end = registers.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            if stack_slot_size == DOUBLE_SIZE {
                SharedMacroAssemblerBase::movsd::<_, Operand>(this as *mut SharedMacroAssemblerBase, reg, {
                    rt::local!(v = Operand::construct(RSP, slot));
                    *v
                });
            } else {
                rt::dcheck!(stack_slot_size == 2 * DOUBLE_SIZE);
                SharedMacroAssemblerBase::movdqu::<_, Operand>(this as *mut SharedMacroAssemblerBase, reg, {
                    rt::local!(v = Operand::construct(RSP, slot));
                    *v
                });
            }
            slot = slot.wrapping_add(stack_slot_size);
            RegListBaseIterator::inc(&raw mut begin);
        }
        // DCHECK_EQ(slot, stack_slot_size * registers.Count());
        let delta = slot;
        Assembler::addq_immediate_register(this as *mut Assembler, RSP, Immediate::new(delta));
        delta
    }

    /// Define movq here instead of using AVX_OP. movq is defined using templates
    /// and there is a function template `void movq(P1)`, while technically
    /// impossible, will be selected when deducing the arguments for AvxHelper.
    pub unsafe fn movq(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovq(this as *mut Assembler, dst, src);
        } else {
            Assembler::movq_xmm_register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn movq_register(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmovq_register(this as *mut Assembler, dst, src);
        } else {
            Assembler::movq_register_xmm_register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn pextrq(this: *mut Self, dst: Register, src: XMMRegister, imm8: i8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpextrq(this as *mut Assembler, dst, src, imm8);
        } else {
            Assembler::pextrq(this as *mut Assembler, dst, src, imm8);
        }
    }

    pub unsafe fn cvtss2sd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtss2sd(this as *mut Assembler, dst, src, src);
        } else {
            Assembler::cvtss2sd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtss2sd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtss2sd_operand(this as *mut Assembler, dst, dst, src);
        } else {
            Assembler::cvtss2sd_operand(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtsd2ss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtsd2ss(this as *mut Assembler, dst, src, src);
        } else {
            Assembler::cvtsd2ss(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtsd2ss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtsd2ss_operand(this as *mut Assembler, dst, dst, src);
        } else {
            Assembler::cvtsd2ss_operand(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtlsi2sd(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtlsi2sd(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2sd_register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtlsi2sd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtlsi2sd_operand(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2sd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtlsi2ss(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtlsi2ss(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2ss_register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtlsi2ss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtlsi2ss_operand(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2ss(this as *mut Assembler, dst, src);
        }
    }

    /// cvtsi2sd and cvtsi2ss instructions only write to the low 64/32-bit of dst
    /// register, which hinders register renaming and makes dependence chains
    /// longer. So we use xorpd to clear the dst register before cvtsi2sd for
    /// non-AVX and a scratch XMM register as first src for AVX to solve this
    /// issue.
    pub unsafe fn cvtqsi2ss(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtqsi2ss(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2ss_register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtqsi2ss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtqsi2ss_operand(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2ss(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtqsi2sd(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtqsi2sd(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2sd_register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtqsi2sd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvtqsi2sd_operand(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2sd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cvtlui2ss(this: *mut Self, dst: XMMRegister, src: Register) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl(this as *mut Assembler, SCRATCH_REGISTER, src);
        Self::cvtqsi2ss(this, dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtlui2ss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl(this as *mut Assembler, SCRATCH_REGISTER, src);
        Self::cvtqsi2ss(this, dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtlui2sd(this: *mut Self, dst: XMMRegister, src: Register) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl(this as *mut Assembler, SCRATCH_REGISTER, src);
        Self::cvtqsi2sd(this, dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtlui2sd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl(this as *mut Assembler, SCRATCH_REGISTER, src);
        Self::cvtqsi2sd(this, dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtqui2ss(this: *mut Self, dst: XMMRegister, src: Register) {
        let mut done = Label::new();
        Self::cvtqsi2ss(this, dst, src);
        Assembler::testq_register_register(this as *mut Assembler, src, src);
        Assembler::j(this as *mut Assembler, Condition::Positive, &raw mut done, LabelDistance::Near);
        // Compute {src/2 | (src&1)} (retain the LSB to avoid rounding errors).
        if src.base.ne(SCRATCH_REGISTER.base) {
            Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, src);
        }
        Assembler::shrq_register(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(1));
        // The LSB is shifted into CF. If it is set, set the LSB in {tmp}.
        let mut msb_not_set = Label::new();
        Assembler::j(this as *mut Assembler, Condition::NOT_CARRY, &raw mut msb_not_set, LabelDistance::Near);
        Assembler::orq_register_immediate(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(1));
        Assembler::bind(this as *mut Assembler, &raw mut msb_not_set);
        Self::cvtqsi2ss(this, dst, SCRATCH_REGISTER);
        SharedMacroAssemblerBase::addss(this as *mut SharedMacroAssemblerBase, dst, dst);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    pub unsafe fn cvtqui2ss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::movq_operand(this as *mut Assembler, SCRATCH_REGISTER, src);
        Self::cvtqui2ss(this, dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtqui2sd(this: *mut Self, dst: XMMRegister, src: Register) {
        let mut done = Label::new();
        Self::cvtqsi2sd(this, dst, src);
        Assembler::testq_register_register(this as *mut Assembler, src, src);
        Assembler::j(this as *mut Assembler, Condition::Positive, &raw mut done, LabelDistance::Near);
        // Compute {src/2 | (src&1)} (retain the LSB to avoid rounding errors).
        if src.base.ne(SCRATCH_REGISTER.base) {
            Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, src);
        }
        Assembler::shrq_register(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(1));
        // The LSB is shifted into CF. If it is set, set the LSB in {tmp}.
        let mut msb_not_set = Label::new();
        Assembler::j(this as *mut Assembler, Condition::NOT_CARRY, &raw mut msb_not_set, LabelDistance::Near);
        Assembler::orq_register_immediate(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(1));
        Assembler::bind(this as *mut Assembler, &raw mut msb_not_set);
        Self::cvtqsi2sd(this, dst, SCRATCH_REGISTER);
        SharedMacroAssemblerBase::addsd(this as *mut SharedMacroAssemblerBase, dst, dst);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    pub unsafe fn cvtqui2sd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::movq_operand(this as *mut Assembler, SCRATCH_REGISTER, src);
        Self::cvtqui2sd(this, dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvttss2si(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttss2si(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2si_xmm_register(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2si<XMMRegister>: cvttss2si(this: *mut Self, dst: Register, src: XMMRegister) = Self::cvttss2si);

impl MacroAssembler {
    pub unsafe fn cvttss2si_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttss2si_operand(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2si(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2si<Operand>: cvttss2si(this: *mut Self, dst: Register, src: Operand) = Self::cvttss2si_operand);

impl MacroAssembler {
    pub unsafe fn cvttsd2si(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttsd2si(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2si_xmm_register(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2si<XMMRegister>: cvttsd2si(this: *mut Self, dst: Register, src: XMMRegister) = Self::cvttsd2si);

impl MacroAssembler {
    pub unsafe fn cvttsd2si_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttsd2si_operand(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2si(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2si<Operand>: cvttsd2si(this: *mut Self, dst: Register, src: Operand) = Self::cvttsd2si_operand);

impl MacroAssembler {
    pub unsafe fn cvttss2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttss2siq(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2siq(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2siq<XMMRegister>: cvttss2siq(this: *mut Self, dst: Register, src: XMMRegister) = Self::cvttss2siq);

impl MacroAssembler {
    pub unsafe fn cvttss2siq_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttss2siq_operand(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2siq_operand(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2siq<Operand>: cvttss2siq(this: *mut Self, dst: Register, src: Operand) = Self::cvttss2siq_operand);

impl MacroAssembler {
    pub unsafe fn cvttsd2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttsd2siq(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2siq(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2siq<XMMRegister>: cvttsd2siq(this: *mut Self, dst: Register, src: XMMRegister) = Self::cvttsd2siq);

impl MacroAssembler {
    pub unsafe fn cvttsd2siq_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcvttsd2siq_operand(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2siq_operand(this as *mut Assembler, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2siq<Operand>: cvttsd2siq(this: *mut Self, dst: Register, src: Operand) = Self::cvttsd2siq_operand);

impl MacroAssembler {
    pub unsafe fn cvtph2pd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Assembler::vcvtph2ps(this as *mut Assembler, dst, src);
        Self::cvtss2sd(this, dst, dst);
    }

    pub unsafe fn cvtpd2ph(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        let tmp2 = SCRATCH_REGISTER;
        // DCHECK_NE(tmp, tmp2);
        // DCHECK_NE(dst, src);
        // Conversion algo from
        // https://github.com/tc39/proposal-float16array/issues/12#issuecomment-2256642971
        let mut f32tof16 = Label::new();
        // Convert Float64 -> Float32.
        Self::cvtsd2ss(this, dst, src);
        Assembler::vmovd_register(this as *mut Assembler, tmp, dst);
        // Mask off sign bit.
        Assembler::andl_register_immediate(this as *mut Assembler, tmp, Immediate::new(FP32_WITHOUT_SIGN_MASK as i32));
        // Underflow to zero.
        Assembler::cmpl(this as *mut Assembler, tmp, Immediate::new(FP32_MIN_FP16_ZERO_REPRESENTABLE as i32));
        Assembler::j(this as *mut Assembler, Condition::Below, &raw mut f32tof16, LabelDistance::Far);
        // Overflow to infinity.
        Assembler::cmpl(this as *mut Assembler, tmp, Immediate::new(FP32_MAX_FP16_REPRESENTABLE as i32));
        Assembler::j(this as *mut Assembler, Condition::AboveEqual, &raw mut f32tof16, LabelDistance::Far);
        // Detection of subnormal numbers.
        Assembler::cmpl(this as *mut Assembler, tmp, Immediate::new(FP32_SUBNORMAL_THRESHOLD_OF_FP16 as i32));
        if use_apx_setzucc() {
            Assembler::setzucc(this as *mut Assembler, Condition::AboveEqual, tmp2);
        } else {
            Assembler::setcc(this as *mut Assembler, Condition::AboveEqual, tmp2);
            Assembler::movzxbl_register(this as *mut Assembler, tmp2, tmp2);
        }
        // Compute 0x1000 for normal and 0x0000 for denormal numbers.
        Assembler::shll_register(this as *mut Assembler, tmp2, Immediate::new(12));
        // Look at the last thirteen bits of the mantissa which will be shifted out
        // when converting from float32 to float16. (The round and sticky bits.)
        // Normal numbers: If the round bit is set and sticky bits are zero, then
        // adjust the float32 mantissa.
        // Denormal numbers: If all bits are zero, then adjust the mantissa.
        Assembler::andl_register_immediate(this as *mut Assembler, tmp, Immediate::new(0x1fff));
        // Check round and sticky bits.
        Assembler::cmpl(this as *mut Assembler, tmp, tmp2);
        Assembler::j(this as *mut Assembler, Condition::NotEqual, &raw mut f32tof16, LabelDistance::Far);
        // Adjust mantissa by -1/0/+1.
        Self::move_xmm_register_u32(this, SCRATCH_DOUBLE_REG, 1);
        Assembler::psignd(this as *mut Assembler, SCRATCH_DOUBLE_REG, src);
        Assembler::paddd(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG);
        Assembler::bind(this as *mut Assembler, &raw mut f32tof16);
        // Convert Float32 -> Float16.
        Assembler::vcvtps2ph_xmm_register(this as *mut Assembler, dst, dst, 4);
    }
}

pub trait Cvttss2siq<T>: Sized {
    unsafe fn cvttss2siq(this: *mut MacroAssembler, dst: Register, src: T);
}

pub trait Cvttsd2siq<T>: Sized {
    unsafe fn cvttsd2siq(this: *mut MacroAssembler, dst: Register, src: T);
}

pub unsafe fn convert_float_to_uint64<OperandOrXMMRegister: Copy>(
    masm: *mut MacroAssembler,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: *mut Label,
) where
    MacroAssembler: Cvttss2siq<OperandOrXMMRegister>,
    Assembler: Vaddss<OperandOrXMMRegister> + Addss<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttss2siq<OperandOrXMMRegister>>::cvttss2siq(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testq_register_register(masm as *mut Assembler, dst, dst);
    Assembler::j(masm as *mut Assembler, Condition::Positive, &raw mut success, LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    MacroAssembler::move_xmm_register(masm, SCRATCH_DOUBLE_REG, -9223372036854775808.0);
    SharedMacroAssemblerBase::addss(masm as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, src);
    MacroAssembler::cvttss2siq(masm, dst, SCRATCH_DOUBLE_REG);
    Assembler::testq_register_register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j(
        masm as *mut Assembler,
        Condition::Negative,
        if !fail.is_null() { fail } else { &raw mut success },
        LabelDistance::Far,
    );
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::move_(masm, SCRATCH_REGISTER, isize::MIN);
    Assembler::orq_register_register(masm as *mut Assembler, dst, SCRATCH_REGISTER);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn convert_float_to_uint64_is_double<OperandOrXMMRegister: Copy>(
    masm: *mut MacroAssembler,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: *mut Label,
) where
    MacroAssembler: Cvttsd2siq<OperandOrXMMRegister>,
    Assembler: Vaddsd<OperandOrXMMRegister> + Addsd<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttsd2siq<OperandOrXMMRegister>>::cvttsd2siq(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testq_register_register(masm as *mut Assembler, dst, dst);
    Assembler::j(masm as *mut Assembler, Condition::Positive, &raw mut success, LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    MacroAssembler::move_xmm_register_f64(masm, SCRATCH_DOUBLE_REG, -9223372036854775808.0);
    SharedMacroAssemblerBase::addsd(masm as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, src);
    MacroAssembler::cvttsd2siq(masm, dst, SCRATCH_DOUBLE_REG);
    Assembler::testq_register_register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j(
        masm as *mut Assembler,
        Condition::Negative,
        if !fail.is_null() { fail } else { &raw mut success },
        LabelDistance::Far,
    );
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::move_(masm, SCRATCH_REGISTER, isize::MIN);
    Assembler::orq_register_register(masm as *mut Assembler, dst, SCRATCH_REGISTER);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub trait Cvttss2si<T>: Sized {
    unsafe fn cvttss2si(this: *mut MacroAssembler, dst: Register, src: T);
}

pub trait Cvttsd2si<T>: Sized {
    unsafe fn cvttsd2si(this: *mut MacroAssembler, dst: Register, src: T);
}

pub unsafe fn convert_float_to_uint32<OperandOrXMMRegister: Copy>(
    masm: *mut MacroAssembler,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: *mut Label,
) where
    MacroAssembler: Cvttss2si<OperandOrXMMRegister>,
    Assembler: Vaddss<OperandOrXMMRegister> + Addss<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttss2si<OperandOrXMMRegister>>::cvttss2si(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testl(masm as *mut Assembler, dst, dst);
    Assembler::j(masm as *mut Assembler, Condition::Positive, &raw mut success, LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    MacroAssembler::move_xmm_register(masm, SCRATCH_DOUBLE_REG, -2147483648.0);
    SharedMacroAssemblerBase::addss(masm as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, src);
    MacroAssembler::cvttss2si(masm, dst, SCRATCH_DOUBLE_REG);
    Assembler::testl(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j(
        masm as *mut Assembler,
        Condition::Negative,
        if !fail.is_null() { fail } else { &raw mut success },
        LabelDistance::Far,
    );
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::move_(masm, SCRATCH_REGISTER, 0x80000000);
    Assembler::orl_register(masm as *mut Assembler, dst, SCRATCH_REGISTER);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn convert_float_to_uint32_is_double<OperandOrXMMRegister: Copy>(
    masm: *mut MacroAssembler,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: *mut Label,
) where
    MacroAssembler: Cvttsd2si<OperandOrXMMRegister>,
    Assembler: Vaddsd<OperandOrXMMRegister> + Addsd<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttsd2si<OperandOrXMMRegister>>::cvttsd2si(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testl(masm as *mut Assembler, dst, dst);
    Assembler::j(masm as *mut Assembler, Condition::Positive, &raw mut success, LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    MacroAssembler::move_xmm_register_f64(masm, SCRATCH_DOUBLE_REG, -2147483648.0);
    SharedMacroAssemblerBase::addsd(masm as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, src);
    MacroAssembler::cvttsd2si(masm, dst, SCRATCH_DOUBLE_REG);
    Assembler::testl(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j(
        masm as *mut Assembler,
        Condition::Negative,
        if !fail.is_null() { fail } else { &raw mut success },
        LabelDistance::Far,
    );
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::move_(masm, SCRATCH_REGISTER, 0x80000000);
    Assembler::orl_register(masm as *mut Assembler, dst, SCRATCH_REGISTER);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

impl MacroAssembler {
    pub unsafe fn cvttsd2uiq(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        convert_float_to_uint64_is_double(this, dst, src, fail);
    }

    pub unsafe fn cvttsd2uiq_xmm_register(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        convert_float_to_uint64_is_double(this, dst, src, fail);
    }

    pub unsafe fn cvttsd2ui(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        convert_float_to_uint32_is_double(this, dst, src, fail);
    }

    pub unsafe fn cvttsd2ui_xmm_register(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        convert_float_to_uint32_is_double(this, dst, src, fail);
    }

    pub unsafe fn cvttss2uiq(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        convert_float_to_uint64(this, dst, src, fail);
    }

    pub unsafe fn cvttss2uiq_xmm_register(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        convert_float_to_uint64(this, dst, src, fail);
    }

    pub unsafe fn cvttss2ui(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        convert_float_to_uint32(this, dst, src, fail);
    }

    pub unsafe fn cvttss2ui_xmm_register(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        convert_float_to_uint32(this, dst, src, fail);
    }

    pub unsafe fn cmpeqss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcmpeqss(this as *mut Assembler, dst, src);
        } else {
            Assembler::cmpeqss(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn cmpeqsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vcmpeqsd(this as *mut Assembler, dst, src);
        } else {
            Assembler::cmpeqsd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn s256_not(this: *mut Self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        if use_avx10_1() {
            // 0x33 = ~src1 (independent of dst and src2).
            Assembler::vpternlogd_ymm_register(
                this as *mut Assembler,
                dst,
                src,
                src,
                0x33,
                OpMask::_0,
                MaskingType::Merging,
            );
            return;
        }
        if dst.base.base.eq(src.base.base) {
            Assembler::vpcmpeqd_ymm_register(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpxor_ymm_register(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::vpcmpeqd_ymm_register(this as *mut Assembler, dst, dst, dst);
            Assembler::vpxor_ymm_register(this as *mut Assembler, dst, dst, src);
        }
    }

    /// AVX10 path requires dst == mask.
    pub unsafe fn s256_select(
        this: *mut Self,
        dst: YMMRegister,
        mask: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        scratch: YMMRegister,
    ) {
        if use_avx10_1() {
            // 0xCA = dst ? src1 : src2,
            // so the destination must already hold the mask.
            let _cmp = cmp_eq_impl_ymm_register(dst, mask);
            rt::check!(_cmp, v8_fatal, c"dst == mask");
            Assembler::vpternlogd_ymm_register(
                this as *mut Assembler,
                dst,
                src1,
                src2,
                0xca,
                OpMask::_0,
                MaskingType::Merging,
            );
            return;
        }
        // v256.select = v256.or(v256.and(v1, c), v256.andnot(v2, c)).
        // pandn(x, y) = !x & y, so we have to flip the mask and input.
        Assembler::vpandn_ymm_register(this as *mut Assembler, scratch, mask, src2);
        Assembler::vpand_ymm_register(this as *mut Assembler, dst, src1, mask);
        Assembler::vpor_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }

    // ----------------------------------------------------------------------------
    // Smi tagging, untagging and tag detection.

    /// Returns a register holding the smi value. The register MUST NOT be
    /// modified. It may be the "smi 1 constant" register.
    pub unsafe fn get_smi_constant(this: *mut Self, source: TaggedSmi) -> Register {
        Self::move_smi(this, SCRATCH_REGISTER, source);
        SCRATCH_REGISTER
    }

    pub unsafe fn cmp(this: *mut Self, dst: Register, src: i32) {
        if src == 0 {
            Assembler::testl(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmpl(this as *mut Assembler, dst, Immediate::new(src));
        }
    }

    pub unsafe fn cmpq(this: *mut Self, dst: Register, src: i32) {
        if src == 0 {
            Assembler::testq_register_register(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmpq_register_immediate(this as *mut Assembler, dst, Immediate::new(src));
        }
    }

    pub unsafe fn cmpb(this: *mut Self, dst: Register, src: i32) {
        if src == 0 {
            Assembler::testb_register(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmpb(this as *mut Assembler, dst, Immediate::new(src));
        }
    }

    /// SIMD128
    pub unsafe fn i64x2_abs(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if use_avx10_1() {
            Assembler::vpabsq(this as *mut Assembler, dst, src);
            return;
        }
        SharedMacroAssemblerBase::i64x2_abs_pre_avx10(this as *mut SharedMacroAssemblerBase, dst, src, scratch);
    }

    pub unsafe fn i64x2_shr_s(this: *mut Self, dst: XMMRegister, src: XMMRegister, shift: u8, xmm_tmp: XMMRegister) {
        rt::dcheck!(64 > shift);
        if use_avx10_1() {
            Assembler::vpsraq_u8(this as *mut Assembler, dst, src, shift);
            return;
        }
        // DCHECK(xmm_tmp.is_valid());
        // DCHECK_NE(xmm_tmp, dst);
        // DCHECK_NE(xmm_tmp, src);
        SharedMacroAssemblerBase::i64x2_shr_s_pre_avx10(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            shift,
            xmm_tmp,
        );
    }

    pub unsafe fn i64x2_shr_s_register(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        shift: Register,
        xmm_tmp: XMMRegister,
        xmm_shift: XMMRegister,
        tmp_shift: Register,
    ) {
        // DCHECK(xmm_shift.is_valid());
        // DCHECK(tmp_shift.is_valid());
        // DCHECK_NE(xmm_shift, dst);
        // DCHECK_NE(xmm_shift, src);
        if use_avx10_1() {
            Self::move_register(this, tmp_shift, shift);
            SharedMacroAssemblerBase::and(this as *mut SharedMacroAssemblerBase, tmp_shift, Immediate::new(0x3F));
            SharedMacroAssemblerBase::movd(this as *mut SharedMacroAssemblerBase, xmm_shift, tmp_shift);
            Assembler::vpsraq(this as *mut Assembler, dst, src, xmm_shift);
            return;
        }
        // DCHECK(xmm_tmp.is_valid());
        // DCHECK_NE(xmm_tmp, dst);
        // DCHECK_NE(xmm_tmp, src);
        // DCHECK_NE(xmm_tmp, xmm_shift);
        SharedMacroAssemblerBase::i64x2_shr_s_pre_avx10_register(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            shift,
            xmm_tmp,
            xmm_shift,
            tmp_shift,
        );
    }

    pub unsafe fn i64x2_mul(
        this: *mut Self,
        dst: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if use_avx10_1() {
            Assembler::vpmullq(this as *mut Assembler, dst, lhs, rhs);
            return;
        }
        // DCHECK(tmp1.is_valid());
        // DCHECK(tmp2.is_valid());
        // DCHECK(!are_aliased(dst, tmp1, tmp2));
        // DCHECK(!are_aliased(lhs, tmp1, tmp2));
        // DCHECK(!are_aliased(rhs, tmp1, tmp2));
        SharedMacroAssemblerBase::i64x2_mul_pre_avx10(this as *mut SharedMacroAssemblerBase, dst, lhs, rhs, tmp1, tmp2);
    }

    pub unsafe fn i8x16_popcnt(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: Register,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if use_avx10_1() {
            Assembler::vpopcntb(this as *mut Assembler, dst, src);
            return;
        }
        // DCHECK(tmp1.is_valid());
        // DCHECK(tmp2.is_valid());
        // DCHECK(scratch.is_valid());
        // DCHECK(!are_aliased(dst, tmp1, tmp2));
        // DCHECK(!are_aliased(src, tmp1, tmp2));
        SharedMacroAssembler::i8x16_popcnt_pre_avx10(this as *mut SharedMacroAssembler, dst, src, tmp1, tmp2, scratch);
    }

    pub unsafe fn s128_not(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if use_avx10_1() {
            // 0x33 = ~src1 (independent of dst and src2).
            Assembler::vpternlogd(this as *mut Assembler, dst, src, src, 0x33, OpMask::_0, MaskingType::Merging);
            return;
        }
        SharedMacroAssemblerBase::s128_not_pre_avx10(this as *mut SharedMacroAssemblerBase, dst, src, scratch);
    }

    /// AVX10 and SSE paths require dst == mask.
    pub unsafe fn s128_select(
        this: *mut Self,
        dst: XMMRegister,
        mask: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        if use_avx10_1() {
            // 0xCA = dst ? src1 : src2,
            // so the destination must already hold the mask.
            let _cmp = cmp_eq_impl_xmm_register(dst, mask);
            rt::check!(_cmp, v8_fatal, c"dst == mask");
            Assembler::vpternlogd(this as *mut Assembler, dst, src1, src2, 0xca, OpMask::_0, MaskingType::Merging);
            return;
        }
        SharedMacroAssemblerBase::s128_select_pre_avx10(
            this as *mut SharedMacroAssemblerBase,
            dst,
            mask,
            src1,
            src2,
            scratch,
        );
    }

    /// SIMD256
    pub unsafe fn i64x4_mul(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        tmp1: YMMRegister,
        tmp2: YMMRegister,
    ) {
        if use_avx10_1() {
            Assembler::vpmullq_ymm_register(this as *mut Assembler, dst, lhs, rhs);
            return;
        }
        // DCHECK(tmp1.is_valid());
        // DCHECK(tmp2.is_valid());
        // DCHECK(!are_aliased(dst, tmp1, tmp2));
        // DCHECK(!are_aliased(lhs, tmp1, tmp2));
        // DCHECK(!are_aliased(rhs, tmp1, tmp2));
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        // 1. Multiply high dword of each qword of left with right.
        Assembler::vpsrlq_ymm_register_u8(this as *mut Assembler, tmp1, lhs, 32);
        Assembler::vpmuludq_ymm_register(this as *mut Assembler, tmp1, tmp1, rhs);
        // 2. Multiply high dword of each qword of right with left.
        Assembler::vpsrlq_ymm_register_u8(this as *mut Assembler, tmp2, rhs, 32);
        Assembler::vpmuludq_ymm_register(this as *mut Assembler, tmp2, tmp2, lhs);
        // 3. Add 1 and 2, then shift left by 32 (this is the high dword of result).
        Assembler::vpaddq_ymm_register(this as *mut Assembler, tmp2, tmp2, tmp1);
        Assembler::vpsllq_ymm_register_u8(this as *mut Assembler, tmp2, tmp2, 32);
        // 4. Multiply low dwords (this is the low dword of result).
        Assembler::vpmuludq_ymm_register(this as *mut Assembler, dst, lhs, rhs);
        // 5. Add 3 and 4.
        Assembler::vpaddq_ymm_register(this as *mut Assembler, dst, dst, tmp2);
    }

    pub unsafe fn i16x16_splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vpbroadcastw_ymm_register(this as *mut Assembler, dst, src);
    }

    pub unsafe fn i16x16_splat_register(this: *mut Self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vmovd(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastw_ymm_register(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn i32x8_splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vpbroadcastd_operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn i32x8_splat_register(this: *mut Self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vmovd(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastd_ymm_register(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn i64x4_splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vpbroadcastq_ymm_register(this as *mut Assembler, dst, src);
    }

    pub unsafe fn i64x4_splat_register(this: *mut Self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vmovq(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastq_ymm_register(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn i8x32_splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vpbroadcastb_ymm_register_operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn i8x32_splat_register(this: *mut Self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vmovd(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastb_ymm_register(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn f64x4_splat(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vbroadcastsd_xmm_register(this as *mut Assembler, dst, src);
    }

    pub unsafe fn f32x8_splat(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vbroadcastss_ymm_register_xmm_register(this as *mut Assembler, dst, src);
    }

    pub unsafe fn f16x8_splat(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Assembler::vcvtps2ph_xmm_register(this as *mut Assembler, dst, src, 0);
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpbroadcastw(this as *mut Assembler, dst, dst);
        } else {
            Assembler::vpshuflw(this as *mut Assembler, dst, dst, 0);
            Assembler::vpunpcklqdq(this as *mut Assembler, dst, dst, dst);
        }
    }

    pub unsafe fn f64x4_min(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vminpd_ymm_register(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vminpd_ymm_register(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vorpd_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordpd_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorpd_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vpsrlq_ymm_register_u8(this as *mut Assembler, dst, dst, 13);
        Assembler::vandnpd_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn f64x4_max(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vmaxpd_ymm_register(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vmaxpd_ymm_register(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vxorpd_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorpd_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vsubpd_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordpd_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vpsrlq_ymm_register_u8(this as *mut Assembler, dst, dst, 13);
        Assembler::vandnpd_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn f32x8_min(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vminps_ymm_register(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vminps_ymm_register(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vorps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vpsrld_ymm_register_u8(this as *mut Assembler, dst, dst, 10);
        Assembler::vandnps_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn f32x8_max(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vmaxps_ymm_register(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vmaxps_ymm_register(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vxorps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vsubps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vpsrld_ymm_register_u8(this as *mut Assembler, dst, dst, 10);
        Assembler::vandnps_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }
}

pub unsafe fn canonicalize_f16x8_nans(
    masm: *mut MacroAssembler,
    dst: XMMRegister,
    value: XMMRegister,
    scratch: XMMRegister,
) {
    Assembler::vpsllw_u8(masm as *mut Assembler, dst, value, 1);
    Assembler::vpsrlw_u8(masm as *mut Assembler, dst, dst, 1);
    Assembler::vpcmpeqw(masm as *mut Assembler, scratch, scratch, scratch);
    Assembler::vpsrlw_u8(masm as *mut Assembler, scratch, scratch, 11);
    Assembler::vpsllw_u8(masm as *mut Assembler, scratch, scratch, 10);
    Assembler::vpcmpgtw(masm as *mut Assembler, dst, dst, scratch);
    Assembler::vpor(masm as *mut Assembler, value, value, dst);
    Assembler::vpsrlw_u8(masm as *mut Assembler, dst, dst, 7);
    Assembler::vpandn(masm as *mut Assembler, dst, dst, value);
}

impl MacroAssembler {
    pub unsafe fn f16x8_min(
        this: *mut Self,
        dst: YMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        scratch: YMMRegister,
        scratch2: YMMRegister,
    ) {
        if use_avx10_1() {
            let xdst = dst.base;
            let xscratch = scratch.base;
            let xscratch2 = scratch2.base;
            Assembler::vminph(this as *mut Assembler, xscratch, lhs, rhs);
            Assembler::vminph(this as *mut Assembler, xdst, rhs, lhs);
            Assembler::vpor(this as *mut Assembler, xscratch, xscratch, xdst);
            canonicalize_f16x8_nans(this, xdst, xscratch, xscratch2);
            return;
        }
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, scratch, lhs);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, scratch2, rhs);
        // The minps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform minps in both orders, merge the results, and adjust.
        Assembler::vminps_ymm_register(this as *mut Assembler, dst, scratch, scratch2);
        Assembler::vminps_ymm_register(this as *mut Assembler, scratch, scratch2, scratch);
        // Propagate -0's and NaNs, which may be non-canonical.
        Assembler::vorps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        // Canonicalize NaNs by quieting and clearing the payload.
        Assembler::vcmpunordps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpsrld_ymm_register_u8(this as *mut Assembler, dst, dst, 10);
        } else {
            let xdst = dst.base;
            let xscratch2 = scratch2.base;
            Assembler::vextractf128(this as *mut Assembler, xscratch2, dst, 1);
            Assembler::vpsrld_u8(this as *mut Assembler, xdst, xdst, 10);
            Assembler::vpsrld_u8(this as *mut Assembler, xscratch2, xscratch2, 10);
            Assembler::vperm2f128(this as *mut Assembler, dst, dst, scratch2, 0x20);
        }
        Assembler::vandnps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vcvtps2ph(this as *mut Assembler, dst.base, dst, 0);
    }

    pub unsafe fn f16x8_max(
        this: *mut Self,
        dst: YMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        scratch: YMMRegister,
        scratch2: YMMRegister,
    ) {
        if use_avx10_1() {
            let xdst = dst.base;
            let xscratch = scratch.base;
            let xscratch2 = scratch2.base;
            Assembler::vmaxph(this as *mut Assembler, xscratch, lhs, rhs);
            Assembler::vmaxph(this as *mut Assembler, xdst, rhs, lhs);
            Assembler::vpxor(this as *mut Assembler, xdst, xdst, xscratch);
            Assembler::vpor(this as *mut Assembler, xscratch, xscratch, xdst);
            Assembler::vsubph(this as *mut Assembler, xscratch, xscratch, xdst);
            canonicalize_f16x8_nans(this, xdst, xscratch, xscratch2);
            return;
        }
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, scratch, lhs);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, scratch2, rhs);
        // The maxps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform maxps in both orders, merge the results, and adjust.
        Assembler::vmaxps_ymm_register(this as *mut Assembler, dst, scratch, scratch2);
        Assembler::vmaxps_ymm_register(this as *mut Assembler, scratch, scratch2, scratch);
        // Find discrepancies.
        Assembler::vxorps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        // Propagate NaNs, which may be non-canonical.
        Assembler::vorps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        // Propagate sign discrepancy and (subtle) quiet NaNs.
        Assembler::vsubps_ymm_register(this as *mut Assembler, scratch, scratch, dst);
        // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
        Assembler::vcmpunordps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpsrld_ymm_register_u8(this as *mut Assembler, dst, dst, 10);
        } else {
            let xdst = dst.base;
            let xscratch2 = scratch2.base;
            Assembler::vextractf128(this as *mut Assembler, xscratch2, dst, 1);
            Assembler::vpsrld_u8(this as *mut Assembler, xdst, xdst, 10);
            Assembler::vpsrld_u8(this as *mut Assembler, xscratch2, xscratch2, 10);
            Assembler::vperm2f128(this as *mut Assembler, dst, dst, scratch2, 0x20);
        }
        Assembler::vandnps_ymm_register(this as *mut Assembler, dst, dst, scratch);
        Assembler::vcvtps2ph(this as *mut Assembler, dst.base, dst, 0);
    }

    /// 1. Zero extend 4 packed 32-bit integers in src1 to 4 packed 64-bit integers
    /// in scratch
    /// 2. Zero extend 4 packed 32-bit integers in src2 to 4 packed 64-bit integers
    /// in dst
    /// 3. Multiply packed doubleword integers in scratch with dst, the extended zero
    /// are ignored
    pub unsafe fn i64x4_ext_mul(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Assembler::vpmovzxdq_ymm_register_xmm_register(this as *mut Assembler, scratch, src1);
        Assembler::vpmovzxdq_ymm_register_xmm_register(this as *mut Assembler, dst, src2);
        if is_signed {
            Assembler::vpmuldq_ymm_register(this as *mut Assembler, dst, scratch, dst);
        } else {
            Assembler::vpmuludq_ymm_register(this as *mut Assembler, dst, scratch, dst);
        }
    }

    /// 1. Extend 8 packed 16-bit integers in src1 to 8 packed 32-bit integers in
    /// scratch
    /// 2. Extend 8 packed 16-bit integers in src2 to 8 packed 32-bit integers in dst
    /// 3. Multiply the packed doubleword integers in scratch and dst and store the
    /// low 32 bits of each product in dst.
    pub unsafe fn i32x8_ext_mul(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        if is_signed {
            Assembler::vpmovsxwd_ymm_register_xmm_register(this as *mut Assembler, scratch, src1);
        } else {
            Assembler::vpmovzxwd_ymm_register_xmm_register(this as *mut Assembler, scratch, src1);
        }
        if is_signed {
            Assembler::vpmovsxwd_ymm_register_xmm_register(this as *mut Assembler, dst, src2);
        } else {
            Assembler::vpmovzxwd_ymm_register_xmm_register(this as *mut Assembler, dst, src2);
        }
        Assembler::vpmulld_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn i16x16_ext_mul(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        if is_signed {
            Assembler::vpmovsxbw_ymm_register_xmm_register(this as *mut Assembler, scratch, src1);
        } else {
            Assembler::vpmovzxbw_ymm_register_xmm_register(this as *mut Assembler, scratch, src1);
        }
        if is_signed {
            Assembler::vpmovsxbw_ymm_register_xmm_register(this as *mut Assembler, dst, src2);
        } else {
            Assembler::vpmovzxbw_ymm_register_xmm_register(this as *mut Assembler, dst, src2);
        }
        Assembler::vpmullw_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn i32x8_ext_add_pairwise_i16x16_s(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Self::move_xmm_register_u32(this, scratch.base, 1);
        Assembler::vpbroadcastw_ymm_register(this as *mut Assembler, scratch, scratch);
        // vpmaddwd multiplies signed words in src and op, producing
        // signed doublewords, then adds pairwise.
        // src = |l0|l1|...|l14|l15|
        // dst = |l0*1+l1*1|l2*1+l3*1|...|l14*1+l15*1|
        Assembler::vpmaddwd_ymm_register(this as *mut Assembler, dst, src, scratch);
    }

    pub unsafe fn i32x8_ext_add_pairwise_i16x16_u(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        // src = |l0|l1|...l14|l15|
        // scratch = |0|l0|0|l2|...|0|l14|
        Assembler::vpsrld_ymm_register_u8(this as *mut Assembler, scratch, src, 16);
        // dst = |0|l1|0|l3|...|0|l15|
        Assembler::vpblendw_ymm_register(this as *mut Assembler, dst, src, scratch, 0xAA);
        Assembler::vpaddd_ymm_register(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn i16x16_ext_add_pairwise_i8x32_s(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Self::move_xmm_register_u32(this, scratch.base, 1);
        Assembler::vpbroadcastb_ymm_register(this as *mut Assembler, scratch, scratch);
        // pmaddubsw treats the first operand as unsigned, so scratch here should
        // be first operand
        // src = |l0|l1|...|l34|l35|
        // dst = |l0*1+l1*1|l2*1+l3*1|...|l34*1+l35*1|
        Assembler::vpmaddubsw_ymm_register(this as *mut Assembler, dst, scratch, src);
    }

    pub unsafe fn i16x16_ext_add_pairwise_i8x32_u(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        Self::move_xmm_register_u32(this, scratch.base, 1);
        Assembler::vpbroadcastb_ymm_register(this as *mut Assembler, scratch, scratch);
        Assembler::vpmaddubsw_ymm_register(this as *mut Assembler, dst, src, scratch);
    }

    pub unsafe fn i32x8_s_convert_f32x8(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        tmp: YMMRegister,
        scratch: Register,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        let int32_overflow_as_float = Self::external_reference_as_operand_external_reference(
            this,
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float(),
            scratch,
        );
        // This algorithm works by:
        // 1. lanes with NaNs are zero-ed
        // 2. lanes ge than 2147483648.0f (MAX_INT32+1) set to 0xffff'ffff
        // 3. cvttps2dq sets all out of range lanes to 0x8000'0000
        //   a. correct for underflows (< MIN_INT32)
        //   b. wrong for overflow, and we know which lanes overflow from 2.
        // 4. adjust for 3b by xor-ing 2 and 3
        //   a. 0x8000'0000 xor 0xffff'ffff = 0x7fff'ffff (MAX_INT32)
        Assembler::vcmpeqps_ymm_register(this as *mut Assembler, tmp, src, src);
        Assembler::vandps_ymm_register(this as *mut Assembler, dst, src, tmp);
        Assembler::vcmpgeps_ymm_register_operand(this as *mut Assembler, tmp, src, int32_overflow_as_float);
        Assembler::vcvttps2dq_ymm_register(this as *mut Assembler, dst, dst);
        Assembler::vpxor_ymm_register(this as *mut Assembler, dst, dst, tmp);
    }

    pub unsafe fn i16x8_s_convert_f16x8(
        this: *mut Self,
        dst: YMMRegister,
        src: XMMRegister,
        tmp: YMMRegister,
        scratch: Register,
    ) {
        let op = Self::external_reference_as_operand_external_reference(
            this,
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float(),
            scratch,
        );
        // Convert source f16 to f32.
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, dst, src);
        // Compare it to itself, NaNs are turn to 0s because don't equal to itself.
        Assembler::vcmpeqps_ymm_register(this as *mut Assembler, tmp, dst, dst);
        // Reset NaNs.
        Assembler::vandps_ymm_register(this as *mut Assembler, dst, dst, tmp);
        // Detect positive Infinity as an overflow above MAX_INT32.
        Assembler::vcmpgeps_ymm_register_operand(this as *mut Assembler, tmp, dst, op);
        // Convert f32 to i32.
        Assembler::vcvttps2dq_ymm_register(this as *mut Assembler, dst, dst);
        // cvttps2dq sets all out of range lanes to 0x8000'0000,
        // but as soon as source values are result of conversion from f16,
        // and so less than MAX_INT32, only +Infinity is an issue.
        // Convert all infinities to MAX_INT32 and let vpackssdw
        // clamp it to MAX_INT16 later.
        // 0x8000'0000 xor 0xffff'ffff(from 2 steps before) = 0x7fff'ffff (MAX_INT32)
        Assembler::vxorps_ymm_register(this as *mut Assembler, dst, dst, tmp);
        // We now have 8 i32 values in {dst}: 4 in the lower 128 bits and 4 in the
        // upper 128 bits. Extract the upper 128 bits into {xtmp} and pack all 8
        // values into {xdst} as saturated i16s.
        let xdst = dst.base;
        let xtmp = tmp.base;
        Assembler::vextractf128(this as *mut Assembler, xtmp, dst, 1);
        Assembler::vpackssdw(this as *mut Assembler, xdst, xdst, xtmp);
    }

    pub unsafe fn i16x8_trunc_f16x8_u(this: *mut Self, dst: YMMRegister, src: XMMRegister, tmp: YMMRegister) {
        let op = Self::external_reference_as_operand_external_reference(
            this,
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float(),
            SCRATCH_REGISTER,
        );
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, dst, src);
        // NAN->0, negative->0.
        Assembler::vxorps_ymm_register(this as *mut Assembler, tmp, tmp, tmp);
        Assembler::vmaxps_ymm_register(this as *mut Assembler, dst, dst, tmp);
        // Detect positive Infinity as an overflow above MAX_INT32.
        Assembler::vcmpgeps_ymm_register_operand(this as *mut Assembler, tmp, dst, op);
        // Convert to int.
        Assembler::vcvttps2dq_ymm_register(this as *mut Assembler, dst, dst);
        // cvttps2dq sets all out of range lanes to 0x8000'0000,
        // but as soon as source values are result of conversion from f16,
        // and so less than MAX_INT32, only +Infinity is an issue.
        // Convert all infinities to MAX_INT32 and let vpackusdw
        // clamp it to MAX_INT16 later.
        // 0x8000'0000 xor 0xffff'ffff(from 2 steps before) = 0x7fff'ffff (MAX_INT32)
        Assembler::vxorps_ymm_register(this as *mut Assembler, dst, dst, tmp);
        let xdst = dst.base;
        let xtmp = tmp.base;
        Assembler::vextractf128(this as *mut Assembler, xtmp, dst, 1);
        Assembler::vpackusdw(this as *mut Assembler, xdst, xdst, xtmp);
    }

    pub unsafe fn f16x8_s_convert_i16x8(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: YMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpmovsxwd_ymm_register_xmm_register(this as *mut Assembler, tmp, src);
        } else {
            let xtmp = tmp.base;
            Assembler::vpshufd(this as *mut Assembler, xtmp, src, 0x4E);
            Assembler::vpmovsxwd(this as *mut Assembler, dst, src);
            Assembler::vpmovsxwd(this as *mut Assembler, xtmp, xtmp);
            Assembler::vperm2f128(
                this as *mut Assembler,
                tmp,
                YMMRegister::from_code(dst.base.code() as i32),
                tmp,
                0x20,
            );
        }
        Assembler::vcvtdq2ps_ymm_register(this as *mut Assembler, tmp, tmp);
        Assembler::vcvtps2ph(this as *mut Assembler, dst, tmp, 0);
    }

    pub unsafe fn f16x8_u_convert_i16x8(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: YMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            Assembler::vpmovzxwd_ymm_register_xmm_register(this as *mut Assembler, tmp, src);
        } else {
            let xtmp = tmp.base;
            Assembler::vpshufd(this as *mut Assembler, xtmp, src, 0x4E);
            Assembler::vpmovzxwd(this as *mut Assembler, dst, src);
            Assembler::vpmovzxwd(this as *mut Assembler, xtmp, xtmp);
            Assembler::vperm2f128(
                this as *mut Assembler,
                tmp,
                YMMRegister::from_code(dst.base.code() as i32),
                tmp,
                0x20,
            );
        }
        Assembler::vcvtdq2ps_ymm_register(this as *mut Assembler, tmp, tmp);
        Assembler::vcvtps2ph(this as *mut Assembler, dst, tmp, 0);
    }

    pub unsafe fn f16x8_qfma(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: YMMRegister,
        tmp2: YMMRegister,
    ) {
        // DCHECK(!are_aliased(tmp, tmp2, dst));
        // DCHECK(!are_aliased(XMMRegister{tmp}, XMMRegister{tmp2}, src1));
        // DCHECK(!are_aliased(XMMRegister{tmp}, XMMRegister{tmp2}, src2));
        // DCHECK(!are_aliased(XMMRegister{tmp}, XMMRegister{tmp2}, src3));
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, tmp, src1);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, tmp2, src2);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, dst, src3);
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            Assembler::vfmadd231ps_ymm_register(this as *mut Assembler, dst, tmp, tmp2);
        } else {
            Assembler::vmulps_ymm_register(this as *mut Assembler, tmp, tmp, tmp2);
            Assembler::vaddps_ymm_register(this as *mut Assembler, dst, tmp, dst);
        }
        Assembler::vcvtps2ph(this as *mut Assembler, dst.base, dst, 0);
    }

    pub unsafe fn f16x8_qfms(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: YMMRegister,
        tmp2: YMMRegister,
    ) {
        // DCHECK(!are_aliased(tmp, tmp2, dst));
        // DCHECK(!are_aliased(XMMRegister{tmp}, XMMRegister{tmp2}, src1));
        // DCHECK(!are_aliased(XMMRegister{tmp}, XMMRegister{tmp2}, src2));
        // DCHECK(!are_aliased(XMMRegister{tmp}, XMMRegister{tmp2}, src3));
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, tmp, src1);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, tmp2, src2);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, dst, src3);
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            Assembler::vfnmadd231ps_ymm_register(this as *mut Assembler, dst, tmp, tmp2);
        } else {
            Assembler::vmulps_ymm_register(this as *mut Assembler, tmp, tmp, tmp2);
            Assembler::vsubps_ymm_register(this as *mut Assembler, dst, dst, tmp);
        }
        Assembler::vcvtps2ph(this as *mut Assembler, dst.base, dst, 0);
    }

    pub unsafe fn f32x8_qfma(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.base.eq(src1.base.base) {
                Assembler::vfmadd132ps_ymm_register(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.eq(src2.base.base) {
                Assembler::vfmadd213ps_ymm_register(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.eq(src3.base.base) {
                Assembler::vfmadd231ps_ymm_register(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_ymm_register(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213ps_ymm_register(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulps_ymm_register(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddps_ymm_register(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulps(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.ne(src3.base.base) {
                Assembler::movaps(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::addps(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn f32x8_qfms(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.base.eq(src1.base.base) {
                Assembler::vfnmadd132ps_ymm_register(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.eq(src2.base.base) {
                Assembler::vfnmadd213ps_ymm_register(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.eq(src3.base.base) {
                Assembler::vfnmadd231ps_ymm_register(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_ymm_register(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213ps_ymm_register(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulps_ymm_register(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubps_ymm_register(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulps(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.ne(src3.base.base) {
                Assembler::movaps(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::subps(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn f64x4_qfma(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.base.eq(src1.base.base) {
                Assembler::vfmadd132pd_ymm_register(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.eq(src2.base.base) {
                Assembler::vfmadd213pd_ymm_register(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.eq(src3.base.base) {
                Assembler::vfmadd231pd_ymm_register(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_ymm_register(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213pd_ymm_register(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulpd_ymm_register(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddpd_ymm_register(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulpd(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.ne(src3.base.base) {
                Assembler::movaps(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::addpd(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn f64x4_qfms(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.base.base.eq(src1.base.base) {
                Assembler::vfnmadd132pd_ymm_register(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.eq(src2.base.base) {
                Assembler::vfnmadd213pd_ymm_register(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.eq(src3.base.base) {
                Assembler::vfnmadd231pd_ymm_register(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_ymm_register(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213pd_ymm_register(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulpd_ymm_register(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubpd_ymm_register(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulpd(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.ne(src3.base.base) {
                Assembler::movaps(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::subpd(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn i32x8_dot_i8x32_i7x32_add_s(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        scratch: YMMRegister,
        splat_reg: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        // It's guaranteed in instruction selector
        // DCHECK_EQ(dst, src3);
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8) {
            Assembler::vpdpbssd_ymm_register(this as *mut Assembler, dst, src2, src1);
            return;
        } else if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            Assembler::vpdpbusd_ymm_register(this as *mut Assembler, dst, src2, src1);
            return;
        }
        // DCHECK_NE(scratch, splat_reg);
        // splat_reg = i16x16.splat(1)
        Assembler::vpcmpeqd_ymm_register(this as *mut Assembler, splat_reg, splat_reg, splat_reg);
        Assembler::vpsrlw_ymm_register_u8(this as *mut Assembler, splat_reg, splat_reg, 15);
        Assembler::vpmaddubsw_ymm_register(this as *mut Assembler, scratch, src2, src1);
        Assembler::vpmaddwd_ymm_register(this as *mut Assembler, scratch, splat_reg, scratch);
        Assembler::vpaddd_ymm_register(this as *mut Assembler, dst, src3, scratch);
    }

    pub unsafe fn i32x8_trunc_f32x8_u(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch1: YMMRegister,
        scratch2: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        // NAN->0, negative->0.
        Assembler::vpxor_ymm_register(this as *mut Assembler, scratch1, scratch1, scratch1);
        Assembler::vmaxps_ymm_register(this as *mut Assembler, dst, src, scratch1);
        // scratch1: float representation of max_signed.
        Assembler::vpcmpeqd_ymm_register(this as *mut Assembler, scratch1, scratch1, scratch1);
        Assembler::vpsrld_ymm_register_u8(this as *mut Assembler, scratch1, scratch1, 1); // 0x7fffffff
        Assembler::vcvtdq2ps_ymm_register(this as *mut Assembler, scratch1, scratch1); // 0x4f000000
        // scratch2: convert (src-max_signed).
        // Set positive overflow lanes to 0x7FFFFFFF.
        // Set negative lanes to 0.
        Assembler::vsubps_ymm_register(this as *mut Assembler, scratch2, dst, scratch1);
        Assembler::vcmpleps_ymm_register(this as *mut Assembler, scratch1, scratch1, scratch2);
        Assembler::vcvttps2dq_ymm_register(this as *mut Assembler, scratch2, scratch2);
        Assembler::vpxor_ymm_register(this as *mut Assembler, scratch2, scratch2, scratch1);
        Assembler::vpxor_ymm_register(this as *mut Assembler, scratch1, scratch1, scratch1);
        Assembler::vpmaxsd_ymm_register(this as *mut Assembler, scratch2, scratch2, scratch1);
        // Convert to int. Overflow lanes above max_signed will be 0x80000000.
        Assembler::vcvttps2dq_ymm_register(this as *mut Assembler, dst, dst);
        // Add (src-max_signed) for overflow lanes.
        Assembler::vpaddd_ymm_register(this as *mut Assembler, dst, dst, scratch2);
    }

    pub unsafe fn negpd(this: *mut Self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        if dst.base.base.eq(src.base.base) {
            Assembler::vpcmpeqq_ymm_register(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpsllq_ymm_register_u8(this as *mut Assembler, scratch, scratch, 63);
            Assembler::vpxor_ymm_register(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::vpcmpeqq_ymm_register(this as *mut Assembler, dst, dst, dst);
            Assembler::vpsllq_ymm_register_u8(this as *mut Assembler, dst, dst, 63);
            Assembler::vpxor_ymm_register(this as *mut Assembler, dst, dst, src);
        }
    }

    pub unsafe fn negps(this: *mut Self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        if dst.base.base.eq(src.base.base) {
            Assembler::vpcmpeqd_ymm_register(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpslld_ymm_register_u8(this as *mut Assembler, scratch, scratch, 31);
            Assembler::vpxor_ymm_register(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::vpcmpeqd_ymm_register(this as *mut Assembler, dst, dst, dst);
            Assembler::vpslld_ymm_register_u8(this as *mut Assembler, dst, dst, 31);
            Assembler::vpxor_ymm_register(this as *mut Assembler, dst, dst, src);
        }
    }

    // ---------------------------------------------------------------------------
    // Conversions between tagged smi values and non-tagged integer values.

    /// Tag an word-size value. The result must be known to be a valid smi value.
    pub unsafe fn smi_tag(this: *mut Self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        rt::dcheck!(Self::SMI_SHIFT == 1);
        Assembler::addl(this as *mut Assembler, reg, reg);
    }

    /// Requires dst != src
    pub unsafe fn smi_tag_with_src(this: *mut Self, dst: Register, src: Register) {
        if dst.base.ne(src.base) {
            Assembler::movl(this as *mut Assembler, dst, src);
        }
        Self::smi_tag(this, dst);
    }

    /// Convert smi to word-size sign-extended value.
    pub unsafe fn smi_untag(this: *mut Self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        // TODO(v8:7703): Is there a way to avoid this sign extension when pointer
        // compression is enabled?
        Assembler::sarl_register(this as *mut Assembler, reg, Immediate::new(Self::SMI_SHIFT));
        Assembler::movsxlq(this as *mut Assembler, reg, reg);
    }

    pub unsafe fn smi_untag_unsigned(this: *mut Self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        // This check doesn't make sense for sandbox testing since this value
        // might be legitimately corrupted.
        Assembler::shrl_register(this as *mut Assembler, reg, Immediate::new(Self::SMI_SHIFT));
    }

    /// Requires dst != src
    pub unsafe fn smi_untag_with_src(this: *mut Self, dst: Register, src: Register) {
        // DCHECK(dst != src);
        Assembler::movsxlq(this as *mut Assembler, dst, src);
        // TODO(v8:7703): Call smi_untag(reg) if we can find a way to avoid the extra
        // mov when pointer compression is enabled.
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        Assembler::sarq_register(this as *mut Assembler, dst, Immediate::new(Self::SMI_SHIFT));
    }

    pub unsafe fn smi_untag_with_src_operand(this: *mut Self, dst: Register, src: Operand) {
        if smi_values_are32_bits() {
            // Sign extend to 64-bit.
            Assembler::movsxlq_operand(this as *mut Assembler, dst, {
                rt::local!(v = Operand::construct_with_operand(src, Self::SMI_SHIFT / BITS_PER_BYTE));
                *v
            });
        } else {
            rt::dcheck!(smi_values_are31_bits());
            Assembler::movsxlq_operand(this as *mut Assembler, dst, src);
            Assembler::sarq_register(this as *mut Assembler, dst, Immediate::new(Self::SMI_SHIFT));
        }
    }

    pub unsafe fn smi_untag_unsigned_with_src(this: *mut Self, dst: Register, src: Operand) {
        if smi_values_are32_bits() {
            // Zero extend to 64-bit.
            Assembler::movl::<_, Operand>(this as *mut Assembler, dst, {
                rt::local!(v = Operand::construct_with_operand(src, Self::SMI_SHIFT / BITS_PER_BYTE));
                *v
            });
        } else {
            rt::dcheck!(smi_values_are31_bits());
            Assembler::movl(this as *mut Assembler, dst, src);
            // This check doesn't make sense for sandbox testing since this value
            // might be legitimately corrupted.
            Assembler::shrl_register(this as *mut Assembler, dst, Immediate::new(Self::SMI_SHIFT));
        }
    }

    /// Convert smi to 32-bit value.
    pub unsafe fn smi_to_int32(this: *mut Self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        Assembler::sarl_register(this as *mut Assembler, reg, Immediate::new(Self::SMI_SHIFT));
    }

    pub unsafe fn smi_to_int32_with_src(this: *mut Self, dst: Register, src: Register) {
        if dst.base.ne(src.base) {
            Assembler::mov_tagged(this as *mut Assembler, dst, src);
        }
        Self::smi_to_int32(this, dst);
    }

    /// Simple comparison of smis.  Both sides must be known smis to use these,
    /// otherwise use Cmp.
    pub unsafe fn smi_compare(this: *mut Self, smi1: Register, smi2: Register) {
        Assembler::cmp_tagged(this as *mut Assembler, smi1, smi2);
    }

    pub unsafe fn smi_compare_smi(this: *mut Self, dst: Register, src: TaggedSmi) { Self::cmp_smi(this, dst, src); }

    pub unsafe fn cmp_smi(this: *mut Self, dst: Register, src: TaggedSmi) {
        if src.value() == 0 {
            Assembler::test_tagged(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmp_tagged(this as *mut Assembler, dst, Immediate::from_smi(src));
        }
    }

    pub unsafe fn smi_compare_operand(this: *mut Self, dst: Register, src: Operand) {
        Assembler::cmp_tagged(this as *mut Assembler, dst, src);
    }

    pub unsafe fn smi_compare_operand_operand(this: *mut Self, dst: Operand, src: Register) {
        Assembler::cmp_tagged(this as *mut Assembler, dst, src);
    }

    pub unsafe fn smi_compare_operand_operand_smi(this: *mut Self, dst: Operand, src: TaggedSmi) {
        if smi_values_are32_bits() {
            Assembler::cmpl::<Operand, _>(
                this as *mut Assembler,
                {
                    rt::local!(v = Operand::construct_with_operand(dst, Self::SMI_SHIFT / BITS_PER_BYTE));
                    *v
                },
                Immediate::new(src.value()),
            );
        } else {
            rt::dcheck!(smi_values_are31_bits());
            Assembler::cmpl(this as *mut Assembler, dst, Immediate::from_smi(src));
        }
    }

    pub unsafe fn cmp_operand(this: *mut Self, dst: Operand, src: TaggedSmi) {
        // The Operand cannot use the smi register.
        let smi_reg = Self::get_smi_constant(this, src);
        rt::dcheck!(!Operand::address_uses_register(&raw const dst, smi_reg));
        Assembler::cmp_tagged(this as *mut Assembler, dst, smi_reg);
    }

    /// This can be used in testing to ensure we never rely on what is in the
    /// unused smi bits.
    pub unsafe fn clobber_decompressed_smi_bits(this: *mut Self, src: Register) {
        Assembler::rolq_register(this as *mut Assembler, src, Immediate::new(ROT_TO_UNUSED));
        Assembler::xorq_register_immediate(this as *mut Assembler, src, Immediate::new(CLOBBER_MASK as i32));
        Assembler::rorq_register(this as *mut Assembler, src, Immediate::new(ROT_TO_UNUSED));
    }
}

pub const CLOBBER_MASK: u32 = 0x515151;

pub const ROT_TO_UNUSED: i32 = 64 - SMI_SHIFT_SIZE - SMI_TAG_SIZE - SMI_VALUE_SIZE;

impl MacroAssembler {
    /// Functions performing a check on a known or potential smi. Returns
    /// a condition that is satisfied if the check is successful.
    pub unsafe fn check_smi(this: *mut Self, src: Register) -> Condition {
        const { assert!(SMI_TAG == 0) };
        Assembler::testb_immediate(this as *mut Assembler, src, Immediate::new(SMI_TAG_MASK as i32));
        Condition::ZERO
    }

    pub unsafe fn check_smi_operand(this: *mut Self, src: Operand) -> Condition {
        const { assert!(SMI_TAG == 0) };
        Assembler::testb_operand(this as *mut Assembler, src, Immediate::new(SMI_TAG_MASK as i32));
        Condition::ZERO
    }

    // Test-and-jump functions. Typically combines a check function
    // above with a conditional jump.

    /// Jump to label if the value is a tagged smi.
    pub unsafe fn jump_if_smi(this: *mut Self, src: Register, on_smi: *mut Label, near_jump: LabelDistance) {
        let smi = Self::check_smi(this, src);
        Assembler::j(this as *mut Assembler, smi, on_smi, near_jump);
    }

    /// Jump to label if the value is not a tagged smi.
    pub unsafe fn jump_if_not_smi(this: *mut Self, src: Register, on_not_smi: *mut Label, near_jump: LabelDistance) {
        let smi = Self::check_smi(this, src);
        Assembler::j(this as *mut Assembler, negate_condition(smi), on_not_smi, near_jump);
    }

    /// Jump to label if the value is not a tagged smi.
    pub unsafe fn jump_if_not_smi_operand(
        this: *mut Self,
        src: Operand,
        on_not_smi: *mut Label,
        near_jump: LabelDistance,
    ) {
        let smi = Self::check_smi_operand(this, src);
        Assembler::j(this as *mut Assembler, negate_condition(smi), on_not_smi, near_jump);
    }

    // Operations on tagged smi values.

    // Smis represent a subset of integers. The subset is always equivalent to
    // a two's complement interpretation of a fixed number of bits.

    /// Add an integer constant to a tagged smi, giving a tagged smi as result.
    /// No overflow testing on the result is done.
    pub unsafe fn smi_add_constant(this: *mut Self, dst: Operand, constant: TaggedSmi) {
        if constant.value() != 0 {
            if smi_values_are32_bits() {
                Assembler::addl::<Operand, _>(
                    this as *mut Assembler,
                    {
                        rt::local!(v = Operand::construct_with_operand(dst, Self::SMI_SHIFT / BITS_PER_BYTE));
                        *v
                    },
                    Immediate::new(constant.value()),
                );
            } else if TAGGED_SIZE == INT64_SIZE {
                // Sign-extend value after addition
                Assembler::movl(this as *mut Assembler, SCRATCH_REGISTER, dst);
                Assembler::addl(this as *mut Assembler, SCRATCH_REGISTER, Immediate::from_smi(constant));
                Assembler::movsxlq(this as *mut Assembler, SCRATCH_REGISTER, SCRATCH_REGISTER);
                Assembler::movq_register(this as *mut Assembler, dst, SCRATCH_REGISTER);
            } else {
                rt::dcheck!(TAGGED_SIZE == INT32_SIZE);
                Assembler::addl(this as *mut Assembler, dst, Immediate::from_smi(constant));
            }
        }
    }

    // Specialized operations

    /// Converts, if necessary, a smi to a combination of number and
    /// multiplier to be used as a scaled index.
    /// The src register contains a *positive* smi value. The shift is the
    /// power of two to multiply the index value by (e.g. to index by
    /// smi-value * SYSTEM_POINTER_SIZE, pass the smi and SYSTEM_POINTER_SIZE_LOG2).
    /// The returned index register may be either src or dst, depending
    /// on what is most efficient. If src and dst are different registers,
    /// src is always unchanged.
    pub unsafe fn smi_to_index(this: *mut Self, dst: Register, src: Register, shift: i32) -> SmiIndex {
        if smi_values_are32_bits() {
            // DCHECK(is_uint6(shift));
            // There is a possible optimization if shift is in the range 60-63, but that
            // will (and must) never happen.
            if dst.base.ne(src.base) {
                Assembler::movq(this as *mut Assembler, dst, src);
            }
            if shift < Self::SMI_SHIFT {
                Assembler::sarq_register(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(Self::SMI_SHIFT.wrapping_sub(shift)),
                );
            } else {
                Assembler::shlq_register(this as *mut Assembler, dst, Immediate::new(shift - Self::SMI_SHIFT));
            }
            SmiIndex::new(dst, ScaleFactor::Times1)
        } else {
            rt::dcheck!(smi_values_are31_bits());
            // We have to sign extend the index register to 64-bit as the SMI might
            // be negative.
            Assembler::movsxlq(this as *mut Assembler, dst, src);
            if shift < Self::SMI_SHIFT {
                Assembler::sarq_register(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(Self::SMI_SHIFT.wrapping_sub(shift)),
                );
            } else if shift != Self::SMI_SHIFT {
                if shift - Self::SMI_SHIFT <= ScaleFactor::Times8 as i32 {
                    return SmiIndex::new(dst, ScaleFactor::from_raw((shift - Self::SMI_SHIFT) as i8));
                }
                Assembler::shlq_register(this as *mut Assembler, dst, Immediate::new(shift - Self::SMI_SHIFT));
            }
            SmiIndex::new(dst, ScaleFactor::Times1)
        }
    }

    /// Caution: if {reg} is a 32-bit negative int, it should be sign-extended to
    /// 64-bit before calling this function.
    pub unsafe fn switch(
        this: *mut Self,
        scratch: Register,
        reg: Register,
        case_value_base: i32,
        labels: *mut *mut Label,
        num_labels: i32,
    ) {
        let table = scratch;
        let mut fallthrough = Label::new();
        let mut jump_table = Label::new();
        if case_value_base != 0 {
            Assembler::subq_ps_immediate(this as *mut Assembler, reg, Immediate::new(case_value_base));
        }
        Assembler::cmpq_register_immediate(this as *mut Assembler, reg, Immediate::new(num_labels));
        Assembler::j(this as *mut Assembler, Condition::AboveEqual, &raw mut fallthrough, LabelDistance::Far);
        Assembler::leaq(this as *mut Assembler, table, Operand::new(&raw mut jump_table, 0));
        Assembler::jmp_operand(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(table, reg, ScaleFactor::Times8, 0));
                *v
            },
            false,
        );
        // Emit the jump table inline, under the assumption that it's not too big.
        Assembler::align(this as *mut Assembler, SYSTEM_POINTER_SIZE);
        Assembler::bind(this as *mut Assembler, &raw mut jump_table);
        for i in 0..num_labels {
            Assembler::dq_label(this as *mut Assembler, *labels.offset(i as isize));
        }
        Assembler::bind(this as *mut Assembler, &raw mut fallthrough);
    }

    pub unsafe fn push_smi(this: *mut Self, source: TaggedSmi) {
        let smi = source.base.ptr() as isize;
        if is_int32(smi) {
            Self::push_immediate(this, Immediate::new(smi as i32));
            return;
        }
        let first_byte_set = (count_trailing_zeros64(smi as usize) / 8) as i32;
        let last_byte_set = (63u32.wrapping_sub(count_leading_zeros64(smi as usize)) / 8) as i32;
        if first_byte_set == last_byte_set {
            // This sequence has only 7 bytes, compared to the 12 bytes below.
            Self::push_immediate(this, Immediate::new(0));
            Assembler::movb_operand_immediate(
                this as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, first_byte_set));
                    *v
                },
                Immediate::new(smi.wrapping_shr(8i32.wrapping_mul(first_byte_set) as u32) as i8 as i32),
            );
            return;
        }
        let constant = Self::get_smi_constant(this, source);
        Self::push_register(this, constant);
    }
}

rt::forward!(MacroAssembler as Push<TaggedSmi>: push(this: *mut Self, source: TaggedSmi) = Self::push_smi);

impl MacroAssembler {
    // ----------------------------------------------------------------------------

    pub unsafe fn move_smi(this: *mut Self, dst: Register, source: TaggedSmi) {
        const { assert!(SMI_TAG == 0) };
        let value = source.value();
        if value == 0 {
            Assembler::xorl_register(this as *mut Assembler, dst, dst);
        } else if smi_values_are32_bits() {
            Self::move_usize(this, dst, source.base.ptr(), RelocInfoMode::NO_INFO);
        } else {
            let uvalue = source.base.ptr() as u32;
            Self::move_(this, dst, uvalue as isize);
        }
    }

    pub unsafe fn move_operand_isize(this: *mut Self, dst: Operand, x: isize) {
        if is_int32(x) {
            Assembler::movq_immediate_operand(this as *mut Assembler, dst, Immediate::new(x as i32));
        } else {
            Self::move_(this, SCRATCH_REGISTER, x);
            Assembler::movq_register(this as *mut Assembler, dst, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn move_external_reference(this: *mut Self, dst: Register, ext: ExternalReference) {
        // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
        // non-isolate-independent code. In many cases it might be cheaper than
        // embedding the relocatable value.
        if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
            if ext.is_isolate_field_id() {
                Assembler::leaq(this as *mut Assembler, dst, {
                    rt::local!(
                        v = Operand::construct(
                            ROOT_REGISTER,
                            ExternalReference::offset_from_root_register(&raw const ext)
                        )
                    );
                    *v
                });
                return;
            } else if (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code {
                MacroAssemblerBase::indirect_load_external_reference(this as *mut MacroAssemblerBase, dst, ext);
                return;
            }
        }
        // External references should not get created with IDs if
        // `!root_array_available()`.
        check!(!ext.is_isolate_field_id(), c"!ext.IsIsolateFieldId()");
        Assembler::movq(
            this as *mut Assembler,
            dst,
            Immediate64::new_usize(ExternalReference::address(&raw const ext), RelocInfoMode::EXTERNAL_REFERENCE),
        );
    }

    /// Move if the registers are not identical.
    pub unsafe fn move_register(this: *mut Self, dst: Register, src: Register) {
        if dst.base.ne(src.base) {
            Assembler::movq(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn move_operand_register(this: *mut Self, dst: Register, src: Operand) {
        Assembler::movq_operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn move_immediate(this: *mut Self, dst: Register, src: Immediate) {
        if matches!(src.rmode(), RelocInfoMode::NO_INFO) {
            Self::move_(this, dst, src.value() as isize);
        } else {
            Assembler::movl(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn move_2_xmm_registers(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.ne(src.base) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    /// Move src0 to dst0 and src1 to dst1, handling possible overlaps.
    pub unsafe fn move_pair(this: *mut Self, dst0: Register, src0: Register, dst1: Register, src1: Register) {
        if dst0.base.ne(src1.base) {
            // Normal case: Writing to dst0 does not destroy src1.
            Self::move_register(this, dst0, src0);
            Self::move_register(this, dst1, src1);
        } else if dst1.base.ne(src0.base) {
            // Only dst0 and src1 are the same register,
            // but writing to dst1 does not destroy src0.
            Self::move_register(this, dst1, src1);
            Self::move_register(this, dst0, src0);
        } else {
            // dst0 == src1, and dst1 == src0, a swap is required:
            // dst0 \/ src0
            // dst1 /\ src1
            Assembler::xchgq(this as *mut Assembler, dst0, dst1);
        }
    }

    pub unsafe fn move_number(this: *mut Self, dst: Register, value: f64) {
        let mut smi: i32 = 0;
        if double_to_smi_integer(value, &raw mut smi) {
            Self::move_smi(this, dst, Smi::from_int(smi));
        } else {
            Assembler::movq_heap_number(this as *mut Assembler, dst, value);
        }
    }

    pub unsafe fn move_xmm_register_u32(this: *mut Self, dst: XMMRegister, src: u32) {
        if src == 0 {
            SharedMacroAssemblerBase::xorps(this as *mut SharedMacroAssemblerBase, dst, dst);
        } else {
            let nlz = count_leading_zeros_u32(src);
            let ntz = count_trailing_zeros_u32(src);
            let pop = count_population_u32(src);
            rt::dcheck!(0 != pop);
            if pop.wrapping_add(ntz).wrapping_add(nlz) == 32 {
                SharedMacroAssemblerBase::pcmpeqd(this as *mut SharedMacroAssemblerBase, dst, dst);
                if ntz != 0 {
                    SharedMacroAssemblerBase::pslld(
                        this as *mut SharedMacroAssemblerBase,
                        dst,
                        ntz.wrapping_add(nlz) as u8,
                    );
                }
                if nlz != 0 {
                    SharedMacroAssemblerBase::psrld(this as *mut SharedMacroAssemblerBase, dst, nlz as u8);
                }
            } else {
                Assembler::movl(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(src as i32));
                SharedMacroAssemblerBase::movd(this as *mut SharedMacroAssemblerBase, dst, SCRATCH_REGISTER);
            }
        }
    }

    pub unsafe fn move_xmm_register_usize(this: *mut Self, dst: XMMRegister, src: usize) {
        if src == 0 {
            SharedMacroAssemblerBase::xorpd(this as *mut SharedMacroAssemblerBase, dst, dst);
        } else {
            let nlz = count_leading_zeros_usize(src);
            let ntz = count_trailing_zeros(src);
            let pop = count_population_usize(src);
            rt::dcheck!(0 != pop);
            if pop.wrapping_add(ntz).wrapping_add(nlz) == 64 {
                SharedMacroAssemblerBase::pcmpeqd(this as *mut SharedMacroAssemblerBase, dst, dst);
                if ntz != 0 {
                    SharedMacroAssemblerBase::psllq(
                        this as *mut SharedMacroAssemblerBase,
                        dst,
                        ntz.wrapping_add(nlz) as u8,
                    );
                }
                if nlz != 0 {
                    SharedMacroAssemblerBase::psrlq(this as *mut SharedMacroAssemblerBase, dst, nlz as u8);
                }
            } else {
                let lower = src as u32;
                let upper = (src >> 32) as u32;
                if upper == 0 {
                    Self::move_xmm_register_u32(this, dst, lower);
                } else {
                    Assembler::movq_register_usize(this as *mut Assembler, SCRATCH_REGISTER, src);
                    Self::movq(this, dst, SCRATCH_REGISTER);
                }
            }
        }
    }

    pub unsafe fn move_xmm_register_usize_with_low(this: *mut Self, dst: XMMRegister, high: usize, low: usize) {
        if high == low {
            Self::move_xmm_register_usize(this, dst, low);
            SharedMacroAssemblerBase::punpcklqdq(this as *mut SharedMacroAssemblerBase, dst, dst);
            return;
        }
        Self::move_xmm_register_usize(this, dst, low);
        Assembler::movq_register_usize(this as *mut Assembler, SCRATCH_REGISTER, high);
        Self::pinsrq(this, dst, dst, SCRATCH_REGISTER, 1, ptr::null_mut());
    }

    // ---------------------------------------------------------------------------
    // Macro instructions.

    // ----------------------------------------------------------------------------

    pub unsafe fn cmp_object(this: *mut Self, dst: Register, source: Handle<Object>) {
        if is_smi_object(source.deref_object()) {
            Self::cmp_smi(this, dst, cast::<Smi, Object, _, _>(source.deref_object()));
        } else if (*(this as *mut MacroAssemblerBase)).root_array_available
            && (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
            // non-isolate-independent code. In many cases it might be cheaper than
            // embedding the relocatable value.
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            MacroAssemblerBase::indirect_load_constant(
                this as *mut MacroAssemblerBase,
                SCRATCH_REGISTER,
                cast::<HeapObject, Object, _, _>(source),
            );
            Assembler::cmp_tagged(this as *mut Assembler, dst, SCRATCH_REGISTER);
        } else {
            let index = AssemblerBase::add_embedded_object(
                this as *mut AssemblerBase,
                cast::<HeapObject, Object, _, _>(source),
            );
            // DCHECK(is_uint32(index));
            Assembler::cmpl(
                this as *mut Assembler,
                dst,
                Immediate::with_rmode(index as i32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT),
            );
        }
    }

    pub unsafe fn cmp_operand_object(this: *mut Self, dst: Operand, source: Handle<Object>) {
        if is_smi_object(source.deref_object()) {
            Self::cmp_operand(this, dst, cast::<Smi, Object, _, _>(source.deref_object()));
        } else if (*(this as *mut MacroAssemblerBase)).root_array_available
            && (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
            // non-isolate-independent code. In many cases it might be cheaper than
            // embedding the relocatable value.
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            MacroAssemblerBase::indirect_load_constant(
                this as *mut MacroAssemblerBase,
                SCRATCH_REGISTER,
                cast::<HeapObject, Object, _, _>(source),
            );
            Assembler::cmp_tagged(this as *mut Assembler, dst, SCRATCH_REGISTER);
        } else {
            let index = AssemblerBase::add_embedded_object(
                this as *mut AssemblerBase,
                cast::<HeapObject, Object, _, _>(source),
            );
            // DCHECK(is_uint32(index));
            Assembler::cmpl(
                this as *mut Assembler,
                dst,
                Immediate::with_rmode(index as i32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT),
            );
        }
    }

    /// Checks if value is in range [lower_limit, higher_limit] using a single
    /// comparison. Flags CF=1 or ZF=1 indicate the value is in the range
    /// (condition below_equal).
    pub unsafe fn compare_range(this: *mut Self, value: Register, lower_limit: u32, higher_limit: u32) {
        rt::dcheck!(lower_limit < higher_limit);
        if lower_limit != 0 {
            Assembler::leal(this as *mut Assembler, SCRATCH_REGISTER, {
                rt::local!(v = Operand::construct(value, 0u32.wrapping_sub(lower_limit) as i32));
                *v
            });
            Assembler::cmpl(
                this as *mut Assembler,
                SCRATCH_REGISTER,
                Immediate::new(higher_limit.wrapping_sub(lower_limit) as i32),
            );
        } else {
            Assembler::cmpl(this as *mut Assembler, value, Immediate::new(higher_limit as i32));
        }
    }

    pub unsafe fn jump_if_is_in_range(
        this: *mut Self,
        value: Register,
        lower_limit: u32,
        higher_limit: u32,
        on_in_range: *mut Label,
        near_jump: LabelDistance,
    ) {
        Self::compare_range(this, value, lower_limit, higher_limit);
        Assembler::j(this as *mut Assembler, Condition::BelowEqual, on_in_range, near_jump);
    }

    pub unsafe fn push_heap_object(this: *mut Self, source: Handle<HeapObject>) {
        Self::move_heap_object(this, SCRATCH_REGISTER, source, RelocInfoMode::FULL_EMBEDDED_OBJECT);
        Self::push_register(this, SCRATCH_REGISTER);
    }

    /// `array` points to the first element (the lowest address).
    /// `array` and `size` are not modified.
    pub unsafe fn push_array(
        this: *mut Self,
        array: Register,
        size: Register,
        scratch: Register,
        order: PushArrayOrder,
    ) {
        rt::dcheck!(!are_aliased(array, size, scratch));
        let counter = scratch;
        let mut loop_ = Label::new();
        let mut entry = Label::new();
        if matches!(order, PushArrayOrder::Reverse) {
            Self::move_(this, counter, 0);
            Assembler::jmp(this as *mut Assembler, &raw mut entry, LabelDistance::Far);
            Assembler::bind(this as *mut Assembler, &raw mut loop_);
            Self::push_operand(this, {
                rt::local!(
                    v = Operand::construct_with_index(array, counter, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0)
                );
                *v
            });
            Assembler::incq_register(this as *mut Assembler, counter);
            Assembler::bind(this as *mut Assembler, &raw mut entry);
            Assembler::cmpq(this as *mut Assembler, counter, size);
            Assembler::j(this as *mut Assembler, Condition::Less, &raw mut loop_, LabelDistance::Near);
        } else {
            Assembler::movq(this as *mut Assembler, counter, size);
            Assembler::jmp(this as *mut Assembler, &raw mut entry, LabelDistance::Far);
            Assembler::bind(this as *mut Assembler, &raw mut loop_);
            Self::push_operand(this, {
                rt::local!(
                    v = Operand::construct_with_index(array, counter, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0)
                );
                *v
            });
            Assembler::bind(this as *mut Assembler, &raw mut entry);
            Assembler::decq(this as *mut Assembler, counter);
            Assembler::j(this as *mut Assembler, Condition::GreaterEqual, &raw mut loop_, LabelDistance::Near);
        }
    }

    pub unsafe fn move_heap_object(
        this: *mut Self,
        result: Register,
        object: Handle<HeapObject>,
        rmode: RelocInfoMode,
    ) {
        // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
        // non-isolate-independent code. In many cases it might be cheaper than
        // embedding the relocatable value.
        if (*(this as *mut MacroAssemblerBase)).root_array_available
            && (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            MacroAssemblerBase::indirect_load_constant(this as *mut MacroAssemblerBase, result, object);
        } else if RelocInfo::is_compressed_embedded_object(rmode) {
            let index = AssemblerBase::add_embedded_object(this as *mut AssemblerBase, object);
            // DCHECK(is_uint32(index));
            Assembler::movl(this as *mut Assembler, result, Immediate::with_rmode(index as i32, rmode));
        } else {
            rt::dcheck!(RelocInfo::is_full_embedded_object(rmode));
            Assembler::movq(this as *mut Assembler, result, Immediate64::new_usize(object.base.address(), rmode));
        }
    }

    pub unsafe fn move_operand_heap_object(
        this: *mut Self,
        dst: Operand,
        object: Handle<HeapObject>,
        rmode: RelocInfoMode,
    ) {
        Self::move_heap_object(this, SCRATCH_REGISTER, object, rmode);
        Assembler::movq_register(this as *mut Assembler, dst, SCRATCH_REGISTER);
    }

    /// Emit code to discard a non-negative number of pointer-sized elements
    /// from the stack, clobbering only the rsp register.
    pub unsafe fn drop(this: *mut Self, stack_elements: i32) {
        if stack_elements > 0 {
            Assembler::addq_immediate_register(
                this as *mut Assembler,
                RSP,
                Immediate::new(stack_elements.wrapping_mul(SYSTEM_POINTER_SIZE)),
            );
        }
    }

    /// Emit code to discard a positive number of pointer-sized elements
    /// from the stack under the return address which remains on the top,
    /// clobbering the rsp register.
    pub unsafe fn drop_under_return_address(this: *mut Self, stack_elements: i32, scratch: Register) {
        rt::dcheck!(stack_elements > 0);
        if stack_elements == 1 {
            Assembler::popq_operand(this as *mut Assembler, {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            });
            return;
        }
        Self::pop_return_address_to(this, scratch);
        Self::drop(this, stack_elements);
        Self::push_return_address_from(this, scratch);
    }

    // Helpers for argument handling.

    /// Pushes a single tagged-safe (Smi zero) padding slot. Callers decide
    /// whether a padding slot is needed, usually via should_pad_arguments().
    pub unsafe fn push_tagged_stack_padding(this: *mut Self) {
        // Smi zero is a valid tagged value in case the slot is visited by the GC.
        Self::push_immediate(this, Immediate::new(0));
    }

    /// Drops a single padding slot. Does not clobber EFLAGS.
    pub unsafe fn drop_stack_padding(this: *mut Self) {
        // leaq instead of addq to preserve EFLAGS.
        Assembler::leaq(this as *mut Assembler, RSP, {
            rt::local!(v = Operand::construct(RSP, SYSTEM_POINTER_SIZE));
            *v
        });
    }

    /// Pushes a single stack argument, preceded by a padding slot when the
    /// target requires 16-byte stack alignment. Intended for the common
    /// "Push(arg); CallRuntime(fid, 1)" pattern.
    pub unsafe fn push_argument(this: *mut Self, arg: Register) {
        if should_pad_arguments(1) {
            Self::push_tagged_stack_padding(this);
        }
        Self::push_register(this, arg);
    }

    pub unsafe fn push_argument_operand(this: *mut Self, arg: Operand) {
        if should_pad_arguments(1) {
            Self::push_tagged_stack_padding(this);
        }
        Self::push_operand(this, arg);
    }

    /// Drops arguments assuming that the return address was already popped.
    /// With 16-byte stack alignment, also drops the caller's padding slot if
    /// {count} is odd.
    pub unsafe fn drop_arguments(this: *mut Self, count: Register) {
        Assembler::leaq(this as *mut Assembler, RSP, {
            rt::local!(v = Operand::construct_with_index(RSP, count, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
    }

    /// Drops {count} arguments and the return address stays on top of the stack.
    /// With 16-byte stack alignment, also drops the padding slot that the caller
    /// pushed if {count} is odd. {count} is not modified.
    pub unsafe fn drop_arguments_with_scratch(this: *mut Self, count: Register, scratch: Register) {
        // DCHECK(!are_aliased(count, scratch));
        Self::pop_return_address_to(this, scratch);
        Self::drop_arguments(this, count);
        Self::push_return_address_from(this, scratch);
    }

    /// Drops {argc} (padded, see above) arguments and pushes {receiver} as the
    /// single (padded) stack argument for the following call.
    pub unsafe fn drop_arguments_and_push_new_receiver(
        this: *mut Self,
        argc: Register,
        receiver: Register,
        scratch: Register,
    ) {
        rt::dcheck!(!are_aliased(argc, receiver, scratch));
        Self::pop_return_address_to(this, scratch);
        Self::drop_arguments(this, argc);
        // The receiver is the single stack argument of the following call.
        Self::push_argument(this, receiver);
        Self::push_return_address_from(this, scratch);
    }

    pub unsafe fn drop_arguments_and_push_new_receiver_operand(
        this: *mut Self,
        argc: Register,
        receiver: Operand,
        scratch: Register,
    ) {
        // DCHECK(!are_aliased(argc, scratch));
        rt::dcheck!(!Operand::address_uses_register(&raw const receiver, scratch));
        Self::pop_return_address_to(this, scratch);
        Self::drop_arguments(this, argc);
        // The receiver is the single stack argument of the following call.
        Self::push_argument_operand(this, receiver);
        Self::push_return_address_from(this, scratch);
    }

    pub unsafe fn push_register(this: *mut Self, src: Register) { Assembler::pushq(this as *mut Assembler, src); }
}

rt::forward!(MacroAssembler as Push<Register>: push(this: *mut Self, src: Register) = Self::push_register);

impl MacroAssembler {
    pub unsafe fn push_operand(this: *mut Self, src: Operand) { Assembler::pushq_operand(this as *mut Assembler, src); }
}

rt::forward!(MacroAssembler as Push<Operand>: push(this: *mut Self, src: Operand) = Self::push_operand);

impl MacroAssembler {
    pub unsafe fn push_quad(this: *mut Self, src: Operand) { Assembler::pushq_operand(this as *mut Assembler, src); }

    pub unsafe fn push_immediate(this: *mut Self, value: Immediate) {
        Assembler::pushq_immediate(this as *mut Assembler, value);
    }

    pub unsafe fn push_imm32(this: *mut Self, imm32: i32) { Assembler::pushq_imm32(this as *mut Assembler, imm32); }

    pub unsafe fn pop(this: *mut Self, dst: Register) { Assembler::popq(this as *mut Assembler, dst); }

    pub unsafe fn pop_operand(this: *mut Self, dst: Operand) { Assembler::popq_operand(this as *mut Assembler, dst); }

    pub unsafe fn pop_quad(this: *mut Self, dst: Operand) { Assembler::popq_operand(this as *mut Assembler, dst); }

    pub unsafe fn jump(this: *mut Self, reference: *const ExternalReference) {
        rt::dcheck!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase));
        Assembler::jmp_operand(
            this as *mut Assembler,
            {
                rt::local!(
                    v = Operand::construct(
                        ROOT_REGISTER,
                        MacroAssemblerBase::root_register_offset_for_external_reference_table_entry(
                            MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                            reference
                        )
                    )
                );
                *v
            },
            false,
        );
    }

    pub unsafe fn jump_operand(this: *mut Self, op: Operand) {
        Assembler::jmp_operand(this as *mut Assembler, op, false);
    }

    pub unsafe fn jump_operand_with_cc(this: *mut Self, op: Operand, cc: Condition) {
        let mut skip = Label::new();
        Assembler::j(this as *mut Assembler, negate_condition(cc), &raw mut skip, LabelDistance::Near);
        Self::jump_operand(this, op);
        Assembler::bind(this as *mut Assembler, &raw mut skip);
    }

    pub unsafe fn jump_usize(this: *mut Self, destination: usize, rmode: RelocInfoMode) {
        Self::move_usize(this, SCRATCH_REGISTER, destination, rmode);
        Assembler::jmp_register(this as *mut Assembler, SCRATCH_REGISTER, false);
    }

    pub unsafe fn jump_usize_with_cc(this: *mut Self, destination: usize, rmode: RelocInfoMode, cc: Condition) {
        let mut skip = Label::new();
        Assembler::j(this as *mut Assembler, negate_condition(cc), &raw mut skip, LabelDistance::Near);
        Self::jump_usize(this, destination, rmode);
        Assembler::bind(this as *mut Assembler, &raw mut skip);
    }

    pub unsafe fn jump_code(this: *mut Self, code_object: Handle<Code>, rmode: RelocInfoMode) {
        // DCHECK_EQ(sandboxing_mode(), code_object->sandboxing_mode());
        // DCHECK_IMPLIES(options().isolate_independent_code, Builtins::is_isolate_independent_builtin(*code_object));
        let mut builtin = builtin::NoBuiltinId;
        if Builtins::IsBuiltinHandle(
            Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            Handle::from_handle(code_object),
            &raw mut builtin,
        ) {
            Self::tail_call_builtin(this, builtin);
            return;
        }
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        Assembler::jmp_code(this as *mut Assembler, code_object, rmode);
    }

    pub unsafe fn jump_code_with_cc(this: *mut Self, code_object: Handle<Code>, rmode: RelocInfoMode, cc: Condition) {
        // DCHECK_EQ(sandboxing_mode(), code_object->sandboxing_mode());
        // DCHECK_IMPLIES(options().isolate_independent_code, Builtins::is_isolate_independent_builtin(*code_object));
        let mut builtin = builtin::NoBuiltinId;
        if Builtins::IsBuiltinHandle(
            Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            Handle::from_handle(code_object),
            &raw mut builtin,
        ) {
            Self::tail_call_builtin_with_cc(this, builtin, cc);
            return;
        }
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        Assembler::j_code(this as *mut Assembler, cc, code_object, rmode);
    }

    pub unsafe fn call_external_reference(this: *mut Self, ext: ExternalReference) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        Self::load_address(this, SCRATCH_REGISTER, ext);
        Assembler::call_register(this as *mut Assembler, SCRATCH_REGISTER);
    }

    pub unsafe fn call_operand(this: *mut Self, op: Operand) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        if !CpuFeatures::is_supported(CpuFeature::INTEL_ATOM) {
            Assembler::call_operand(this as *mut Assembler, op);
        } else {
            Assembler::movq_operand(this as *mut Assembler, SCRATCH_REGISTER, op);
            Assembler::call_register(this as *mut Assembler, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn call_usize(this: *mut Self, destination: usize, rmode: RelocInfoMode) {
        Self::move_usize(this, SCRATCH_REGISTER, destination, rmode);
        Assembler::call_register(this as *mut Assembler, SCRATCH_REGISTER);
    }

    pub unsafe fn call_code(this: *mut Self, code_object: Handle<Code>, rmode: RelocInfoMode) {
        // DCHECK_IMPLIES(options().isolate_independent_code, Builtins::is_isolate_independent_builtin(*code_object));
        let mut builtin = builtin::NoBuiltinId;
        if Builtins::IsBuiltinHandle(
            Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            Handle::from_handle(code_object),
            &raw mut builtin,
        ) {
            Self::call_builtin(this, builtin);
            return;
        }
        // DCHECK_EQ(sandboxing_mode(), code_object->sandboxing_mode());
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        Assembler::call_code(this as *mut Assembler, code_object, rmode);
    }

    pub unsafe fn entry_from_builtin_as_operand(this: *mut Self, builtin: Builtin) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase));
        rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::builtin_entry_slot_offset(builtin)));
        *v
    }

    pub unsafe fn entry_from_builtin_index_as_operand(this: *mut Self, builtin_index: Register) -> Operand {
        if smi_values_are32_bits() {
            // The builtin_index register contains the builtin index as a Smi.
            Self::move_register(this, SCRATCH_REGISTER, builtin_index); // Callee checks for equality.
            Self::smi_untag_unsigned(this, SCRATCH_REGISTER);
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        ROOT_REGISTER,
                        SCRATCH_REGISTER,
                        ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                        IsolateData::builtin_entry_table_offset()
                    )
                );
                *v
            }
        } else {
            rt::dcheck!(smi_values_are31_bits());
            // The builtin_index register contains the builtin index as a Smi.
            // Untagging is folded into the indexing operand below (we use
            // times_half_system_pointer_size since smis are already shifted by one).
            rt::local!(
                v = Operand::construct_with_index(
                    ROOT_REGISTER,
                    builtin_index,
                    ScaleFactor::TIMES_HALF_SYSTEM_POINTER_SIZE,
                    IsolateData::builtin_entry_table_offset()
                )
            );
            *v
        }
    }

    pub unsafe fn call_builtin_by_index(this: *mut Self, builtin_index: Register) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        Self::call_operand(this, Self::entry_from_builtin_index_as_operand(this, builtin_index));
    }

    pub unsafe fn call_builtin(this: *mut Self, builtin: Builtin) {
        // Check if this builtin call transitions out of sandboxed execution mode.
        let previous_mode =
            Self::switch_sandboxing_mode_before_call_if_needed(this, Builtins::SandboxingModeOf(builtin));
        match (*AssemblerBase::options(this as *const AssemblerBase)).builtin_call_jump_mode {
            BuiltinCallJumpMode::Absolute => {
                Self::call_usize(
                    this,
                    MacroAssemblerBase::builtin_entry(this as *mut MacroAssemblerBase, builtin),
                    RelocInfoMode::OFF_HEAP_TARGET,
                );
            }
            BuiltinCallJumpMode::PCRelative => {
                Assembler::near_call(this as *mut Assembler, builtin as isize, RelocInfoMode::NEAR_BUILTIN_ENTRY);
            }
            BuiltinCallJumpMode::Indirect => {
                Self::call_operand(this, Self::entry_from_builtin_as_operand(this, builtin));
            }
            BuiltinCallJumpMode::ForMksnapshot => {
                let code = Builtins::code_handle(
                    Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                    builtin,
                );
                Assembler::call_code(this as *mut Assembler, code, RelocInfoMode::CODE_TARGET);
            }
        }
        Self::switch_sandboxing_mode_after_call_if_needed(this, previous_mode);
    }

    pub unsafe fn tail_call_builtin(this: *mut Self, builtin: Builtin) {
        // We cannot (currently) switch the sandboxing mode on tail calls.
        rt::dcheck!(
            MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase)
                == Builtins::SandboxingModeOf(builtin)
        );
        match (*AssemblerBase::options(this as *const AssemblerBase)).builtin_call_jump_mode {
            BuiltinCallJumpMode::Absolute => {
                Self::jump_usize(
                    this,
                    MacroAssemblerBase::builtin_entry(this as *mut MacroAssemblerBase, builtin),
                    RelocInfoMode::OFF_HEAP_TARGET,
                );
            }
            BuiltinCallJumpMode::PCRelative => {
                Assembler::near_jmp(this as *mut Assembler, builtin as isize, RelocInfoMode::NEAR_BUILTIN_ENTRY);
            }
            BuiltinCallJumpMode::Indirect => {
                Self::jump_operand(this, Self::entry_from_builtin_as_operand(this, builtin));
            }
            BuiltinCallJumpMode::ForMksnapshot => {
                let code = Builtins::code_handle(
                    Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                    builtin,
                );
                Assembler::jmp_code(this as *mut Assembler, code, RelocInfoMode::CODE_TARGET);
            }
        }
    }

    pub unsafe fn tail_call_builtin_with_cc(this: *mut Self, builtin: Builtin, cc: Condition) {
        // We cannot (currently) switch the sandboxing mode on tail calls.
        rt::dcheck!(
            MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase)
                == Builtins::SandboxingModeOf(builtin)
        );
        match (*AssemblerBase::options(this as *const AssemblerBase)).builtin_call_jump_mode {
            BuiltinCallJumpMode::Absolute => {
                Self::jump_usize_with_cc(
                    this,
                    MacroAssemblerBase::builtin_entry(this as *mut MacroAssemblerBase, builtin),
                    RelocInfoMode::OFF_HEAP_TARGET,
                    cc,
                );
            }
            BuiltinCallJumpMode::PCRelative => {
                Assembler::near_j(this as *mut Assembler, cc, builtin as isize, RelocInfoMode::NEAR_BUILTIN_ENTRY);
            }
            BuiltinCallJumpMode::Indirect => {
                Self::jump_operand_with_cc(this, Self::entry_from_builtin_as_operand(this, builtin), cc);
            }
            BuiltinCallJumpMode::ForMksnapshot => {
                let code = Builtins::code_handle(
                    Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                    builtin,
                );
                Assembler::j_code(this as *mut Assembler, cc, code, RelocInfoMode::CODE_TARGET);
            }
        }
    }

    /// Load the code entry point from the Code object.
    pub unsafe fn load_code_instruction_start(
        this: *mut Self,
        destination: Register,
        code_object: Register,
        tag: CodeEntrypointTag,
    ) {
        Assembler::movq_operand(
            this as *mut Assembler,
            destination,
            field_operand(code_object, Code::INSTRUCTION_START_OFFSET as i32),
        );
        if tag != 0 {
            Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, Immediate64::new(tag as isize));
            Assembler::xorq_register_register(this as *mut Assembler, destination, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn call_code_object(this: *mut Self, code_object: Register, tag: CodeEntrypointTag) {
        Self::load_code_instruction_start(this, code_object, code_object, tag);
        Assembler::call_register(this as *mut Assembler, code_object);
    }

    pub unsafe fn jump_code_object(
        this: *mut Self,
        code_object: Register,
        tag: CodeEntrypointTag,
        jump_mode: JumpMode,
    ) {
        // TODO(saelo): can we avoid using this for JavaScript functions
        // (JS_ENTRYPOINT_TAG) and instead use a variant that ensures that the caller
        // and callee agree on the signature (i.e. parameter count)?
        Self::load_code_instruction_start(this, code_object, code_object, tag);
        match jump_mode {
            JumpMode::Jump => {
                Assembler::jmp_register(this as *mut Assembler, code_object, false);
            }
            JumpMode::PushAndReturn => {
                Assembler::pushq(this as *mut Assembler, code_object);
                Self::ret(this);
            }
        }
    }

    /// Convenience functions to call/jmp to the code of a JSFunction object.
    /// TODO(42204201): These don't work properly with leaptiering as we need to
    /// validate the parameter count at runtime. Instead, we should replace them
    /// with call_js_dispatch_entry that generates a call to a given (compile-time
    /// constant) JSDispatchHandle.
    pub unsafe fn call_js_function(this: *mut Self, function_object: Register, expected_parameter_count: u16) {
        Assembler::movl(
            this as *mut Assembler,
            R15,
            field_operand(function_object, offset_of!(JSFunction, dispatch_handle) as i32),
        );
        Self::load_entrypoint_and_parameter_count_from_js_dispatch_table(this, RCX, RBX, R15);
        // Force a safe crash if the parameter count doesn't match the expected count
        // assumed at the call site, which would corrupt the stack on underapplication
        // (caller pushes max(actual_argc, expected) slots; callee pops
        // max(actual_argc, parameter_count) slots).
        // TODO(412398354): to avoid this runtime check, we should switch all
        // remaining users to call the function via its dispatch handle instead. See
        // call_js_dispatch_entry below and crbug.com/412398354 for more details.
        if expected_parameter_count <= 1 {
            // Both kDontAdaptArgumentsSentinel (0) and JSParameterCount(0) (1) are
            // valid here: since actual_argc >= 1 (includes receiver), neither pads
            // arguments and both pop actual_argc slots upon return. We cannot use an
            // exact equality check because WasmToJS wrappers compute expected_arity
            // via SFI::internal_formal_parameter_count_without_receiver(), which maps
            // both cases to JSParameterCount(0) (1).
            Assembler::cmpl(this as *mut Assembler, RBX, Immediate::new(1));
            Self::sbx_check(this, Condition::BelowEqual, AbortReason::JSSignatureMismatch);
        } else {
            Assembler::cmpl(this as *mut Assembler, RBX, Immediate::new(expected_parameter_count as i32));
            Self::sbx_check(this, Condition::Equal, AbortReason::JSSignatureMismatch);
        }
        Assembler::call_register(this as *mut Assembler, RCX);
    }

    pub unsafe fn call_js_dispatch_entry(this: *mut Self, mut dispatch_handle: JSDispatchHandle, argument_count: u16) {
        Assembler::movl(
            this as *mut Assembler,
            JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER,
            Immediate::with_rmode(
                *JSDispatchHandle::value_mut(&raw mut dispatch_handle) as i32,
                RelocInfoMode::JS_DISPATCH_HANDLE,
            ),
        );
        Self::load_entrypoint_from_js_dispatch_table(this, RCX, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER);
        let _cmp = cmp_eq_impl_11(
            argument_count,
            JSDispatchTable::get_parameter_count(
                Isolate::js_dispatch_table(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                dispatch_handle,
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"argument_count == isolate()->js_dispatch_table().GetParameterCount(dispatch_handle)"
        );
        Assembler::call_register(this as *mut Assembler, RCX);
    }

    pub unsafe fn jump_js_function(this: *mut Self, function_object: Register, jump_mode: JumpMode) {
        check!(!true, c"!V8_ENABLE_SANDBOX_BOOL");
        // This implementation is not currently used because callers usually need
        // to load both entry point and parameter count and then do something with
        // the latter before the actual call.
        unreachable!()
    }

    pub unsafe fn call_wasm_code_pointer(
        this: *mut Self,
        target: Register,
        signature_hash: usize,
        call_jump_mode: CallJumpMode,
    ) {
        Self::move_external_reference(this, SCRATCH_REGISTER, ExternalReference::wasm_code_pointer_table());
        // Execute a left shift followed by right shift to achieve two things:
        // - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
        // - shift by `kLeftShift` to translate from index to offset into the table.
        Assembler::shll_register(this as *mut Assembler, target, Immediate::new(NUM_CLEARED_HIGH_BITS));
        Assembler::shrl_register(this as *mut Assembler, target, Immediate::new(NUM_CLEARED_HIGH_BITS - LEFT_SHIFT));
        // `target_op` is overwritten for the `!is_int32(signature_hash)` case below.
        rt::local!(target_op = Operand::construct_with_index(SCRATCH_REGISTER, target, ScaleFactor::Times1, 0));
        if is_int32(signature_hash as isize) {
            rt::local!(
                signature_hash_op = Operand::construct_with_index(
                    SCRATCH_REGISTER,
                    target,
                    ScaleFactor::Times1,
                    WasmCodePointerTable::OFFSET_OF_SIGNATURE_HASH
                )
            );
            // cmpq sign-extends the 32-bit immediate.
            Assembler::cmpq_operand(this as *mut Assembler, *signature_hash_op, Immediate::new(signature_hash as i32));
            Self::sbx_check(this, Condition::Equal, AbortReason::WasmSignatureMismatch);
        } else {
            // Add `target` and `SCRATCH_REGISTER` early to free `SCRATCH_REGISTER`
            // again.
            Assembler::addq_register_register(this as *mut Assembler, target, SCRATCH_REGISTER);
            rt::local!(signature_hash_op = Operand::construct(target, WasmCodePointerTable::OFFSET_OF_SIGNATURE_HASH));
            Self::move_(this, SCRATCH_REGISTER, signature_hash as isize);
            Assembler::cmpq_register_operand(this as *mut Assembler, SCRATCH_REGISTER, *signature_hash_op);
            Self::sbx_check(this, Condition::Equal, AbortReason::WasmSignatureMismatch);
            {
                rt::local!(t = Operand::construct(target, 0));
                *target_op = *t;
            }
        }
        if matches!(call_jump_mode, CallJumpMode::TailCall) {
            Assembler::jmp_operand(this as *mut Assembler, *target_op, false);
        } else {
            Assembler::call_operand(this as *mut Assembler, *target_op);
        }
    }
}

/// Execute a left shift followed by right shift to achieve two things:
/// - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
/// - shift by `kLeftShift` to translate from index to offset into the table.
pub const LEFT_SHIFT: i32 = 4;

pub const NUM_CLEARED_HIGH_BITS: i32 = 9;

impl MacroAssembler {
    pub unsafe fn call_wasm_code_pointer_no_signature_check(this: *mut Self, target: Register) {
        Self::move_external_reference(this, SCRATCH_REGISTER, ExternalReference::wasm_code_pointer_table());
        // Execute a left shift followed by right shift to achieve two things:
        // - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
        // - shift by `kLeftShift` to translate from index to offset into the table.
        Assembler::shll_register(
            this as *mut Assembler,
            target,
            Immediate::new(CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_NUM_CLEARED_HIGH_BITS),
        );
        Assembler::shrl_register(
            this as *mut Assembler,
            target,
            Immediate::new(
                CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_NUM_CLEARED_HIGH_BITS
                    - CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_LEFT_SHIFT,
            ),
        );
        Assembler::call_operand(this as *mut Assembler, {
            rt::local!(v = Operand::construct_with_index(SCRATCH_REGISTER, target, ScaleFactor::Times1, 0));
            *v
        });
    }
}

/// Execute a left shift followed by right shift to achieve two things:
/// - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
/// - shift by `kLeftShift` to translate from index to offset into the table.
pub const CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_LEFT_SHIFT: i32 = 4;

pub const CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_NUM_CLEARED_HIGH_BITS: i32 = 9;

impl MacroAssembler {
    pub unsafe fn load_wasm_code_pointer(this: *mut Self, dst: Register, src: Operand) {
        const { assert!(size_of::<WasmCodePointer>() == 4) };
        Assembler::movl(this as *mut Assembler, dst, src);
    }

    pub unsafe fn pextrd_pre_sse41(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        if imm8 == 0 {
            SharedMacroAssemblerBase::movd(this as *mut SharedMacroAssemblerBase, dst, src);
            return;
        }
        rt::dcheck!(1 == imm8);
        Assembler::movq_register_xmm_register(this as *mut Assembler, dst, src);
        Assembler::shrq_register(this as *mut Assembler, dst, Immediate::new(32));
    }
}

pub unsafe fn pinsrd_pre_sse41_helper<Op: Copy>(
    masm: *mut MacroAssembler,
    dst: XMMRegister,
    src: Op,
    imm8: u8,
    load_pc_offset: *mut u32,
) where
    Assembler: Vmovd<XMMRegister, Op> + Movd<XMMRegister, Op>,
{
    SharedMacroAssemblerBase::movd(masm as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, src);
    if !load_pc_offset.is_null() {
        *load_pc_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
    }
    if imm8 == 1 {
        Assembler::punpckldq(masm as *mut Assembler, dst, SCRATCH_DOUBLE_REG);
    } else {
        // DCHECK_EQ(0, imm8);
        SharedMacroAssemblerBase::movss_xmm_register(masm as *mut SharedMacroAssemblerBase, dst, SCRATCH_DOUBLE_REG);
    }
}

impl MacroAssembler {
    pub unsafe fn pinsrd_pre_sse41(
        this: *mut Self,
        dst: XMMRegister,
        src: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        pinsrd_pre_sse41_helper(this, dst, src, imm8, load_pc_offset);
    }

    pub unsafe fn pinsrd_pre_sse41_operand(
        this: *mut Self,
        dst: XMMRegister,
        src: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        pinsrd_pre_sse41_helper(this, dst, src, imm8, load_pc_offset);
    }

    pub unsafe fn pinsrq(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        SharedMacroAssemblerBase::pinsr_helper_register(
            this as *mut SharedMacroAssemblerBase,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrq_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrq_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional::from_value(CpuFeature::SSE4_1),
        );
    }

    pub unsafe fn pinsrq_operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        SharedMacroAssemblerBase::pinsr_helper_operand(
            this as *mut SharedMacroAssemblerBase,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrq_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrq_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional::from_value(CpuFeature::SSE4_1),
        );
    }

    pub unsafe fn lzcntl(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntl(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrl(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        Self::move_(this, dst, 63); // 63^31 == 32
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_register(this as *mut Assembler, dst, Immediate::new(31)); // for x in [0..31], 31^x == 31 - x
    }

    pub unsafe fn lzcntl_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntl_operand(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrl_operand(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        Self::move_(this, dst, 63); // 63^31 == 32
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_register(this as *mut Assembler, dst, Immediate::new(31)); // for x in [0..31], 31^x == 31 - x
    }

    pub unsafe fn lzcntq(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntq(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrq(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        Self::move_(this, dst, 127); // 127^63 == 64
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_register(this as *mut Assembler, dst, Immediate::new(63)); // for x in [0..63], 63^x == 63 - x
    }

    pub unsafe fn lzcntq_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntq_operand(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrq_operand(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        Self::move_(this, dst, 127); // 127^63 == 64
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_register(this as *mut Assembler, dst, Immediate::new(63)); // for x in [0..63], 63^x == 63 - x
    }

    pub unsafe fn tzcntq(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntq(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfq(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        // Define the result of tzcnt(0) separately, because bsf(0) is undefined.
        Self::move_(this, dst, 64);
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn tzcntq_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntq_operand(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfq_operand(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        // Define the result of tzcnt(0) separately, because bsf(0) is undefined.
        Self::move_(this, dst, 64);
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn tzcntl(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntl(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfl(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        Self::move_(this, dst, 32); // The result of tzcnt is 32 if src = 0.
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn tzcntl_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntl_operand(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfl_operand(this as *mut Assembler, dst, src);
        Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut not_zero_src, LabelDistance::Near);
        Self::move_(this, dst, 32); // The result of tzcnt is 32 if src = 0.
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn popcntl(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntl(this as *mut Assembler, dst, src);
            return;
        }
        unreachable!()
    }

    pub unsafe fn popcntl_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntl_operand(this as *mut Assembler, dst, src);
            return;
        }
        unreachable!()
    }

    pub unsafe fn popcntq(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntq(this as *mut Assembler, dst, src);
            return;
        }
        unreachable!()
    }

    pub unsafe fn popcntq_operand(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntq_operand(this as *mut Assembler, dst, src);
            return;
        }
        unreachable!()
    }

    // ---------------------------------------------------------------------------
    // Exception handling

    /// Push a new stack handler and link it into stack handler chain.
    pub unsafe fn push_stack_handler(this: *mut Self) {
        // Adjust this code if not the case.
        const { assert!(StackHandlerConstants::SIZE == 2 * SYSTEM_POINTER_SIZE) };
        const { assert!(StackHandlerConstants::NEXT_OFFSET == 0) };
        Self::push_immediate(this, Immediate::new(0)); // Padding.
        // Link the current handler as the next handler.
        Self::push_operand(this, Self::as_mem_operand(this, IsolateFieldId::Handler));
        // Set this new handler as the current one.
        Assembler::movq_register(this as *mut Assembler, Self::as_mem_operand(this, IsolateFieldId::Handler), RSP);
    }

    /// Unlink the stack handler on top of the stack from the stack handler chain.
    pub unsafe fn pop_stack_handler(this: *mut Self) {
        const { assert!(StackHandlerConstants::NEXT_OFFSET == 0) };
        Self::pop_operand(this, Self::as_mem_operand(this, IsolateFieldId::Handler));
        Assembler::addq_immediate_register(
            this as *mut Assembler,
            RSP,
            Immediate::new(StackHandlerConstants::SIZE - SYSTEM_POINTER_SIZE),
        );
    }

    pub unsafe fn ret(this: *mut Self) { Assembler::ret(this as *mut Assembler, 0); }

    /// Return and drop arguments from stack, where the number of arguments
    /// may be bigger than 2^16 - 1.  Requires a scratch register.
    pub unsafe fn ret_with_bytes_dropped(this: *mut Self, bytes_dropped: i32, scratch: Register) {
        if is_uint16(bytes_dropped) {
            Assembler::ret(this as *mut Assembler, bytes_dropped);
        } else {
            Self::pop_return_address_to(this, scratch);
            Assembler::addq_immediate_register(this as *mut Assembler, RSP, Immediate::new(bytes_dropped));
            // Push and ret (instead of jmp) to keep the RSB and the CET shadow stack
            // balanced.
            Self::push_return_address_from(this, scratch);
            Assembler::ret(this as *mut Assembler, 0);
        }
    }

    /// Call incsspq with {number_of_words} only if the cpu supports it.
    /// NOTE: This shouldn't be embedded in optimized code, since the check
    /// for CPU support would be redundant (we could check at compiler time).
    pub unsafe fn incsspq_if_supported(this: *mut Self, number_of_words: Register, scratch: Register) {
        // Optimized code can validate at runtime whether the cpu supports the
        // incsspq instruction, so it shouldn't use this method.
        check!(
            (*AssemblerBase::options(this as *const AssemblerBase)).generating_embedded_builtin,
            c"options().generating_embedded_builtin"
        );
        // DCHECK_NE(number_of_words, scratch);
        let mut not_supported = Label::new();
        let supports_cetss = ExternalReference::supports_cetss_address();
        let supports_cetss_operand =
            Self::external_reference_as_operand_external_reference(this, supports_cetss, scratch);
        Assembler::cmpb_operand_operand_immediate(this as *mut Assembler, supports_cetss_operand, Immediate::new(0));
        Assembler::j(this as *mut Assembler, Condition::Equal, &raw mut not_supported, LabelDistance::Near);
        Assembler::incsspq(this as *mut Assembler, number_of_words);
        Assembler::bind(this as *mut Assembler, &raw mut not_supported);
    }

    pub unsafe fn compare_instance_type_with_unique_compressed_map(
        this: *mut Self,
        map: Register,
        type_: InstanceType,
    ) {
        let mut expected = unique_map_of_instance_type(type_);
        rt::check!(expected.to_bool(), v8_fatal, c"expected");
        let expected_ptr = MacroAssemblerBase::read_only_root_ptr(
            this as *mut MacroAssemblerBase,
            *optional::deref_mut(&raw mut expected),
        );
        Assembler::cmp_tagged(this as *mut Assembler, map, Immediate::new(expected_ptr as i32));
    }

    /// Fast variant which is guaranteed to not actually load the instance type
    /// from the map.
    pub unsafe fn is_object_type_fast(
        this: *mut Self,
        object: Register,
        type_: InstanceType,
        compressed_map_scratch: Register,
    ) {
        rt::check!(
            unique_map_of_instance_type(type_).to_bool(),
            v8_fatal,
            c"InstanceTypeChecker::UniqueMapOfInstanceType(type)"
        );
        Self::load_compressed_map(this, compressed_map_scratch, object);
        Self::compare_instance_type_with_unique_compressed_map(this, compressed_map_scratch, type_);
    }

    /// Variant of the above, which only guarantees to set the correct
    /// equal/not_equal flag. Map might not be loaded.
    pub unsafe fn is_object_type(this: *mut Self, heap_object: Register, type_: InstanceType, map: Register) {
        if unique_map_of_instance_type(type_).to_bool() {
            Self::load_compressed_map(this, map, heap_object);
            Self::compare_instance_type_with_unique_compressed_map(this, map, type_);
            return;
        }
        Self::cmp_object_type(this, heap_object, type_, map);
    }

    /// Variant of the above, which compares against a type range rather than a
    /// single type (lower_limit and higher_limit are inclusive).
    ///
    /// Always use unsigned comparisons: below for a positive result.
    pub unsafe fn is_object_type_in_range(
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        scratch: Register,
    ) {
        rt::dcheck!(lower_limit < higher_limit);
        let mut range = unique_map_range_of_instance_type_range(lower_limit, higher_limit);
        if range.to_bool_2() {
            Self::load_compressed_map(this, scratch, heap_object);
            Self::compare_range(
                this,
                scratch,
                (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(&raw mut range)).first,
                (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(&raw mut range)).second,
            );
            return;
        }
        Self::load_map(this, scratch, heap_object);
        Self::cmp_instance_type_range(this, scratch, scratch, lower_limit, higher_limit);
    }

    /// Fast check if the object is a js receiver type. Assumes only primitive
    /// objects or js receivers are passed.
    pub unsafe fn jump_if_js_any_is_not_primitive(
        this: *mut Self,
        heap_object: Register,
        scratch: Register,
        target: *mut Label,
        distance: LabelDistance,
        cc: Condition,
    ) {
        check!(
            matches!(cc, Condition::UNSIGNED_LESS_THAN | Condition::UNSIGNED_GREATER_THAN_EQUAL),
            c"cc == Condition::kUnsignedLessThan || cc == Condition::kUnsignedGreaterThanEqual"
        );
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        Self::load_compressed_map(this, scratch, heap_object);
        Assembler::cmp_tagged(
            this as *mut Assembler,
            scratch,
            Immediate::new(crate::static_roots::NonJsReceiverMapLimit as i32),
        );
        Assembler::j(this as *mut Assembler, cc, target, distance);
    }

    /// Compare object type for heap object.
    /// Always use unsigned comparisons: above and below, not less and greater.
    /// Incoming register is heap_object and outgoing register is map.
    /// They may be the same register, and may be SCRATCH_REGISTER.
    pub unsafe fn cmp_object_type(this: *mut Self, heap_object: Register, type_: InstanceType, map: Register) {
        Self::load_map(this, map, heap_object);
        Self::cmp_instance_type(this, map, type_);
    }

    /// Compare instance type for map.
    /// Always use unsigned comparisons: above and below, not less and greater.
    pub unsafe fn cmp_instance_type(this: *mut Self, map: Register, type_: InstanceType) {
        Assembler::cmpw(
            this as *mut Assembler,
            field_operand(map, offset_of!(Map, instance_type) as i32),
            Immediate::new(type_ as i32),
        );
    }

    /// Compare instance type ranges for a map (low and high inclusive)
    /// Always use unsigned comparisons: below_equal for a positive result.
    pub unsafe fn cmp_instance_type_range(
        this: *mut Self,
        map: Register,
        instance_type_out: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) {
        rt::dcheck!(lower_limit < higher_limit);
        Assembler::movzxwl(
            this as *mut Assembler,
            instance_type_out,
            field_operand(map, offset_of!(Map, instance_type) as i32),
        );
        Self::compare_range(this, instance_type_out, lower_limit as u32, higher_limit as u32);
    }

    pub unsafe fn test_code_is_marked_for_deoptimization(this: *mut Self, code: Register) {
        let byte_with_deopt_bit_offset: i32 = 0 * BYTE_SIZE;
        let byte_with_deopt_bit_offset_in_bits = byte_with_deopt_bit_offset * 8;
        const { assert!((Code::FLAGS_OFFSET_END as i32 + 1 - Code::FLAGS_OFFSET as i32) * BITS_PER_BYTE == 32) };
        Assembler::testb_operand(
            this as *mut Assembler,
            field_operand(code, Code::FLAGS_OFFSET as i32 + byte_with_deopt_bit_offset),
            Immediate::new(1 << (Code::MARKED_FOR_DEOPTIMIZATION_BIT - byte_with_deopt_bit_offset_in_bits)),
        );
    }

    pub unsafe fn test_code_is_turbofanned(this: *mut Self, code: Register) {
        Assembler::testl(
            this as *mut Assembler,
            field_operand(code, Code::FLAGS_OFFSET as i32),
            Immediate::new(1 << Code::IS_TURBOFANNED_BIT),
        );
    }

    pub unsafe fn cleared_value(this: *const Self) -> Immediate { Immediate::new(CLEARED_WEAK_VALUE.base.ptr() as i32) }

    pub unsafe fn canonicalize_nan_with_src(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        // Subtracting 0.0 preserves all inputs except for signalling NaNs, which
        // become quiet NaNs. We use subsd rather than addsd because subsd preserves
        // -0.0 inputs: -0.0 + 0.0 = 0.0, but -0.0 - 0.0 = -0.0.
        SharedMacroAssemblerBase::xorpd(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        SharedMacroAssemblerBase::subsd_with_args(this as *mut SharedMacroAssemblerBase, dst, src, SCRATCH_DOUBLE_REG);
    }

    /// ---------------------------------------------------------------------------
    /// In-place weak references.
    pub unsafe fn load_weak_value(this: *mut Self, in_out: Register, target_if_cleared: *mut Label) {
        Assembler::cmpl(this as *mut Assembler, in_out, Immediate::new(CLEARED_WEAK_HEAP_OBJECT_LOWER32 as i32));
        Assembler::j(this as *mut Assembler, Condition::Equal, target_if_cleared, LabelDistance::Far);
        Assembler::andq_register_immediate(
            this as *mut Assembler,
            in_out,
            Immediate::new(!(WEAK_HEAP_OBJECT_MASK as i32)),
        );
    }

    pub unsafe fn emit_increment_counter(this: *mut Self, counter: *mut StatsCounter, value: i32) {
        rt::dcheck!(value > 0);
        if V8_FLAGS.native_code_counters.to_value() && StatsCounter::enabled(counter) {
            let counter_operand = Self::external_reference_as_operand_external_reference(
                this,
                ExternalReference::create_stats_counter(counter),
                SCRATCH_REGISTER,
            );
            // This operation has to be exactly 32-bit wide in case the external
            // reference table redirects the counter to a uint32_t dummy_stats_counter
            // field.
            if value == 1 {
                Assembler::incl(this as *mut Assembler, counter_operand);
            } else {
                Assembler::addl(this as *mut Assembler, counter_operand, Immediate::new(value));
            }
        }
    }

    pub unsafe fn emit_decrement_counter(this: *mut Self, counter: *mut StatsCounter, value: i32) {
        rt::dcheck!(value > 0);
        if V8_FLAGS.native_code_counters.to_value() && StatsCounter::enabled(counter) {
            let counter_operand = Self::external_reference_as_operand_external_reference(
                this,
                ExternalReference::create_stats_counter(counter),
                SCRATCH_REGISTER,
            );
            // This operation has to be exactly 32-bit wide in case the external
            // reference table redirects the counter to a uint32_t dummy_stats_counter
            // field.
            if value == 1 {
                Assembler::decl(this as *mut Assembler, counter_operand);
            } else {
                Assembler::subl(this as *mut Assembler, counter_operand, Immediate::new(value));
            }
        }
    }

    /// Invoke the JavaScript function in the given register. Changes the
    /// current context to the context in the function before invoking.
    pub unsafe fn invoke_function(
        this: *mut Self,
        function: Register,
        new_target: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
        argument_adaption_mode: ArgumentAdaptionMode,
    ) {
        // DCHECK_EQ(function, rdi);
        Self::load_tagged_field(this, RSI, field_operand(function, offset_of!(JSFunction, context) as i32));
        Self::invoke_function_code(this, RDI, new_target, actual_parameter_count, type_, argument_adaption_mode);
    }

    // ---------------------------------------------------------------------------
    // JavaScript invokes

    // The way we invoke JSFunctions differs depending on whether leaptiering is
    // enabled. As such, these functions exist in two variants. In the future,
    // leaptiering will be used on all platforms. At that point, the
    // non-leaptiering variants will disappear.

    /// Invoke the JavaScript function code by either calling or jumping.
    pub unsafe fn invoke_function_code(
        this: *mut Self,
        function: Register,
        new_target: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
        argument_adaption_mode: ArgumentAdaptionMode,
    ) {
        // You can't call a function without a valid frame.
        rt::dcheck!(
            !matches!(type_, InvokeType::Call) || MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase)
        );
        // DCHECK_EQ(function, rdi);
        // DCHECK_IMPLIES(new_target.is_valid(), new_target == rdx);
        let dispatch_handle = JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER;
        Assembler::movl(
            this as *mut Assembler,
            dispatch_handle,
            field_operand(function, offset_of!(JSFunction, dispatch_handle) as i32),
        );
        // On function call, call into the debugger if necessary.
        let mut debug_hook = Label::new();
        let mut continue_after_hook = Label::new();
        let debug_hook_active = ExternalReference::debug_hook_on_function_call_address(MacroAssemblerBase::isolate(
            this as *const MacroAssemblerBase,
        ));
        let debug_hook_active_operand =
            Self::external_reference_as_operand_external_reference(this, debug_hook_active, SCRATCH_REGISTER);
        Assembler::cmpb_operand_operand_immediate(this as *mut Assembler, debug_hook_active_operand, Immediate::new(0));
        Assembler::j(this as *mut Assembler, Condition::NotEqual, &raw mut debug_hook, LabelDistance::Far);
        Assembler::bind(this as *mut Assembler, &raw mut continue_after_hook);
        // Clear the new.target register if not given.
        if !new_target.base.is_valid() {
            Self::load_root(this, RDX, RootIndex::UndefinedValue);
        }
        if matches!(argument_adaption_mode, ArgumentAdaptionMode::Adapt) {
            let expected_parameter_count = RBX;
            Self::load_parameter_count_from_js_dispatch_table(this, expected_parameter_count, dispatch_handle);
            Self::invoke_prologue(this, expected_parameter_count, actual_parameter_count, type_);
        }
        // We call indirectly through the code field in the function to
        // allow recompilation to take effect without changing any of the
        // call sites.
        Self::load_entrypoint_from_js_dispatch_table(this, RCX, dispatch_handle);
        let mut done = Label::new();
        match type_ {
            InvokeType::Call => {
                Assembler::call_register(this as *mut Assembler, RCX);
                Assembler::jmp(this as *mut Assembler, &raw mut done, LabelDistance::Near);
            }
            InvokeType::Jump => {
                // The tail jump does not return, so jumping to `done` here would be
                // unreachable dead code.
                Assembler::jmp_register(this as *mut Assembler, RCX, false);
            }
        }
        // Deferred debug hook.
        Assembler::bind(this as *mut Assembler, &raw mut debug_hook);
        Self::call_debug_on_function_call(this, function, new_target, dispatch_handle, actual_parameter_count);
        Assembler::jmp(this as *mut Assembler, &raw mut continue_after_hook, LabelDistance::Far);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    /// ---------------------------------------------------------------------------
    /// Stack limit utilities
    pub unsafe fn stack_limit_as_operand(this: *mut Self, kind: StackLimitKind) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase));
        let offset = if matches!(kind, StackLimitKind::RealStackLimit) {
            IsolateData::real_jslimit_offset()
        } else {
            IsolateData::jslimit_offset()
        } as isize;
        check!(is_int32(offset), c"is_int32(offset)");
        {
            rt::local!(v = Operand::construct(ROOT_REGISTER, offset as i32));
            *v
        }
    }

    pub unsafe fn stack_overflow_check(
        this: *mut Self,
        num_args: Register,
        stack_overflow: *mut Label,
        stack_overflow_distance: LabelDistance,
    ) {
        // DCHECK_NE(num_args, SCRATCH_REGISTER);
        // Check the stack for overflow. We are not trying to catch
        // interruptions (e.g. debug break and preemption) here, so the "real stack
        // limit" is checked.
        Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, RSP);
        // Make SCRATCH_REGISTER the space we have left. The stack might already be
        // overflowed here which will cause SCRATCH_REGISTER to become negative.
        Assembler::subq_ps_operand(
            this as *mut Assembler,
            SCRATCH_REGISTER,
            Self::stack_limit_as_operand(this, StackLimitKind::RealStackLimit),
        );
        // TODO(victorgomes): Use ia32 approach with leaq, since it requires less
        // instructions.
        Assembler::sarq_register(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(SYSTEM_POINTER_SIZE_LOG2));
        // Check if the arguments will overflow the stack.
        Assembler::cmpq(this as *mut Assembler, SCRATCH_REGISTER, num_args);
        // Signed comparison.
        // TODO(victorgomes):  Save some bytes in the builtins that use stack checks
        // by jumping to a builtin that throws the exception.
        Assembler::j(this as *mut Assembler, Condition::LessEqual, stack_overflow, stack_overflow_distance);
    }

    /// Helper functions for generating invokes.
    pub unsafe fn invoke_prologue(
        this: *mut Self,
        expected_parameter_count: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
    ) {
        if expected_parameter_count.base.eq(actual_parameter_count.base) {
            Self::move_register(this, RAX, actual_parameter_count);
            return;
        }
        let mut regular_invoke = Label::new();
        // If overapplication or if the actual argument count is equal to the
        // formal parameter count, no need to push extra undefined values.
        Assembler::subq_ps_register_register(this as *mut Assembler, expected_parameter_count, actual_parameter_count);
        Assembler::j(this as *mut Assembler, Condition::LessEqual, &raw mut regular_invoke, LabelDistance::Far);
        let mut stack_overflow = Label::new();
        Self::stack_overflow_check(this, expected_parameter_count, &raw mut stack_overflow, LabelDistance::Far);
        // Underapplication. Move the arguments already in the stack, including the
        // receiver and the return address.
        let mut copy = Label::new();
        let mut check = Label::new();
        let src = R8;
        let dest = RSP;
        let num = R9;
        let current = R11;
        // DCHECK_EQ(actual_parameter_count, rax);
        // DCHECK(!are_aliased(expected_parameter_count, rax, src, num, current, SCRATCH_REGISTER));
        Assembler::movq(this as *mut Assembler, src, RSP);
        Assembler::leaq(this as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(
                v = Operand::construct_with_scale(expected_parameter_count, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0)
            );
            *v
        });
        Self::allocate_stack_space(this, SCRATCH_REGISTER);
        // Extra words are for the return address (if a jump).
        let extra_words: i32 = if matches!(type_, InvokeType::Call) { 0 } else { RETURN_ADDRESS_STACK_SLOT_COUNT };
        Assembler::leaq(this as *mut Assembler, num, {
            rt::local!(v = Operand::construct(RAX, extra_words));
            *v
        }); // Number of words to copy.
        Self::move_(this, current, 0);
        // Fall-through to the loop body because there are non-zero words to copy.
        Assembler::bind(this as *mut Assembler, &raw mut copy);
        Assembler::movq_operand(this as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(src, current, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
        Assembler::movq_register(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(dest, current, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
        Assembler::incq_register(this as *mut Assembler, current);
        Assembler::bind(this as *mut Assembler, &raw mut check);
        Assembler::cmpq(this as *mut Assembler, current, num);
        Assembler::j(this as *mut Assembler, Condition::Less, &raw mut copy, LabelDistance::Far);
        Assembler::leaq(this as *mut Assembler, R8, {
            rt::local!(v = Operand::construct_with_index(RSP, num, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
        // Fill remaining expected arguments with undefined values.
        Self::load_root(this, SCRATCH_REGISTER, RootIndex::UndefinedValue);
        let mut loop_ = Label::new();
        Assembler::bind(this as *mut Assembler, &raw mut loop_);
        Assembler::decq(this as *mut Assembler, expected_parameter_count);
        Assembler::movq_register(
            this as *mut Assembler,
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        R8,
                        expected_parameter_count,
                        ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                        0
                    )
                );
                *v
            },
            SCRATCH_REGISTER,
        );
        Assembler::j(this as *mut Assembler, Condition::Greater, &raw mut loop_, LabelDistance::Near);
        Assembler::jmp(this as *mut Assembler, &raw mut regular_invoke, LabelDistance::Far);
        Assembler::bind(this as *mut Assembler, &raw mut stack_overflow);
        {
            let _frame = rt::scoped(FrameScope::new(
                this,
                if MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase) {
                    StackFrame::NO_FRAME_TYPE
                } else {
                    StackFrame::INTERNAL
                },
            ));
            Self::call_runtime(this, FunctionId::ThrowStackOverflow);
            Assembler::int3(this as *mut Assembler); // This should be unreachable.
        }
        Assembler::bind(this as *mut Assembler, &raw mut regular_invoke);
    }

    /// On function call, call into the debugger.
    pub unsafe fn call_debug_on_function_call(
        this: *mut Self,
        fun: Register,
        new_target: Register,
        dispatch_handle: Register,
        actual_parameter_count: Register,
    ) {
        // Load receiver to pass it later to DebugOnFunctionCall hook.
        // Receiver is located on top of the stack if we have a frame (usually a
        // construct frame), or after the return address if we do not yet have a
        // frame.
        Assembler::movq_operand(this as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(
                v = Operand::construct(
                    RSP,
                    if MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase) {
                        0
                    } else {
                        SYSTEM_POINTER_SIZE
                    }
                )
            );
            *v
        });
        let _frame = rt::scoped(FrameScope::new(
            this,
            if MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase) {
                StackFrame::NO_FRAME_TYPE
            } else {
                StackFrame::INTERNAL
            },
        ));
        // We must not Smi-tag the dispatch handle, because its top bits are
        // meaningful; and we also don't need to, because its low bits are zero.
        const { assert!(JS_DISPATCH_HANDLE_SHIFT >= 1) };
        Self::push_register(this, dispatch_handle);
        Self::smi_tag(this, actual_parameter_count);
        Self::push_register(this, actual_parameter_count);
        Self::smi_untag(this, actual_parameter_count);
        if new_target.base.is_valid() {
            Self::push_register(this, new_target);
        }
        Self::push_register(this, fun);
        Self::push_register(this, fun);
        Self::push_register(this, SCRATCH_REGISTER);
        Self::call_runtime(this, FunctionId::DebugOnFunctionCall);
        Self::pop(this, fun);
        if new_target.base.is_valid() {
            Self::pop(this, new_target);
        }
        Self::pop(this, actual_parameter_count);
        Self::smi_untag(this, actual_parameter_count);
        Self::pop(this, dispatch_handle);
    }

    /// Generates function and stub prologue code.
    pub unsafe fn stub_prologue(this: *mut Self, type_: StackFrameType) {
        Assembler::pushq(this as *mut Assembler, RBP); // Caller's frame pointer.
        Assembler::movq(this as *mut Assembler, RBP, RSP);
        Self::push_immediate(this, Immediate::new(StackFrame::type_to_marker(type_)));
    }

    pub unsafe fn prologue(this: *mut Self) {
        Assembler::pushq(this as *mut Assembler, RBP); // Caller's frame pointer.
        Assembler::movq(this as *mut Assembler, RBP, RSP);
        Self::push_register(this, CONTEXT_REGISTER); // Callee's context.
        Self::push_register(this, JS_FUNCTION_REGISTER); // Callee's JS function.
        Self::push_register(this, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER); // Actual argument count.
    }

    /// Activation support.
    pub unsafe fn enter_frame(this: *mut Self, type_: StackFrameType) {
        Assembler::pushq(this as *mut Assembler, RBP);
        Assembler::movq(this as *mut Assembler, RBP, RSP);
        if !StackFrame::is_java_script(type_) {
            const { assert!(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET == -SYSTEM_POINTER_SIZE) };
            Self::push_immediate(this, Immediate::new(StackFrame::type_to_marker(type_)));
        }
        if type_ == StackFrame::WASM {
            Self::push_register(this, WASM_IMPLICIT_ARG_REGISTER);
        }
    }

    pub unsafe fn leave_frame(this: *mut Self, type_: StackFrameType) {
        // TODO(v8:11429): Consider passing BASELINE instead, and checking for
        // IsJSFrame or similar. Could then unify with manual frame leaves in the
        // interpreter too.
        if FlagValues::DEBUG_CODE.to_value() && !StackFrame::is_java_script(type_) {
            let mut ok = Label::new();
            Assembler::cmpq_operand(
                this as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RBP, CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET));
                    *v
                },
                Immediate::new(StackFrame::type_to_marker(type_)),
            );
            Assembler::j(this as *mut Assembler, Condition::Equal, &raw mut ok, LabelDistance::Near);
            Self::abort(this, AbortReason::StackFrameTypesMustMatch);
            Assembler::bind(this as *mut Assembler, &raw mut ok);
        }
        Assembler::movq(this as *mut Assembler, RSP, RBP);
        Assembler::popq(this as *mut Assembler, RBP);
    }

    /// Allocates an EXIT/BUILTIN_EXIT/API_CALLBACK_EXIT frame with given number
    /// of slots in non-GCed area.
    pub unsafe fn enter_exit_frame(this: *mut Self, extra_slots: i32, frame_type: StackFrameType) {
        rt::dcheck!(
            frame_type == StackFrame::EXIT
                || frame_type == StackFrame::BUILTIN_EXIT
                || frame_type == StackFrame::API_NAMED_ACCESSOR_EXIT
                || frame_type == StackFrame::API_CALLBACK_EXIT
        );
        // Set up the frame structure on the stack.
        // All constants are relative to the frame pointer of the exit frame.
        rt::dcheck!(FP_ON_STACK_SIZE + PC_ON_STACK_SIZE == ExitFrameConstants::CALLER_SP_DISPLACEMENT);
        rt::dcheck!(FP_ON_STACK_SIZE == CommonFrameConstants::CALLER_PC_OFFSET);
        rt::dcheck!(0 * SYSTEM_POINTER_SIZE == CommonFrameConstants::CALLER_FP_OFFSET);
        Assembler::pushq(this as *mut Assembler, RBP);
        Assembler::movq(this as *mut Assembler, RBP, RSP);
        Self::push_immediate(this, Immediate::new(StackFrame::type_to_marker(frame_type)));
        rt::dcheck!(-2 * SYSTEM_POINTER_SIZE == ExitFrameConstants::SP_OFFSET);
        Self::push_immediate(this, Immediate::new(0)); // Saved entry sp, patched below.
        // DCHECK(!are_aliased(rbp, CONTEXT_REGISTER));
        Assembler::movq_register(this as *mut Assembler, Self::as_mem_operand(this, IsolateFieldId::CEntryFP), RBP);
        Assembler::movq_register(
            this as *mut Assembler,
            Self::as_mem_operand(this, IsolateFieldId::Context),
            CONTEXT_REGISTER,
        );
        Self::allocate_stack_space_i32(this, extra_slots.wrapping_mul(SYSTEM_POINTER_SIZE));
        Self::align_stack_pointer(this);
        // Patch the saved entry sp.
        Assembler::movq_register(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, ExitFrameConstants::SP_OFFSET));
                *v
            },
            RSP,
        );
    }

    pub unsafe fn leave_exit_frame(this: *mut Self) {
        Assembler::leave(this as *mut Assembler);
        // Restore the current context from top and clear it in debug mode.
        Assembler::movq_operand(this as *mut Assembler, RSI, Self::as_mem_operand(this, IsolateFieldId::Context));
        // Clear the top frame.
        Self::move_operand_isize(this, Self::as_mem_operand(this, IsolateFieldId::CEntryFP), 0);
    }

    /// Load the native context slot with the current index.
    pub unsafe fn load_native_context_slot(this: *mut Self, dst: Register, index: i32) {
        // Load native context.
        Self::load_map(this, dst, RSI);
        Self::load_tagged_field(
            this,
            dst,
            field_operand(dst, offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32),
        );
        // Load value from native context.
        Self::load_tagged_field(this, dst, {
            rt::local!(v = Operand::construct(dst, Context::slot_offset(index)));
            *v
        });
    }

    /// Falls through and sets scratch_and_result to 0 on failure, jumps to
    /// on_result on success.
    pub unsafe fn try_load_optimized_osr_code(
        this: *mut Self,
        scratch_and_result: Register,
        min_opt_level: CodeKind,
        feedback_vector: Register,
        slot: FeedbackSlot,
        on_result: *mut Label,
        distance: LabelDistance,
    ) {
        let mut fallthrough = Label::new();
        let mut on_mark_deopt = Label::new();
        Self::load_tagged_field(
            this,
            scratch_and_result,
            field_operand(feedback_vector, FeedbackVector::offset_of_element_at(slot.to_int())),
        );
        Self::load_weak_value(this, scratch_and_result, &raw mut fallthrough);
        // Is it marked_for_deoptimization? If yes, clear the slot.
        // The entry references a CodeWrapper object. Unwrap it now.
        Self::load_code_pointer_field(
            this,
            scratch_and_result,
            field_operand(scratch_and_result, offset_of!(CodeWrapper, code) as i32),
            SCRATCH_REGISTER,
        );
        Self::test_code_is_marked_for_deoptimization(this, scratch_and_result);
        if matches!(min_opt_level, CodeKind::TURBOFAN_JS) {
            Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, &raw mut on_mark_deopt, LabelDistance::Near);
            Self::test_code_is_turbofanned(this, scratch_and_result);
            Assembler::j(this as *mut Assembler, Condition::NOT_ZERO, on_result, distance);
            Assembler::jmp(this as *mut Assembler, &raw mut fallthrough, LabelDistance::Far);
        } else {
            rt::dcheck!(matches!(min_opt_level, CodeKind::MAGLEV));
            Assembler::j(this as *mut Assembler, Condition::Equal, on_result, distance);
        }
        Assembler::bind(this as *mut Assembler, &raw mut on_mark_deopt);
        Self::store_tagged_field(
            this,
            field_operand(feedback_vector, FeedbackVector::offset_of_element_at(slot.to_int())),
            Self::cleared_value(this),
        );
        Assembler::bind(this as *mut Assembler, &raw mut fallthrough);
        Self::move_(this, scratch_and_result, 0);
    }

    /// Calculate the number of stack slots to reserve for arguments when calling a
    /// C function.
    // DCHECK_GE(num_arguments, 0);
    pub unsafe fn argument_stack_slots_for_c_function_call(num_arguments: i32) -> i32 {
        num_arguments.wrapping_sub(REGISTER_PASSED_ARGUMENTS).max(0)
    }

    /// Before calling a C-function from generated code, align arguments on stack.
    /// After aligning the frame, arguments must be stored in rsp[0], rsp[8],
    /// etc., not pushed. The argument count assumes all arguments are word sized.
    /// The number of slots reserved for arguments depends on platform. On Windows
    /// stack slots are reserved for the arguments passed in registers. On other
    /// platforms stack slots are only reserved for the arguments actually passed
    /// on the stack.
    pub unsafe fn prepare_call_c_function(this: *mut Self, num_arguments: i32) {
        let frame_alignment = OS::activation_frame_alignment();
        rt::dcheck!(frame_alignment != 0);
        rt::dcheck!(num_arguments >= 0);
        // Make stack end at alignment and allocate space for arguments and old rsp.
        Assembler::movq(this as *mut Assembler, SCRATCH_REGISTER, RSP);
        rt::dcheck!(is_power_of_two_i32(frame_alignment));
        let argument_slots_on_stack = Self::argument_stack_slots_for_c_function_call(num_arguments);
        Self::allocate_stack_space_i32(this, argument_slots_on_stack.wrapping_add(1).wrapping_mul(SYSTEM_POINTER_SIZE));
        Assembler::andq_register_immediate(this as *mut Assembler, RSP, Immediate::new(frame_alignment.wrapping_neg()));
        Assembler::movq_register(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, argument_slots_on_stack.wrapping_mul(SYSTEM_POINTER_SIZE)));
                *v
            },
            SCRATCH_REGISTER,
        );
    }

    /// Calls a C function and cleans up the space for arguments allocated
    /// by prepare_call_c_function. The called function is not allowed to trigger a
    /// garbage collection, since that might move the code and invalidate the
    /// return address (unless this is somehow accounted for by the called
    /// function).
    pub unsafe fn call_c_function(
        this: *mut Self,
        function: ExternalReference,
        num_arguments: i32,
        set_isolate_data_slots: SetIsolateDataSlots,
        return_location: *mut Label,
    ) -> i32 {
        // Note: The "CallCFunction" code comment will be generated by the other
        // call_c_function method called below.
        Self::load_address(this, RAX, function);
        Self::call_c_function_register(
            this,
            RAX,
            num_arguments,
            set_isolate_data_slots,
            return_location,
            CodeSandboxingMode::Unsandboxed,
        )
    }

    pub unsafe fn call_c_function_register(
        this: *mut Self,
        function: Register,
        num_arguments: i32,
        set_isolate_data_slots: SetIsolateDataSlots,
        return_location: *mut Label,
        target_sandboxing_mode: CodeSandboxingMode,
    ) -> i32 {
        // DCHECK_LE(num_arguments, kMaxCParameters);
        rt::dcheck!(MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase));
        // Check stack alignment.
        if FlagValues::DEBUG_CODE.to_value() {
            Self::check_stack_alignment(this);
        }
        let previous_mode = Self::switch_sandboxing_mode_before_call_if_needed(this, target_sandboxing_mode);
        // Save the frame pointer and PC so that the stack layout remains iterable,
        // even without an ExitFrame which normally exists between JS and C frames.
        let mut get_pc = Label::new();
        if matches!(set_isolate_data_slots, SetIsolateDataSlots::Yes) {
            // DCHECK(!are_aliased(SCRATCH_REGISTER, function));
            Assembler::leaq(this as *mut Assembler, SCRATCH_REGISTER, Operand::new(&raw mut get_pc, 0));
            check!(
                MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase),
                c"root_array_available()"
            );
            Assembler::movq_register(
                this as *mut Assembler,
                Self::external_reference_as_operand(this, IsolateFieldId::FastCCallCallerPC),
                SCRATCH_REGISTER,
            );
            Assembler::movq_register(
                this as *mut Assembler,
                Self::external_reference_as_operand(this, IsolateFieldId::FastCCallCallerFP),
                RBP,
            );
        }
        Assembler::call_register(this as *mut Assembler, function);
        let call_pc_offset = AssemblerBase::pc_offset(this as *const AssemblerBase);
        Assembler::bind(this as *mut Assembler, &raw mut get_pc);
        if !return_location.is_null() {
            Assembler::bind(this as *mut Assembler, return_location);
        }
        rt::dcheck!(OS::activation_frame_alignment() != 0);
        rt::dcheck!(num_arguments >= 0);
        let argument_slots_on_stack = Self::argument_stack_slots_for_c_function_call(num_arguments);
        // Restoring the stack pointer has to happen right after the call. The
        // deoptimizer may overwrite everything after restoring the SP.
        Assembler::movq_operand(this as *mut Assembler, RSP, {
            rt::local!(v = Operand::construct(RSP, argument_slots_on_stack.wrapping_mul(SYSTEM_POINTER_SIZE)));
            *v
        });
        if matches!(set_isolate_data_slots, SetIsolateDataSlots::Yes) {
            // We don't unset the PC; the FP is the source of truth.
            Assembler::movq_immediate_operand(
                this as *mut Assembler,
                Self::external_reference_as_operand(this, IsolateFieldId::FastCCallCallerFP),
                Immediate::new(0),
            );
        }
        Self::switch_sandboxing_mode_after_call_if_needed(this, previous_mode);
        call_pc_offset
    }

    pub unsafe fn memory_chunk_header_from_object(this: *mut Self, object: Register, header: Register) {
        let alignment_mask: isize = 262143;
        if header.base.eq(object.base) {
            Assembler::andq_register_immediate(this as *mut Assembler, header, Immediate::new(!alignment_mask as i32));
        } else {
            Assembler::movq_immediate_register(this as *mut Assembler, header, Immediate::new(!alignment_mask as i32));
            Assembler::andq_register_register(this as *mut Assembler, header, object);
        }
    }

    pub unsafe fn check_page_flag(
        this: *mut Self,
        object: Register,
        scratch: Register,
        mask: i32,
        cc: Condition,
        condition_met: *mut Label,
        condition_met_distance: LabelDistance,
    ) {
        rt::dcheck!(matches!(cc, Condition::ZERO | Condition::NOT_ZERO));
        Self::memory_chunk_header_from_object(this, object, scratch);
        if mask < 1 << BITS_PER_BYTE {
            Assembler::testb_operand(
                this as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(scratch, MemoryChunk::flags_offset() as i32));
                    *v
                },
                Immediate::new(mask as u8 as i32),
            );
        } else {
            Assembler::testl::<Operand, _>(
                this as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(scratch, MemoryChunk::flags_offset() as i32));
                    *v
                },
                Immediate::new(mask),
            );
        }
        Assembler::j(this as *mut Assembler, cc, condition_met, condition_met_distance);
    }

    pub unsafe fn jump_if_marking(this: *mut Self, is_marking: *mut Label, condition_met_distance: LabelDistance) {
        Assembler::cmpb_operand_operand_immediate(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::is_marking_flag_offset()));
                *v
            },
            Immediate::new(0),
        );
        Assembler::j(this as *mut Assembler, Condition::NotEqual, is_marking, condition_met_distance);
    }

    pub unsafe fn jump_if_not_marking(this: *mut Self, not_marking: *mut Label, condition_met_distance: LabelDistance) {
        Assembler::cmpb_operand_operand_immediate(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::is_marking_flag_offset()));
                *v
            },
            Immediate::new(0),
        );
        Assembler::j(this as *mut Assembler, Condition::Equal, not_marking, condition_met_distance);
    }

    pub unsafe fn pre_check_skipped_write_barrier(
        this: *mut Self,
        object: Register,
        value: Register,
        scratch: Register,
        ok: *mut Label,
    ) {
        // DCHECK(!are_aliased(object, scratch));
        // DCHECK(!are_aliased(value, scratch));
        // The most common case: Static write barrier elimination is allowed on the
        // last young allocation.
        Assembler::leaq(this as *mut Assembler, scratch, {
            rt::local!(v = Operand::construct(object, -HEAP_OBJECT_TAG));
            *v
        });
        Assembler::cmpq_register_operand(this as *mut Assembler, scratch, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::last_young_allocation_offset()));
            *v
        });
        Assembler::j(this as *mut Assembler, Condition::Equal, ok, LabelDistance::Far);
        Self::jump_if_unsigned_less_than(this, value, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as i32, ok);
        let mut not_ok = Label::new();
        // Handle allocation folding, allow WB removal if:
        //   LAB start <= last_young_allocation < (object address+1) < LAB top
        // Note that object has tag bit set, so object == object address+1.

        // Check LAB start <= last_young_allocation.
        Assembler::movq_operand(this as *mut Assembler, scratch, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::last_young_allocation_offset()));
            *v
        });
        Assembler::cmpq_register_operand(this as *mut Assembler, scratch, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::new_allocation_info_start_offset()));
            *v
        });
        Assembler::j(this as *mut Assembler, Condition::UNSIGNED_LESS_THAN, &raw mut not_ok, LabelDistance::Far);
        // Check last_young_allocation < (object address+1).
        Assembler::cmpq(this as *mut Assembler, scratch, object);
        Assembler::j(
            this as *mut Assembler,
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
            &raw mut not_ok,
            LabelDistance::Far,
        );
        // Check (object address+1) < LAB top.
        Assembler::cmpq_register_operand(this as *mut Assembler, object, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::new_allocation_info_top_offset()));
            *v
        });
        Assembler::j(this as *mut Assembler, Condition::UNSIGNED_LESS_THAN, ok, LabelDistance::Far);
        // Slow path: Potentially check more cases in C++.
        Assembler::bind(this as *mut Assembler, &raw mut not_ok);
    }

    pub unsafe fn check_mark_bit(
        this: *mut Self,
        object: Register,
        scratch0: Register,
        scratch1: Register,
        cc: Condition,
        condition_met: *mut Label,
        condition_met_distance: LabelDistance,
    ) {
        rt::dcheck!(matches!(cc, Condition::CARRY | Condition::NOT_CARRY));
        rt::dcheck!(!are_aliased(object, scratch0, scratch1));
        // Computing cell.
        Self::memory_chunk_header_from_object(this, object, scratch0);
        Assembler::movl::<_, Operand>(this as *mut Assembler, scratch0, {
            rt::local!(v = Operand::construct(scratch0, MemoryChunk::metadata_index_offset() as i32));
            *v
        });
        Assembler::andl_register_immediate(
            this as *mut Assembler,
            scratch0,
            Immediate::new(MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE_MASK as i32),
        );
        Assembler::shll_register(this as *mut Assembler, scratch0, Immediate::new(SYSTEM_POINTER_SIZE_LOG2));
        Self::load_address(this, scratch1, ExternalReference::memory_chunk_metadata_table_address());
        Assembler::movq_operand(this as *mut Assembler, scratch0, {
            rt::local!(v = Operand::construct_with_index(scratch1, scratch0, ScaleFactor::Times1, 0));
            *v
        });
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            Self::push_register(this, object);
            Assembler::movq_operand(this as *mut Assembler, scratch1, {
                rt::local!(v = Operand::construct(scratch0, BasePage::area_start_offset() as i32));
                *v
            });
            Self::memory_chunk_header_from_object(this, scratch1, scratch1);
            Self::memory_chunk_header_from_object(this, object, object);
            Assembler::cmpq(this as *mut Assembler, object, scratch1);
            Self::check(this, Condition::Equal, AbortReason::MetadataAreaStartDoesNotMatch);
            Self::pop(this, object);
        }
        Assembler::addq_immediate_register(
            this as *mut Assembler,
            scratch0,
            Immediate::new(MutablePage::marking_bitmap_offset() as i32),
        );
        Assembler::movq(this as *mut Assembler, scratch1, object);
        Assembler::andq_register_immediate(
            this as *mut Assembler,
            scratch1,
            Immediate::new(MemoryChunk::get_alignment_mask_for_assembler() as i32),
        );
        // It's important not to fold the next two shifts.
        Assembler::shrq_register(
            this as *mut Assembler,
            scratch1,
            Immediate::new(TAGGED_SIZE_LOG2.wrapping_add(MarkingBitmap::BITS_PER_CELL_LOG2 as i32)),
        );
        Assembler::shlq_register(this as *mut Assembler, scratch1, Immediate::new(BITS_PER_BYTE_LOG2));
        Assembler::addq_register_register(this as *mut Assembler, scratch0, scratch1);
        // Computing mask.
        Assembler::movq(this as *mut Assembler, scratch1, object);
        Assembler::andq_register_immediate(
            this as *mut Assembler,
            scratch1,
            Immediate::new(MemoryChunk::get_alignment_mask_for_assembler() as i32),
        );
        Assembler::shrq_register(this as *mut Assembler, scratch1, Immediate::new(TAGGED_SIZE_LOG2));
        Assembler::andq_register_immediate(
            this as *mut Assembler,
            scratch1,
            Immediate::new(MarkingBitmap::BIT_INDEX_MASK as i32),
        );
        Assembler::btq(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(scratch0, 0));
                *v
            },
            scratch1,
        );
        Assembler::j(this as *mut Assembler, cc, condition_met, condition_met_distance);
    }

    /// Compute the start of the generated instruction stream from the current PC.
    /// This is an alternative to embedding the {code_object} handle as a reference.
    pub unsafe fn compute_code_start_address(this: *mut Self, dst: Register) {
        let mut current = Label::new();
        Assembler::bind(this as *mut Assembler, &raw mut current);
        let pc = AssemblerBase::pc_offset(this as *const AssemblerBase);
        // Load effective address to get the address of the current instruction.
        Assembler::leaq(this as *mut Assembler, dst, Operand::new(&raw mut current, pc.wrapping_neg()));
    }

    pub unsafe fn assert_not_deoptimized(this: *mut Self, scratch: Register) {
        let offset = InstructionStream::CODE_OFFSET as i32 - InstructionStream::HEADER_SIZE as i32;
        Self::load_protected_pointer_field(this, scratch, {
            rt::local!(v = Operand::construct(JAVA_SCRIPT_CALL_CODE_START_REGISTER, offset));
            *v
        });
        Self::test_code_is_marked_for_deoptimization(this, scratch);
    }

    pub unsafe fn call_for_deoptimization(
        this: *mut Self,
        target: Builtin,
        p2: i32,
        exit: *mut Label,
        kind: DeoptimizeKind,
        ret_: *mut Label,
        p6: *mut Label,
    ) {
        // Note: Assembler::call is used here on purpose to guarantee fixed-size
        // exits even on Atom CPUs; see MacroAssembler::Call for Atom-specific
        // performance tuning which emits a different instruction sequence.
        Assembler::call_operand(this as *mut Assembler, Self::entry_from_builtin_as_operand(this, target));
        rt::dcheck!(
            Assembler::size_of_code_generated_since(this as *mut Assembler, exit)
                == if matches!(kind, DeoptimizeKind::Lazy | DeoptimizeKind::LazyAfterFastCall) {
                    *LAZY_DEOPT_EXIT_SIZE.p()
                } else {
                    *EAGER_DEOPT_EXIT_SIZE.p()
                }
        );
    }

    pub unsafe fn trap(this: *mut Self) { Assembler::int3(this as *mut Assembler); }

    pub unsafe fn debug_break(this: *mut Self) { Assembler::int3(this as *mut Assembler); }
}

/// Calls an API function. Allocates HandleScope, extracts returned value
/// from handle and propagates exceptions. Clobbers C argument registers
/// and C caller-saved registers. Restores context. On return removes
///   (*argc_operand + slots_to_drop_on_return) * SYSTEM_POINTER_SIZE
/// (GCed, includes the call JS arguments space and the additional space
/// allocated for the fast call).
pub unsafe fn call_api_function_and_return(
    masm: *mut MacroAssembler,
    with_profiling: bool,
    function_address: Register,
    thunk_ref: ExternalReference,
    thunk_arg: Register,
    slots_to_drop_on_return: i32,
    argc_operand: *mut Operand,
    return_value_operand: Operand,
    handle_interceptor_result: bool,
) {
    let mut propagate_exception = Label::new();
    let mut delete_allocated_handles = Label::new();
    let mut leave_exit_frame = Label::new();
    let isolate = MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase);
    let next_mem_op = MacroAssembler::external_reference_as_operand_external_reference(
        masm,
        ExternalReference::handle_scope_next_address(isolate),
        NO_REG,
    );
    let limit_mem_op = MacroAssembler::external_reference_as_operand_external_reference(
        masm,
        ExternalReference::handle_scope_limit_address(isolate),
        NO_REG,
    );
    let level_mem_op = MacroAssembler::external_reference_as_operand_external_reference(
        masm,
        ExternalReference::handle_scope_level_address(isolate),
        NO_REG,
    );
    let return_value = RAX;
    let scratch = (*C_ARG_REGS.p())[3];
    // Allocate HandleScope in callee-saved registers.
    // We will need to restore the HandleScope after the call to the API function,
    // by allocating it in callee-saved registers it'll be preserved by C code.
    let prev_next_address_reg = R12;
    let prev_limit_reg = R15;
    // C arguments (C_ARG_REGS[0/1/2]) are expected to be initialized outside, so
    // this function must not corrupt them. SCRATCH_REGISTER might be used
    // implicitly by the macro assembler.
    // DCHECK(!are_aliased(C_ARG_REGS[0], C_ARG_REGS[1], C_ARG_REGS[2], return_value, scratch, SCRATCH_REGISTER,
    //     prev_next_address_reg, prev_limit_reg));
    // function_address and thunk_arg might overlap but this function must not
    // corrupt them until the call is made (i.e. overlap with return_value is
    // fine).
    // DCHECK(!are_aliased(thunk_arg, scratch, SCRATCH_REGISTER, prev_next_address_reg, prev_limit_reg));
    Assembler::movq_operand(masm as *mut Assembler, prev_next_address_reg, next_mem_op);
    Assembler::movq_operand(masm as *mut Assembler, prev_limit_reg, limit_mem_op);
    Assembler::addl(masm as *mut Assembler, level_mem_op, Immediate::new(1));
    rt::dcheck!(matches!(
        MacroAssemblerBase::sandboxing_mode(masm as *const MacroAssemblerBase),
        CodeSandboxingMode::Sandboxed
    ));
    MacroAssembler::exit_sandbox(masm);
    let mut profiler_or_side_effects_check_enabled = Label::new();
    let mut done_api_call = Label::new();
    let mut done_reading_result = Label::new();
    if with_profiling {
        AssemblerBase::record_comment(
            masm as *mut AssemblerBase,
            string_view::of(c"Check if profiler or side effects check is enabled"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_824_VALUE.p() }),
        );
        Assembler::cmpb_operand_operand_immediate(
            masm as *mut Assembler,
            MacroAssembler::external_reference_as_operand(masm, IsolateFieldId::ExecutionMode),
            Immediate::new(0),
        );
        Assembler::j(
            masm as *mut Assembler,
            Condition::NOT_ZERO,
            &raw mut profiler_or_side_effects_check_enabled,
            LabelDistance::Far,
        );
    }
    AssemblerBase::record_comment(
        masm as *mut AssemblerBase,
        string_view::of(c"Call the api function directly."),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_106_VALUE.p() }),
    );
    Assembler::call_register(masm as *mut Assembler, function_address);
    Assembler::bind(masm as *mut Assembler, &raw mut done_api_call);
    if handle_interceptor_result {
        // Skip reading return value if the callback returned kInterceptedNo,
        // this would make the builtin return NOT_INTERCEPTED_SENTINEL value.
        // Size is important here, otherwise the C++ function could have returned
        // one- or two-byte value with junk in the upper part.
        Assembler::testb_register(masm as *mut Assembler, return_value, return_value);
        Assembler::j(masm as *mut Assembler, Condition::NOT_ZERO, &raw mut done_reading_result, LabelDistance::Far);
    }
    AssemblerBase::record_comment(
        masm as *mut AssemblerBase,
        string_view::of(c"Load the value from ReturnValue"),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_804_VALUE.p() }),
    );
    Assembler::movq_operand(masm as *mut Assembler, return_value, return_value_operand);
    Assembler::bind(masm as *mut Assembler, &raw mut done_reading_result);
    Assembler::subl(masm as *mut Assembler, level_mem_op, Immediate::new(1));
    Assembler::movq_register(masm as *mut Assembler, next_mem_op, prev_next_address_reg);
    Assembler::cmpq_register_operand(masm as *mut Assembler, prev_limit_reg, limit_mem_op);
    Assembler::j(masm as *mut Assembler, Condition::NotEqual, &raw mut delete_allocated_handles, LabelDistance::Far);
    AssemblerBase::record_comment(
        masm as *mut AssemblerBase,
        string_view::of(c"Leave the API exit frame."),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_447_VALUE.p() }),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut leave_exit_frame);
    let argc_reg = prev_limit_reg;
    if !argc_operand.is_null() {
        Assembler::movq_operand(masm as *mut Assembler, argc_reg, *argc_operand);
    }
    MacroAssembler::leave_exit_frame(masm);
    MacroAssembler::enter_sandbox(masm);
    MacroAssembler::compare_root(
        masm,
        MacroAssembler::external_reference_as_operand_external_reference(
            masm,
            ExternalReference::exception_address(isolate),
            NO_REG,
        ),
        RootIndex::TheHoleValue,
    );
    Assembler::j(masm as *mut Assembler, Condition::NotEqual, &raw mut propagate_exception, LabelDistance::Far);
    // This check doesn't make sense for sandbox testing since
    // Sandbox.getObjectAt(..) might legitimately return non-JSAny values
    // and this check just hinders debugging.
    if FlagValues::DEBUG_CODE.to_value() {
        let mut ok = Label::new();
        if handle_interceptor_result {
            MacroAssembler::cmp(masm, return_value, NOT_INTERCEPTED_SENTINEL as i32);
            Assembler::j(masm as *mut Assembler, Condition::Equal, &raw mut ok, LabelDistance::Far);
        }
        Assembler::bind(masm as *mut Assembler, &raw mut ok);
    }
    if argc_operand.is_null() {
        rt::dcheck!(slots_to_drop_on_return != 0);
        // {slots_to_drop_on_return} is expected to account for argument padding.
        MacroAssembler::ret_with_bytes_dropped(
            masm,
            slots_to_drop_on_return.wrapping_mul(SYSTEM_POINTER_SIZE),
            scratch,
        );
    } else {
        MacroAssembler::pop_return_address_to(masm, scratch);
        // {argc_operand} was loaded into {argc_reg} above.
        Assembler::leaq(masm as *mut Assembler, RSP, {
            rt::local!(
                v = Operand::construct_with_index(
                    RSP,
                    argc_reg,
                    ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                    slots_to_drop_on_return.wrapping_mul(SYSTEM_POINTER_SIZE)
                )
            );
            *v
        });
        // Push and ret (instead of jmp) to keep the RSB and the CET shadow stack
        // balanced.
        MacroAssembler::push_return_address_from(masm, scratch);
        Assembler::ret(masm as *mut Assembler, 0);
    }
    if with_profiling {
        // Call the api function via thunk wrapper.
        Assembler::bind(masm as *mut Assembler, &raw mut profiler_or_side_effects_check_enabled);
        // Additional parameter if provided.
        if thunk_arg.base.is_valid() {
            let thunk_arg_mem_op =
                MacroAssembler::external_reference_as_operand(masm, IsolateFieldId::ApiCallbackThunkArgument);
            Assembler::movq_register(masm as *mut Assembler, thunk_arg_mem_op, thunk_arg);
        }
        MacroAssembler::call_external_reference(masm, thunk_ref);
        Assembler::jmp(masm as *mut Assembler, &raw mut done_api_call, LabelDistance::Far);
    }
    AssemblerBase::record_comment(
        masm as *mut AssemblerBase,
        string_view::of(c"An exception was thrown. Propagate it."),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_393_VALUE.p() }),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut propagate_exception);
    MacroAssembler::tail_call_runtime(masm, FunctionId::PropagateException);
    Assembler::bind(masm as *mut Assembler, &raw mut delete_allocated_handles);
    Assembler::movq_register(masm as *mut Assembler, limit_mem_op, prev_limit_reg);
    // Save the return value in a callee-save register.
    let saved_result = prev_limit_reg;
    Assembler::movq(masm as *mut Assembler, saved_result, return_value);
    MacroAssembler::load_address(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
    MacroAssembler::call_external_reference(masm, ExternalReference::delete_handle_scope_extensions());
    Assembler::movq(masm as *mut Assembler, return_value, saved_result);
    Assembler::jmp(masm as *mut Assembler, &raw mut leave_exit_frame, LabelDistance::Far);
}
