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
use crate::lib::optional::optional_2;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_12_VALUE, SOURCE_LOCATION_IMPL_155_VALUE, SOURCE_LOCATION_IMPL_435_VALUE,
    SOURCE_LOCATION_IMPL_515_VALUE, SOURCE_LOCATION_IMPL_719_VALUE, source_location,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::lib::variant::{UnionZone, __traits_2, variant_3};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BitField, BitFieldUnion};
use crate::src::base::bits::{count_leading_zeros64, count_trailing_zeros, count_trailing_zeros64, which_power_of_two};
use crate::src::base::bounds::is_in_range_root_index;
use crate::src::base::build_config::{PAGE_SIZE_BITS, RETURN_ADDRESS_STACK_SLOT_COUNT};
use crate::src::base::logging::{check, check_5, check_eq, unreachable, v8_fatal};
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
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    Addsd, Addss, Movd, STACK_SAVED_SAVED_FP_SIZE, SharedMacroAssembler, Vaddsd, Vaddss, Vmovd,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Immediate64, MaskingType, OpMask, Operand, RoundingMode, ScaleFactor,
    negate_condition, use_apx_setzucc, use_avx10_1,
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
    SIMD256_SIZE, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, SaveFPRegsMode, StubCallMode, TAGGED_SIZE,
    TAGGED_SIZE_LOG2, WEAK_HEAP_OBJECT_MASK, WasmCodePointer, ZAP_VALUE,
};
use crate::src::copies::base::bits::{
    count_leading_zeros_u32, count_leading_zeros_usize, count_population_u32, count_population_usize,
    count_trailing_zeros_u32,
};
use crate::src::copies::base::iterator::reversed_register;
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_xmm_register, cmp_eq_impl_lhs_ymm_register};
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants};
use crate::src::execution::frames::{StackFrame, StackFrameType, StackHandlerConstants};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::heap::base::basic_slot_set::{
    BITS_PER_CELL, BITS_PER_CELL_LOG2, BasicSlotSet, CELLS_PER_BUCKET, NUM_BUCKETS_SIZE,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_constants::MemoryChunkConstants;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::init::isolate_group::BasePageTableEntry;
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
use rt::{Place as _, Ptr, Text as _};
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
    pub unsafe fn index(&self, index: i32) -> Operand { self.get_argument_operand(index) }

    #[inline]
    pub unsafe fn get_receiver_operand(&self) -> Operand { self.get_argument_operand(0) }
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

rt::derives!(MacroAssembler, base: SharedMacroAssembler);

impl MacroAssembler {
    #[inline]
    pub unsafe fn construct_zone_zone(
        &self,
        p1: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        p2: AssemblerOptions,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_2::<
            variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
            AssemblerOptions,
        >(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: Ptr<Isolate>,
        p2: CodeObjectRequired,
        p3: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct(self, p1, p2, p3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_zone(
        &self,
        p1: Ptr<Isolate>,
        p2: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_2::<
            Ptr<Isolate>,
            variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        >(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_zone_assembler_options(
        &self,
        p1: Ptr<Isolate>,
        p2: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        p3: AssemblerOptions,
        p4: CodeObjectRequired,
        p5: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_zone(self, p1, p2, p3, p4, p5);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_VTABLE));
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_assembler_options(
        &self,
        p1: Ptr<Isolate>,
        p2: Ptr<AssemblerOptions>,
        p3: CodeObjectRequired,
        p4: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        SharedMacroAssembler::construct_2::<Ptr<Isolate>, Ptr<AssemblerOptions>>(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedMacroAssembler::destroy(self); }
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
    pub unsafe fn push_return_address_from(&self, src: Register) { self.pushq(src); }

    #[inline]
    pub unsafe fn pop_return_address_to(&self, dst: Register) { self.popq(dst); }

    #[inline]
    pub unsafe fn push(&self, index: TaggedTaggedIndex) { self.push_immediate(Immediate::new(index.ptr() as i32)); }

    #[inline]
    pub unsafe fn cmp_tagged(&self, src1: Register, src2: Register) {
        Assembler::cmp_tagged::<Register, Register>(self, src1, src2);
    }

    #[inline]
    pub unsafe fn jump_if(&self, cond: Condition, a: Register, b: i32, dest: Ptr<Label>) {
        self.cmpl::<Register, Immediate>(a, Immediate::new(b));
        self.j(cond, dest, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn jump_if_equal(&self, a: Register, b: i32, dest: Ptr<Label>) {
        self.jump_if(Condition::Equal, a, b, dest);
    }

    #[inline]
    pub unsafe fn jump_if_less_than(&self, a: Register, b: i32, dest: Ptr<Label>) {
        self.jump_if(Condition::Less, a, b, dest);
    }

    #[inline]
    pub unsafe fn jump_if_unsigned_less_than(&self, a: Register, b: i32, dest: Ptr<Label>) {
        self.jump_if(Condition::Below, a, b, dest);
    }

    #[inline]
    pub unsafe fn move_(&self, dst: Register, x: isize) {
        if x == 0 {
            self.xorl_register::<Register>(dst, dst);
            // The following shorter sequence for uint8 causes performance
            // regressions:
            // xorl(dst, dst); movb(dst, Immediate(static_cast<uint32_t>(x)));
        } else if is_uint32_isize(x) {
            self.movl::<Register, Immediate>(dst, Immediate::new(x as i32));
        } else if is_int32(x) {
            // "movq reg64, imm32" is sign extending.
            Assembler::movq::<Register, Immediate>(self, dst, Immediate::new(x as i32));
        } else {
            Assembler::movq::<Register, Immediate64>(self, dst, Immediate64::new(x));
        }
    }

    #[inline]
    pub unsafe fn move_operand(&self, dst: Operand, source: TaggedSmi) {
        let constant = self.get_smi_constant(source);
        Assembler::movq::<Operand, Register>(self, dst, constant);
    }

    #[inline]
    pub unsafe fn move_tagged_index(&self, dst: Register, source: TaggedTaggedIndex) {
        self.move_(dst, source.ptr() as isize);
    }

    #[inline]
    pub unsafe fn move_xmm_register(&self, dst: XMMRegister, src: f32) {
        self.move_xmm_register_u32(dst, bit_cast::<u32, _>(src.p()));
    }

    #[inline]
    pub unsafe fn move_xmm_register_f64(&self, dst: XMMRegister, src: f64) {
        self.move_xmm_register_usize(dst, bit_cast::<usize, _>(src.p()));
    }

    /// Loads a pointer into a register with a relocation mode.
    #[inline]
    pub unsafe fn move_usize(&self, dst: Register, ptr: usize, rmode: RelocInfoMode) {
        // This method must not be used with heap object references. The stored
        // address is not GC safe. Use the handle version instead.
        rt::dcheck!(matches!(rmode, RelocInfoMode::NO_INFO) || rmode as i32 > RelocInfoMode::LAST_GCED_ENUM as i32);
        Assembler::movq::<Register, Immediate64>(self, dst, Immediate64::new_usize(ptr, rmode));
    }

    #[inline]
    pub unsafe fn as_mem_operand(&self, id: IsolateFieldId) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(self));
        rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::get_offset(id)));
        *v
    }

    #[inline]
    pub unsafe fn external_reference_as_operand(&self, id: IsolateFieldId) -> Operand {
        self.external_reference_as_operand_external_reference(ExternalReference::create(id), NO_REG)
    }

    #[inline]
    pub unsafe fn call(&self, reg: Register) { Assembler::call_register(self, reg); }

    #[inline]
    pub unsafe fn call_label(&self, target: Ptr<Label>) { Assembler::call(self, target); }

    /// Calls Abort(msg) if the condition cc is not satisfied.
    /// Use --debug_code to enable.
    #[inline]
    pub unsafe fn assert(&self, cc: Condition, reason: AbortReason) {}

    /// Abort execution if a 64 bit register containing a 32 bit payload does not
    /// have zeros in the top 32 bits, enabled via --debug-code.
    #[inline]
    pub unsafe fn assert_zero_extended(&self, reg: Register) {}

    #[inline]
    pub unsafe fn canonicalize_nan(&self, reg: XMMRegister) { self.canonicalize_nan_with_src(reg, reg); }

    #[inline]
    pub unsafe fn allocate_stack_space(&self, bytes: Register) { self.subq_ps::<Register, Register>(RSP, bytes); }

    #[inline]
    pub unsafe fn allocate_stack_space_i32(&self, bytes: i32) {
        rt::dcheck!(bytes >= 0);
        if bytes == 0 {
            return;
        }
        self.subq_ps::<Register, Immediate>(RSP, Immediate::new(bytes));
    }

    #[inline]
    pub unsafe fn initialize_root_register(&self) {
        let isolate_root = ExternalReference::isolate_root(self.isolate());
        self.move_external_reference(ROOT_REGISTER, isolate_root);
        self.load_root_relative(PTR_COMPR_CAGE_BASE_REGISTER, IsolateData::cage_base_offset());
    }

    /// Define an exception handler and bind a label.
    #[inline]
    pub unsafe fn bind_exception_handler(&self, label: Ptr<Label>) { self.bind_jump_target(label); }

    /// Bind a jump target and mark it as a valid code entry.
    #[inline]
    pub unsafe fn bind_jump_target(&self, label: Ptr<Label>) {
        self.bind(label);
        self.code_entry();
    }

    /// Load a code pointer field.
    /// These are special versions of trusted pointers that, when the sandbox is
    /// enabled, reference code objects through the trusted pointer table.
    #[inline]
    pub unsafe fn load_code_pointer_field(&self, destination: Register, field_operand: Operand, scratch: Register) {
        self.load_trusted_pointer_field(
            destination,
            field_operand,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            scratch,
        );
    }

    /// Compare the object in a register to a value and jump if they are equal.
    #[inline]
    pub unsafe fn jump_if_root(
        &self,
        with: Register,
        index: RootIndex,
        if_equal: Ptr<Label>,
        if_equal_distance: LabelDistance,
    ) {
        self.compare_root_register(with, index, ComparisonMode::Default);
        self.j(Condition::Equal, if_equal, if_equal_distance);
    }

    /// Compare the object in a register to a value and jump if they are not equal.
    #[inline]
    pub unsafe fn jump_if_not_root(
        &self,
        with: Register,
        index: RootIndex,
        if_not_equal: Ptr<Label>,
        if_not_equal_distance: LabelDistance,
    ) {
        self.compare_root_register(with, index, ComparisonMode::Default);
        self.j(Condition::NotEqual, if_not_equal, if_not_equal_distance);
    }

    #[inline]
    pub unsafe fn jump_if_js_any_is_primitive(
        &self,
        heap_object: Register,
        scratch: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.jump_if_js_any_is_not_primitive(heap_object, scratch, target, distance, Condition::UNSIGNED_LESS_THAN);
    }

    #[inline]
    pub unsafe fn decode_field<const N: i32, const M: i32>(&self, reg: Register) {
        if N != 0 {
            self.shrq_register(reg, Immediate::new(N));
        }
        self.andq_register::<Immediate>(reg, Immediate::new(M));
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
    pub unsafe fn load_global_proxy(&self, dst: Register) {
        self.load_native_context_slot(dst, ContextField::GLOBAL_PROXY_INDEX as i32);
    }

    /// Convenience function: Same as above, but takes the fid instead.
    #[inline]
    pub unsafe fn call_runtime(&self, fid: FunctionId) {
        let function = Runtime::function_for_id(fid);
        self.call_runtime_runtime_function(function, function.nargs as i32);
    }

    /// Convenience function: Same as above, but takes the fid instead.
    #[inline]
    pub unsafe fn call_runtime_with_num_arguments(&self, fid: FunctionId, num_arguments: i32) {
        self.call_runtime_runtime_function(Runtime::function_for_id(fid), num_arguments);
    }

    /// ---------------------------------------------------------------------------
    /// StatsCounter support
    #[inline]
    pub unsafe fn increment_counter(&self, counter: Ptr<StatsCounter>, value: i32) {
        if !V8_FLAGS.native_code_counters.to_value() {
            return;
        }
        self.emit_increment_counter(counter, value);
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
    unsafe fn destroy(this: *mut MacroAssembler) { MacroAssembler::destroy(&*this) }
}

pub static MACRO_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MacroAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        aborted_code_generation: |p0| unsafe { Ptr::new(p0 as *mut AssemblerBase).aborted_code_generation() },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Assembler).patch_in_heap_number_request(p1, rt::same_bytes(p2))
        },
        load_from_constants_table: |p0, p1, p2| unsafe { (*p0).load_from_constants_table(rt::same_bytes(p1), p2) },
        load_root_register_offset: |p0, p1, p2| unsafe { (*p0).load_root_register_offset(rt::same_bytes(p1), p2) },
        load_root_relative: |p0, p1, p2| unsafe { (*p0).load_root_relative(rt::same_bytes(p1), p2) },
        store_root_relative: |p0, p1, p2| unsafe { (*p0).store_root_relative(p1, rt::same_bytes(p2)) },
        load_root: |p0, p1, p2| unsafe { (*p0).load_root(rt::same_bytes(p1), RootIndex::from_raw(p2)) },
    },
},));

rt::forward!(MacroAssembler as Push<TaggedTaggedIndex>: push(&self, index: TaggedTaggedIndex) = Self::push);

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
pub unsafe fn field_operand_tagged_register(object: TaggedRegister, offset: i32) -> Operand {
    rt::local!(
        v = Operand::construct_with_index(
            PTR_COMPR_CAGE_BASE_REGISTER,
            object.reg(),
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

    pub unsafe fn get_argument_operand(&self, index: i32) -> Operand {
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
    pub unsafe fn code_entry(&self) { self.endbr64(); }

    /// Define an exception handler.
    pub unsafe fn exception_handler(&self) {
        self.code_entry();
        // Exception handlers are always invoked in sandboxed execution mode.
        self.assert_in_sandboxed_execution_mode();
        // In case we're currently assembling the code of an unsandboxed builtin
        // (e.g. run_microtasks), we now need to exit sandboxed execution mode.
        if matches!(self.sandboxing_mode(), CodeSandboxingMode::Unsandboxed) {
            self.exit_sandbox();
        }
    }

    /// Loads and stores the value of an external reference.
    /// Special case code for load and store to take advantage of
    /// load_rax/store_rax if possible/necessary.
    /// For other operations, just use:
    ///   Operand operand = external_reference_as_operand(extref);
    ///   operation(operand, ..);
    pub unsafe fn load(&self, destination: Register, source: ExternalReference) {
        if self.root_array_available && self.options().enable_root_relative_access {
            let delta = MacroAssemblerBase::root_register_offset_for_external_reference(self.isolate(), source.p());
            if is_int32(delta) {
                Assembler::movq::<Register, Operand>(self, destination, {
                    rt::local!(v = Operand::construct(ROOT_REGISTER, delta as i32));
                    *v
                });
                return;
            }
        }
        // Safe code.
        if destination.eq(RAX.base) && !self.options().isolate_independent_code {
            self.load_rax(source);
        } else {
            Assembler::movq::<Register, Operand>(
                self,
                destination,
                self.external_reference_as_operand_external_reference(source, SCRATCH_REGISTER),
            );
        }
    }

    pub unsafe fn store(&self, destination: ExternalReference, source: Register) {
        if self.root_array_available && self.options().enable_root_relative_access {
            let delta =
                MacroAssemblerBase::root_register_offset_for_external_reference(self.isolate(), destination.p());
            if is_int32(delta) {
                Assembler::movq::<Operand, Register>(
                    self,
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
        if source.eq(RAX.base) && !self.options().isolate_independent_code {
            self.store_rax(destination);
        } else {
            Assembler::movq::<Operand, Register>(
                self,
                self.external_reference_as_operand_external_reference(destination, SCRATCH_REGISTER),
                source,
            );
        }
    }

    pub unsafe fn load_from_constants_table(&self, destination: Register, constant_index: i32) {
        rt::dcheck!(RootsTable::is_immortal_immovable(RootIndex::BuiltinsConstantsTable));
        self.load_root(destination, RootIndex::BuiltinsConstantsTable);
        self.load_tagged_field(
            destination,
            field_operand(destination, <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(constant_index)),
        );
    }

    pub unsafe fn load_root_register_offset(&self, destination: Register, offset: isize) {
        rt::dcheck!(is_int32(offset));
        if offset == 0 {
            self.move_register(destination, ROOT_REGISTER);
        } else {
            self.leaq(destination, {
                rt::local!(v = Operand::construct(ROOT_REGISTER, offset as i32));
                *v
            });
        }
    }

    pub unsafe fn load_root_relative(&self, destination: Register, offset: i32) {
        Assembler::movq::<Register, Operand>(self, destination, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, offset));
            *v
        });
    }

    pub unsafe fn store_root_relative(&self, offset: i32, value: Register) {
        Assembler::movq::<Operand, Register>(
            self,
            {
                rt::local!(v = Operand::construct(ROOT_REGISTER, offset));
                *v
            },
            value,
        );
    }

    /// Loads the address of the external reference into the destination
    /// register.
    pub unsafe fn load_address(&self, destination: Register, source: ExternalReference) {
        if self.root_array_available() {
            if source.is_isolate_field_id() {
                self.leaq(destination, {
                    rt::local!(v = Operand::construct(ROOT_REGISTER, source.offset_from_root_register()));
                    *v
                });
                return;
            }
            if self.options().enable_root_relative_access {
                let delta = MacroAssemblerBase::root_register_offset_for_external_reference(self.isolate(), source.p());
                if is_int32(delta) {
                    self.leaq(destination, {
                        rt::local!(v = Operand::construct(ROOT_REGISTER, delta as i32));
                        *v
                    });
                    return;
                }
            } else if self.options().isolate_independent_code {
                self.indirect_load_external_reference(destination, source);
                return;
            }
        }
        self.move_external_reference(destination, source);
    }

    /// Operand pointing to an external reference.
    /// May emit code to set up the scratch register. The operand is
    /// only guaranteed to be correct as long as the scratch register
    /// isn't changed.
    /// If the operand is used more than once, use a scratch register
    /// that is guaranteed not to be clobbered.
    pub unsafe fn external_reference_as_operand_external_reference(
        &self,
        reference: ExternalReference,
        scratch: Register,
    ) -> Operand {
        if self.root_array_available() {
            if reference.is_isolate_field_id() {
                rt::local!(v = Operand::construct(ROOT_REGISTER, reference.offset_from_root_register()));
                return *v;
            }
            if self.options().enable_root_relative_access {
                let delta =
                    MacroAssemblerBase::root_register_offset_for_external_reference(self.isolate(), reference.p());
                if is_int32(delta) {
                    rt::local!(v = Operand::construct(ROOT_REGISTER, delta as i32));
                    return *v;
                }
            }
            if self.options().isolate_independent_code {
                if MacroAssemblerBase::is_addressable_through_root_register(self.isolate(), reference.p()) {
                    // Some external references can be efficiently loaded as an offset from
                    // ROOT_REGISTER.
                    let offset =
                        MacroAssemblerBase::root_register_offset_for_external_reference(self.isolate(), reference.p());
                    check!(is_int32(offset), c"is_int32(offset)");
                    rt::local!(v = Operand::construct(ROOT_REGISTER, offset as i32));
                    return *v;
                } else {
                    // Otherwise, do a memory load from the external reference table.
                    Assembler::movq::<Register, Operand>(self, scratch, {
                        rt::local!(
                            v = Operand::construct(
                                ROOT_REGISTER,
                                MacroAssemblerBase::root_register_offset_for_external_reference_table_entry(
                                    self.isolate(),
                                    reference.p()
                                )
                            )
                        );
                        *v
                    });
                    rt::local!(v = Operand::construct(scratch, 0));
                    return *v;
                }
            }
        }
        self.move_external_reference(scratch, reference);
        rt::local!(v = Operand::construct(scratch, 0));
        *v
    }

    /// Pushes the address of the external reference onto the stack.
    pub unsafe fn push_address(&self, source: ExternalReference, scratch: Register) {
        self.load_address(scratch, source);
        self.push_register(scratch);
    }

    /// Operations on roots in the root-array.
    pub unsafe fn root_as_operand(&self, index: RootIndex) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(self));
        rt::local!(
            v = Operand::construct(ROOT_REGISTER, MacroAssemblerBase::root_register_offset_for_root_index(index))
        );
        *v
    }

    pub unsafe fn load_tagged_root(&self, destination: Register, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            self.mov_tagged::<Immediate>(destination, Immediate::new(self.read_only_root_ptr(index) as i32));
            return;
        }
        rt::dcheck!(self.root_array_available);
        Assembler::movq::<Register, Operand>(self, destination, self.root_as_operand(index));
    }

    pub unsafe fn store_tagged_root(&self, destination: Operand, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            self.store_tagged_field(destination, Immediate::new(self.read_only_root_ptr(index) as i32));
            return;
        }
        self.load_tagged_root(SCRATCH_REGISTER, index);
        self.store_tagged_field_register(destination, SCRATCH_REGISTER);
    }

    pub unsafe fn load_root(&self, destination: Register, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            self.decompress_tagged_u32(destination, self.read_only_root_ptr(index));
            return;
        }
        rt::dcheck!(self.root_array_available);
        Assembler::movq::<Register, Operand>(self, destination, self.root_as_operand(index));
    }

    /// Operations on roots in the root-array.
    /// Load a root value where the index (or part of it) is variable.
    /// The variable_offset register is added to the fixed_offset value
    /// to get the index into the root-array.
    pub unsafe fn push_root(&self, index: RootIndex) {
        rt::dcheck!(self.root_array_available);
        self.push_operand(self.root_as_operand(index));
    }

    pub unsafe fn compare_root_register(&self, with: Register, index: RootIndex, mode: ComparisonMode) {
        if matches!(mode, ComparisonMode::FullPointer)
            || !is_in_range_root_index(
                index,
                RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT,
                RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT,
            )
        {
            // Some smi roots contain system pointer size values like stack limits.
            Assembler::cmpq::<Register, Operand>(self, with, self.root_as_operand(index));
            return;
        }
        self.compare_tagged_root(with, index);
    }

    pub unsafe fn compare_tagged_root(&self, with: Register, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Assembler::cmp_tagged::<Register, Immediate>(
                self,
                with,
                Immediate::new(self.read_only_root_ptr(index) as i32),
            );
            return;
        }
        rt::dcheck!(self.root_array_available);
        // Some smi roots contain system pointer size values like stack limits.
        rt::dcheck!(is_in_range_root_index(
            index,
            RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT,
            RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT
        ));
        Assembler::cmp_tagged::<Register, Operand>(self, with, self.root_as_operand(index));
    }

    pub unsafe fn compare_root(&self, with: Operand, index: RootIndex) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Assembler::cmp_tagged::<Operand, Immediate>(
                self,
                with,
                Immediate::new(self.read_only_root_ptr(index) as i32),
            );
            return;
        }
        rt::dcheck!(self.root_array_available);
        rt::dcheck!(!with.address_uses_register(SCRATCH_REGISTER));
        if is_in_range_root_index(
            index,
            RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT,
            RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT,
        ) {
            self.mov_tagged::<Operand>(SCRATCH_REGISTER, self.root_as_operand(index));
            Assembler::cmp_tagged::<Operand, Register>(self, with, SCRATCH_REGISTER);
        } else {
            // Some smi roots contain system pointer size values like stack limits.
            Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, self.root_as_operand(index));
            Assembler::cmpq::<Operand, Register>(self, with, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn load_compressed_map(&self, destination: Register, object: Register) {
        {
            rt::check!(true, v8_fatal, c"COMPRESS_POINTERS_BOOL");
        }
        self.mov_tagged::<Operand>(destination, field_operand(object, offset_of!(HeapObject, map) as i32));
    }

    pub unsafe fn load_map(&self, destination: Register, object: Register) {
        self.load_tagged_field(destination, field_operand(object, offset_of!(HeapObject, map) as i32));
    }

    pub unsafe fn load_map_tagged_register(&self, destination: TaggedRegister, object: Register) {
        self.load_tagged_field_tagged_register(destination, field_operand(object, offset_of!(HeapObject, map) as i32));
    }

    pub unsafe fn load_feedback_cell(&self, dst: Register, closure: Register) {
        self.load_tagged_field(dst, field_operand(closure, offset_of!(JSFunction, feedback_cell) as i32));
    }

    pub unsafe fn load_feedback_vector_from_cell(
        &self,
        dst: Register,
        feedback_cell: Register,
        scratch: Register,
        fbv_undef: Ptr<Label>,
        distance: LabelDistance,
    ) {
        let mut done = Label::new();
        self.load_tagged_field(dst, field_operand(feedback_cell, offset_of!(FeedbackCell, value) as i32));
        // Check if feedback vector is valid.
        self.is_object_type(dst, instance_types::FEEDBACK_VECTOR_TYPE, scratch);
        self.j(Condition::Equal, done.p(), LabelDistance::Near);
        // Not valid, load undefined.
        self.load_root(dst, RootIndex::UndefinedValue);
        self.jmp(fbv_undef, distance);
        self.bind(done.p());
    }

    pub unsafe fn load_feedback_vector(
        &self,
        dst: Register,
        closure: Register,
        fbv_undef: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.load_feedback_cell(dst, closure);
        self.load_feedback_vector_from_cell(dst, dst, RCX, fbv_undef, distance);
    }

    pub unsafe fn load_interpreter_data_bytecode_array(&self, destination: Register, interpreter_data: Register) {
        self.load_protected_pointer_field(
            destination,
            field_operand(interpreter_data, offset_of!(InterpreterData, bytecode_array) as i32),
        );
    }

    pub unsafe fn load_interpreter_data_interpreter_trampoline(
        &self,
        destination: Register,
        interpreter_data: Register,
    ) {
        self.load_protected_pointer_field(
            destination,
            field_operand(interpreter_data, offset_of!(InterpreterData, interpreter_trampoline) as i32),
        );
    }

    // ---------------------------------------------------------------------------
    // Pointer compression support

    /// Loads a field containing any tagged value and decompresses it if necessary.
    pub unsafe fn load_tagged_field(&self, destination: Register, field_operand: Operand) {
        self.decompress_tagged(destination, field_operand);
    }

    /// Loads a field containing any tagged value but does not decompress it when
    /// pointer compression is enabled.
    pub unsafe fn load_tagged_field_tagged_register(&self, destination: TaggedRegister, field_operand: Operand) {
        self.load_tagged_field_without_decompressing(destination.reg(), field_operand);
    }

    pub unsafe fn load_tagged_field_without_decompressing(&self, destination: Register, field_operand: Operand) {
        self.mov_tagged::<Operand>(destination, field_operand);
    }

    /// Loads a field containing a Smi and decompresses it if pointer compression
    /// is enabled.
    pub unsafe fn load_tagged_signed_field(&self, destination: Register, field_operand: Operand) {
        self.decompress_tagged_signed(destination, field_operand);
    }

    /// Loads a field containing any tagged value, decompresses it if necessary and
    /// pushes the full pointer to the stack. When pointer compression is enabled,
    /// uses |scratch| to decompress the value.
    pub unsafe fn push_tagged_field(&self, field_operand: Operand, scratch: Register) {
        rt::dcheck!(!field_operand.address_uses_register(scratch));
        self.decompress_tagged(scratch, field_operand);
        self.push_register(scratch);
    }

    /// Loads a field containing smi value and untags it.
    pub unsafe fn smi_untag_field(&self, dst: Register, src: Operand) { self.smi_untag_with_src_operand(dst, src); }

    pub unsafe fn smi_untag_field_unsigned(&self, dst: Register, src: Operand) {
        self.smi_untag_unsigned_with_src(dst, src);
    }

    /// Compresses tagged value if necessary and stores it to given on-heap
    /// location.
    pub unsafe fn store_tagged_field(&self, dst_field_operand: Operand, value: Immediate) {
        self.movl::<Operand, Immediate>(dst_field_operand, value);
    }

    pub unsafe fn store_tagged_field_register(&self, dst_field_operand: Operand, value: Register) {
        self.movl::<Operand, Register>(dst_field_operand, value);
    }

    pub unsafe fn store_tagged_signed_field(&self, dst_field_operand: Operand, value: TaggedSmi) {
        if smi_values_are32_bits() {
            self.move_smi(SCRATCH_REGISTER, value);
            Assembler::movq::<Operand, Register>(self, dst_field_operand, SCRATCH_REGISTER);
        } else {
            self.store_tagged_field(dst_field_operand, Immediate::from_smi(value));
        }
    }

    pub unsafe fn atomic_store_tagged_field(&self, dst_field_operand: Operand, value: Register) {
        self.movl::<Register, Register>(SCRATCH_REGISTER, value);
        self.xchgl(SCRATCH_REGISTER, dst_field_operand);
    }

    /// The following macros work even when pointer compression is not enabled.
    pub unsafe fn decompress_tagged_signed(&self, destination: Register, field_operand: Operand) {
        self.movl::<Register, Operand>(destination, field_operand);
    }

    pub unsafe fn decompress_tagged(&self, destination: Register, field_operand: Operand) {
        self.movl::<Register, Operand>(destination, field_operand);
        self.orq_register::<Register>(destination, PTR_COMPR_CAGE_BASE_REGISTER);
    }

    pub unsafe fn decompress_tagged_register(&self, destination: Register, source: Register) {
        self.movl::<Register, Register>(destination, source);
        self.orq_register::<Register>(destination, PTR_COMPR_CAGE_BASE_REGISTER);
    }

    pub unsafe fn decompress_tagged_u32(&self, destination: Register, immediate: u32) {
        self.leaq(destination, {
            rt::local!(v = Operand::construct(PTR_COMPR_CAGE_BASE_REGISTER, immediate as i32));
            *v
        });
    }

    pub unsafe fn decompress_protected(&self, destination: Register, field_operand: Operand) {
        self.movl::<Register, Operand>(destination, field_operand);
        rt::dcheck!(self.root_array_available);
        self.orq_register::<Operand>(destination, {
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
        &self,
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
            self.maybe_jump_if_read_only_or_small_smi(value, done.p());
        }
        // Skip barrier if writing a smi.
        if matches!(smi_check, SmiCheck::Inline) {
            self.jump_if_smi(value, done.p(), LabelDistance::Far);
        }
        // Although the object register is tagged, the offset is relative to the start
        // of the object, so the offset must be a multiple of TAGGED_SIZE.
        rt::dcheck!(is_aligned_i32_i32(offset, TAGGED_SIZE));
        self.leaq(slot_address, field_operand(object, offset));
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            let mut ok = Label::new();
            self.testb_immediate(slot_address, Immediate::new(TAGGED_SIZE - 1));
            self.j(Condition::ZERO, ok.p(), LabelDistance::Near);
            self.int3();
            self.bind(ok.p());
        }
        self.record_write(object, slot_address, value, save_fp, SmiCheck::Omit, ReadOnlyCheck::Omit, slot);
        self.bind(done.p());
        // Clobber clobbered input registers when running with the debug-code flag
        // turned on to provoke errors.
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            self.move_usize(value, ZAP_VALUE, RelocInfoMode::NO_INFO);
            self.move_usize(slot_address, ZAP_VALUE, RelocInfoMode::NO_INFO);
        }
    }

    // ---------------------------------------------------------------------------
    // V8 Sandbox support

    /// Enter/exit sandboxed execution mode for the current thread.
    ///
    /// When in sandboxed mode, and if hardware sandboxing support is active,
    /// out-of-sandbox memory cannot be written to (but can be read from). See
    /// SandboxHardwareSupport for more details.
    pub unsafe fn enter_sandbox(&self) {}

    pub unsafe fn exit_sandbox(&self) {}

    pub unsafe fn assert_in_sandboxed_execution_mode(&self) {}

    /// Helper functions for temporarily switching sandboxed execution mode if the
    /// current code runs in the a different sandboxing mode than the call target.
    ///
    /// These are mostly useful inside shared routines that are used for both
    /// sandboxed- and unsandboxed code. Examples include CallBuiltin and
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
    pub unsafe fn switch_sandboxing_mode_to(&self, mode: CodeSandboxingMode) {
        match mode {
            CodeSandboxingMode::Sandboxed => {
                self.enter_sandbox();
            }
            CodeSandboxingMode::Unsandboxed => {
                self.exit_sandbox();
            }
        }
    }

    pub unsafe fn switch_sandboxing_mode_before_call_if_needed(
        &self,
        target_sandboxing_mode: CodeSandboxingMode,
    ) -> CodeSandboxingMode {
        let previous_sandboxing_mode = self.sandboxing_mode();
        if self.sandboxing_mode() != target_sandboxing_mode {
            self.switch_sandboxing_mode_to(target_sandboxing_mode);
            self.m().sandboxing_mode = target_sandboxing_mode;
        }
        previous_sandboxing_mode
    }

    pub unsafe fn switch_sandboxing_mode_after_call_if_needed(&self, previous_sandboxing_mode: CodeSandboxingMode) {
        if self.sandboxing_mode() != previous_sandboxing_mode {
            self.switch_sandboxing_mode_to(previous_sandboxing_mode);
            self.m().sandboxing_mode = previous_sandboxing_mode;
        }
    }

    /// Transform a sandboxed_pointer from/to its encoded form, which is used when
    /// the pointer is stored on the heap and ensures that the pointer will always
    /// point into the sandbox.
    pub unsafe fn encode_sandboxed_pointer(&self, value: Register) {
        self.subq_ps::<Register, Register>(value, PTR_COMPR_CAGE_BASE_REGISTER);
        self.shlq_register(value, Immediate::new(SANDBOXED_POINTER_SHIFT as i32));
    }

    pub unsafe fn decode_sandboxed_pointer(&self, value: Register) {
        self.shrq_register(value, Immediate::new(SANDBOXED_POINTER_SHIFT as i32));
        self.addq::<Register, Register>(value, PTR_COMPR_CAGE_BASE_REGISTER);
    }

    /// Load and decode a sandboxed_pointer from the heap.
    pub unsafe fn load_sandboxed_pointer_field(&self, destination: Register, field_operand: Operand) {
        Assembler::movq::<Register, Operand>(self, destination, field_operand);
        self.decode_sandboxed_pointer(destination);
    }

    /// Encode and store a sandboxed_pointer to the heap.
    pub unsafe fn store_sandboxed_pointer_field(&self, dst_field_operand: Operand, value: Register) {
        // DCHECK(!are_aliased(value, SCRATCH_REGISTER));
        rt::dcheck!(!dst_field_operand.address_uses_register(SCRATCH_REGISTER));
        Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, value);
        self.encode_sandboxed_pointer(SCRATCH_REGISTER);
        Assembler::movq::<Operand, Register>(self, dst_field_operand, SCRATCH_REGISTER);
    }

    /// Loads a field containing off-heap pointer and does necessary decoding
    /// if pointer compression is enabled.
    pub unsafe fn load_external_pointer_field(
        &self,
        destination: Register,
        field_operand: Operand,
        tag_range: CppHeapPointerTagRange,
        scratch: Register,
        isolate_root_location: IsolateRootLocation,
    ) {
        // DCHECK(!are_aliased(destination, scratch));
        // DCHECK(!tag_range.is_empty());
        rt::dcheck!(!is_shared_external_pointer_type(tag_range));
        rt::dcheck!(!field_operand.address_uses_register(scratch));
        if matches!(isolate_root_location, IsolateRootLocation::InRootRegister) {
            rt::dcheck!(self.root_array_available);
            // TODO(saelo): consider using an ExternalReference here.
            Assembler::movq::<Register, Operand>(self, scratch, {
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
            Assembler::movq::<Register, Operand>(self, scratch, {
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
        self.movl::<Register, Operand>(destination, field_operand);
        self.shrq_register(destination, Immediate::new(EXTERNAL_POINTER_INDEX_SHIFT as i32));
        const { assert!(EXTERNAL_POINTER_TABLE_ENTRY_SIZE == 8) };
        Assembler::movq::<Register, Operand>(self, destination, {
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
            Assembler::movq::<Register, Register>(self, scratch, destination);
            self.shrq_register(scratch, Immediate::new(EXTERNAL_POINTER_TAG_SHIFT as i32));
            self.andl_register::<Immediate>(scratch, Immediate::new(EXTERNAL_POINTER_SHIFTED_TAG_MASK as i32));
            self.cmpl::<Register, Immediate>(scratch, Immediate::new(tag_range.first as i32));
            self.sbx_check(Condition::Equal, AbortReason::ExternalPointerTagMismatch);
            Assembler::movq::<Register, Immediate64>(
                self,
                scratch,
                Immediate64::new(EXTERNAL_POINTER_PAYLOAD_MASK as isize),
            );
            self.andq_register::<Register>(destination, scratch);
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
        &self,
        destination: Register,
        field_operand: Operand,
        tag_range: CppHeapPointerTagRange,
        scratch: Register,
    ) {
        // DCHECK(!are_aliased(destination, scratch));
        let handle = scratch;
        self.movl::<Register, Operand>(handle, field_operand);
        self.resolve_trusted_pointer_handle(destination, handle, tag_range);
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
        &self,
        destination: Register,
        field_operand: Operand,
        scratch: Register,
        cases: Ptr<initializer_list<tuple<InstanceType, Ptr<Label>, LabelDistance>>>,
        mut is_unavailable: Ptr<Label>,
    ) {
        // DCHECK(!are_aliased(destination, scratch));
        let mut zero_and_fallthrough = Label::new();
        let mut done = Label::new();
        // The label is_unavailable will be used if the field is null (with enabled
        // sandbox) or a Smi (with disabled sandbox). In these two cases, if the
        // label is a nullptr, then we zero the destination register and fall through.
        if is_unavailable.is_null() {
            is_unavailable = zero_and_fallthrough.p();
        }
        let handle = scratch;
        self.movl::<Register, Operand>(handle, field_operand);
        const { assert!(NULL_TRUSTED_POINTER_HANDLE == 0) };
        self.testl::<Register, Register>(handle, handle);
        self.j(Condition::ZERO, is_unavailable, LabelDistance::Near);
        self.resolve_trusted_pointer_handle(destination, handle, ALL_TRUSTED_POINTER_TAGS);
        self.load_compressed_map(scratch, destination);
        for at_1 in rt::each(cases.begin(), cases.end()) {
            let parts = at_1;
            let type_ = parts.__base.__value.p();
            let label = parts.__base.base___tuple_leaf_.__value.p();
            let distance = parts.__base.base___tuple_leaf__.__value.p();
            self.compare_instance_type_with_unique_compressed_map(scratch, *type_);
            self.j(Condition::Equal, *label, *distance);
        }
        self.jmp(done.p(), LabelDistance::Near);
        self.bind(zero_and_fallthrough.p());
        self.xorq_register::<Register>(destination, destination);
        self.bind(done.p());
    }

    /// Store a trusted pointer field.
    pub unsafe fn store_trusted_pointer_field(&self, dst_field_operand: Operand, value: Register) {
        self.movl::<Register, Operand>(
            SCRATCH_REGISTER,
            field_operand(value, offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32),
        );
        self.movl::<Operand, Register>(dst_field_operand, SCRATCH_REGISTER);
    }

    /// Retrieve the heap object referenced by the given trusted pointer handle.
    pub unsafe fn resolve_trusted_pointer_handle(
        &self,
        destination: Register,
        handle: Register,
        tag_range: CppHeapPointerTagRange,
    ) {
        // DCHECK(!are_aliased(handle, destination));
        self.shrl_register(handle, Immediate::new(TRUSTED_POINTER_HANDLE_SHIFT as i32));
        const { assert!(TRUSTED_POINTER_TABLE_ENTRY_SIZE == 8) };
        rt::dcheck!(self.root_array_available);
        Assembler::movq::<Register, Operand>(self, destination, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::trusted_pointer_table_offset()));
            *v
        });
        Assembler::movq::<Register, Operand>(self, destination, {
            rt::local!(v = Operand::construct_with_index(destination, handle, ScaleFactor::Times8, 0));
            *v
        });
        if is_fast_trusted_pointer_tag_range(tag_range) {
            let mask = compute_untagging_mask_for_fast_trusted_pointer_tag(tag_range);
            Assembler::movq::<Register, Immediate64>(self, SCRATCH_REGISTER, Immediate64::new(mask as isize));
            self.andq_register::<Register>(destination, SCRATCH_REGISTER);
        } else {
            let scratch = SCRATCH_REGISTER;
            Assembler::movq::<Register, Register>(self, scratch, destination);
            self.shrq_register(scratch, Immediate::new(TRUSTED_POINTER_TABLE_TAG_SHIFT as i32));
            let mut done = Label::new();
            if tag_range.size() == 1 {
                self.cmpl::<Register, Immediate>(scratch, Immediate::new(tag_range.first as i32));
                self.j(Condition::Equal, done.p(), LabelDistance::Near);
            } else {
                self.subl::<Register, Immediate>(scratch, Immediate::new(tag_range.first as i32));
                self.cmpl::<Register, Immediate>(
                    scratch,
                    Immediate::new(tag_range.last as i32 - tag_range.first as i32),
                );
                self.j(Condition::BelowEqual, done.p(), LabelDistance::Near);
            }
            self.xorq_register::<Register>(destination, destination);
            self.bind(done.p());
            let untag_shift =
                BITS_PER_SYSTEM_POINTER.wrapping_sub((TRUSTED_POINTER_TABLE_TAG_SHIFT as i32).wrapping_sub(1));
            self.shlq_register(destination, Immediate::new(untag_shift));
            self.shrq_register(destination, Immediate::new(untag_shift));
        }
    }

    /// The offset of the function's entry in the JSDispatchTable.
    pub unsafe fn js_dispatch_handle_to_entry_offset(&self, destination: Register, dispatch_handle: Register) {
        self.movl::<Register, Register>(destination, dispatch_handle);
        // The handle comes from inside the sandbox, so its lower bits can be set.
        self.shrl_register(destination, Immediate::new(JS_DISPATCH_HANDLE_SHIFT as i32));
        self.shll_register(destination, Immediate::new(JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2));
    }

    pub unsafe fn load_entrypoint_from_js_dispatch_table(&self, destination: Register, dispatch_handle: Register) {
        rt::dcheck!(!are_aliased(destination, dispatch_handle, SCRATCH_REGISTER));
        check!(self.root_array_available(), c"root_array_available()");
        Assembler::movq::<Register, Operand>(
            self,
            SCRATCH_REGISTER,
            self.external_reference_as_operand(IsolateFieldId::JSDispatchTable),
        );
        self.js_dispatch_handle_to_entry_offset(destination, dispatch_handle);
        Assembler::movq::<Register, Operand>(self, destination, {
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

    pub unsafe fn load_entrypoint_from_js_dispatch_table_js_dispatch_handle(
        &self,
        destination: Register,
        dispatch_handle: JSDispatchHandle,
    ) {
        check!(self.root_array_available(), c"root_array_available()");
        // The offset of an entry is only known here because entries don't move. The
        // caller has to embed the {dispatch_handle} in the code with relocation
        // information, which keeps the entry alive.
        Assembler::movq::<Register, Operand>(
            self,
            destination,
            self.external_reference_as_operand(IsolateFieldId::JSDispatchTable),
        );
        Assembler::movq::<Register, Operand>(self, destination, {
            rt::local!(
                v = Operand::construct(
                    destination,
                    JSDispatchTable::offset_of_entry(dispatch_handle)
                        .wrapping_add(JSDispatchEntry::ENTRYPOINT_OFFSET as i32)
                )
            );
            *v
        });
    }

    pub unsafe fn load_parameter_count_from_js_dispatch_table(&self, destination: Register, dispatch_handle: Register) {
        rt::dcheck!(!are_aliased(destination, dispatch_handle, SCRATCH_REGISTER));
        check!(self.root_array_available(), c"root_array_available()");
        Assembler::movq::<Register, Operand>(
            self,
            SCRATCH_REGISTER,
            self.external_reference_as_operand(IsolateFieldId::JSDispatchTable),
        );
        self.js_dispatch_handle_to_entry_offset(destination, dispatch_handle);
        const { assert!(JSDispatchEntry::PARAMETER_COUNT_MASK == 0xffff) };
        self.movzxwq::<Operand>(destination, {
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
        &self,
        entrypoint: Register,
        parameter_count: Register,
        dispatch_handle: Register,
    ) {
        // DCHECK(!are_aliased(entrypoint, parameter_count, dispatch_handle, SCRATCH_REGISTER));
        check!(self.root_array_available(), c"root_array_available()");
        Assembler::movq::<Register, Operand>(
            self,
            SCRATCH_REGISTER,
            self.external_reference_as_operand(IsolateFieldId::JSDispatchTable),
        );
        let offset = parameter_count;
        self.js_dispatch_handle_to_entry_offset(offset, dispatch_handle);
        Assembler::movq::<Register, Operand>(self, entrypoint, {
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
        self.movzxwq::<Operand>(parameter_count, {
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

    pub unsafe fn push_dispatch_handle(&self, dispatch_handle: Register, scratch: Register) {
        rt::dcheck!(!are_aliased(dispatch_handle, scratch, SCRATCH_REGISTER));
        self.andl_register::<Immediate>(dispatch_handle, Immediate::new(!((1 << JS_DISPATCH_HANDLE_SHIFT) - 1)));
        self.load_parameter_count_from_js_dispatch_table(scratch, dispatch_handle);
        self.shlq_register(scratch, Immediate::new(32));
        self.orq_register::<Register>(dispatch_handle, scratch);
        self.push_register(dispatch_handle);
        // No need to smi_tag since dispatch handles always look like Smis.
        const { assert!(JS_DISPATCH_HANDLE_SHIFT > 0) };
    }

    pub unsafe fn pop_dispatch_handle(&self, dispatch_handle: Register, scratch: Register) {
        rt::dcheck!(!are_aliased(dispatch_handle, scratch, SCRATCH_REGISTER));
        self.pop(dispatch_handle);
        self.load_parameter_count_from_js_dispatch_table(scratch, dispatch_handle);
        Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, dispatch_handle);
        self.shrq_register(SCRATCH_REGISTER, Immediate::new(32));
        self.movl::<Register, Register>(dispatch_handle, dispatch_handle);
        Assembler::cmpq::<Register, Register>(self, scratch, SCRATCH_REGISTER);
        self.sbx_check(Condition::Equal, AbortReason::JSSignatureMismatch);
    }

    pub unsafe fn load_protected_pointer_field(&self, destination: Register, field_operand: Operand) {
        rt::dcheck!(MacroAssemblerBase::root_array_available(self));
        self.decompress_protected(destination, field_operand);
    }

    pub unsafe fn call_ephemeron_key_barrier(&self, object: Register, slot_address: Register, fp_mode: SaveFPRegsMode) {
        // DCHECK(!are_aliased(object, slot_address));
        let registers = WriteBarrierDescriptor::compute_saved_registers(object, slot_address);
        self.push_all(registers);
        let object_parameter = WriteBarrierDescriptor::object_register();
        let slot_address_parameter = WriteBarrierDescriptor::slot_address_register();
        self.move_pair(slot_address_parameter, slot_address, object_parameter, object);
        self.call_builtin(Builtins::EphemeronKeyBarrier(fp_mode));
        self.pop_all(registers);
    }

    pub unsafe fn call_trusted_pointer_barrier(
        &self,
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
        self.push_all(registers);
        let object_parameter = TrustedPointerWriteBarrierDescriptor::object_register();
        let slot_address_parameter = TrustedPointerWriteBarrierDescriptor::slot_address_register();
        self.move_pair(slot_address_parameter, slot_address, object_parameter, object);
        let tag_parameter = TrustedPointerWriteBarrierDescriptor::trusted_pointer_tag_register();
        self.move_(tag_parameter, tag as isize);
        self.call_builtin(Builtins::TrustedPointerBarrier(fp_mode));
        self.pop_all(registers);
    }

    /// Puts a slot into the old-to-new remembered set of the page of {object}.
    /// Jumps to {slow}, with {object} and {slot_offset} as they were, if the set
    /// has no memory for the slot yet or a check of the page fails. {chunk} may be
    /// SCRATCH_REGISTER.
    pub unsafe fn insert_into_old_to_new_set(
        &self,
        object: Register,
        chunk: Register,
        slot_offset: Register,
        scratch: Register,
        slow: Ptr<Label>,
    ) {
        // DCHECK(!are_aliased(object, chunk, slot_offset, scratch));
        let page = scratch;
        // Like CodeStubAssembler::base_page_from_memory_chunk.
        self.movl::<Register, Operand>(page, {
            rt::local!(v = Operand::construct(chunk, MemoryChunk::metadata_index_offset() as i32));
            *v
        });
        self.andl_register::<Immediate>(
            page,
            Immediate::new(MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE_MASK as i32),
        );
        self.shll_register(page, Immediate::new(which_power_of_two(size_of::<BasePageTableEntry>())));
        self.load_address(SCRATCH_REGISTER, ExternalReference::memory_chunk_metadata_table_address());
        self.addq::<Register, Register>(page, SCRATCH_REGISTER);
        // The page has to be one of this isolate.
        self.load_address(SCRATCH_REGISTER, ExternalReference::isolate_address_with_isolate(self.isolate()));
        Assembler::cmpq::<Operand, Register>(
            self,
            {
                rt::local!(v = Operand::construct(page, offset_of!(BasePageTableEntry, isolate) as i32));
                *v
            },
            SCRATCH_REGISTER,
        );
        self.j(Condition::NotEqual, slow, LabelDistance::Far);
        Assembler::movq::<Register, Operand>(self, page, {
            rt::local!(v = Operand::construct(page, offset_of!(BasePageTableEntry, metadata) as i32));
            *v
        });
        // An attacker inside of the sandbox could have changed the index: does the
        // page belong to this chunk?
        Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct(page, BasePage::area_start_offset() as i32));
            *v
        });
        self.xorq_register::<Register>(SCRATCH_REGISTER, object);
        self.shrq_register(SCRATCH_REGISTER, Immediate::new(PAGE_SIZE_BITS));
        self.j(Condition::NOT_ZERO, slow, LabelDistance::Far);
        let slot_set = scratch;
        Assembler::movq::<Register, Operand>(self, slot_set, {
            rt::local!(
                v = Operand::construct(page, MutablePage::slot_set_offset(RememberedSetType::OLD_TO_NEW) as i32)
            );
            *v
        });
        self.testq_register::<Register>(slot_set, slot_set);
        self.j(Condition::ZERO, slow, LabelDistance::Far);
        let bucket_index = SCRATCH_REGISTER;
        Assembler::movq::<Register, Register>(self, bucket_index, slot_offset);
        self.shrq_register(bucket_index, Immediate::new(BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 + TAGGED_SIZE_LOG2));
        Assembler::cmpq::<Register, Operand>(self, bucket_index, {
            rt::local!(v = Operand::construct(slot_set, -NUM_BUCKETS_SIZE));
            *v
        });
        self.j(Condition::AboveEqual, slow, LabelDistance::Far);
        let bucket = scratch;
        Assembler::movq::<Register, Operand>(self, bucket, {
            rt::local!(
                v = Operand::construct_with_index(slot_set, bucket_index, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0)
            );
            *v
        });
        self.testq_register::<Register>(bucket, bucket);
        self.j(Condition::ZERO, slow, LabelDistance::Far);
        let cell = scratch;
        let cell_offset = SCRATCH_REGISTER;
        self.movl::<Register, Register>(cell_offset, slot_offset);
        self.shrl_register(
            cell_offset,
            Immediate::new(BITS_PER_CELL_LOG2 + TAGGED_SIZE_LOG2 - BasicSlotSet::<4>::CELL_SIZE_BYTES_LOG2),
        );
        self.andl_register::<Immediate>(
            cell_offset,
            Immediate::new((CELLS_PER_BUCKET - 1) << BasicSlotSet::<4>::CELL_SIZE_BYTES_LOG2),
        );
        self.addq::<Register, Register>(cell, cell_offset);
        // The bit's number in its cell is the slot's number modulo 32, and that is
        // how btsl reads it.
        const { assert!(BITS_PER_CELL == 32) };
        let slot_index = slot_offset;
        self.shrl_register(slot_index, Immediate::new(TAGGED_SIZE_LOG2));
        let bits = SCRATCH_REGISTER;
        self.movl::<Register, Operand>(bits, {
            rt::local!(v = Operand::construct(cell, 0));
            *v
        });
        self.btsl(bits, slot_index);
        self.movl::<Operand, Register>(
            {
                rt::local!(v = Operand::construct(cell, 0));
                *v
            },
            bits,
        );
    }

    pub unsafe fn call_record_write_stub_save_registers(
        &self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
        mode: StubCallMode,
    ) {
        // DCHECK(!are_aliased(object, slot_address));
        let registers = WriteBarrierDescriptor::compute_saved_registers(object, slot_address);
        self.push_all(registers);
        let object_parameter = WriteBarrierDescriptor::object_register();
        let slot_address_parameter = WriteBarrierDescriptor::slot_address_register();
        self.move_pair(object_parameter, object, slot_address_parameter, slot_address);
        self.call_record_write_stub(object_parameter, slot_address_parameter, fp_mode, mode);
        self.pop_all(registers);
    }

    pub unsafe fn call_record_write_stub(
        &self,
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
                self.switch_sandboxing_mode_before_call_if_needed(Builtins::SandboxingModeOf(wasm_target));
            self.near_call(wasm_target as isize, RelocInfoMode::WASM_STUB_CALL);
            self.switch_sandboxing_mode_after_call_if_needed(previous_mode);
        } else {
            self.call_builtin(Builtins::RecordWrite(fp_mode));
        }
    }

    pub unsafe fn call_verify_skipped_write_barrier_stub_save_registers(
        &self,
        object: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        self.push_caller_saved(fp_mode, NO_REG);
        self.call_verify_skipped_write_barrier_stub(object, value);
        self.pop_caller_saved(fp_mode, NO_REG);
    }

    pub unsafe fn call_verify_skipped_write_barrier_stub(&self, object: Register, value: Register) {
        self.move_pair(C_ARG_REGS.p()[0], object, C_ARG_REGS.p()[1], value);
        self.prepare_call_c_function(2);
        self.call_c_function(
            ExternalReference::verify_skipped_write_barrier(),
            2,
            SetIsolateDataSlots::Yes,
            Ptr::null(),
        );
    }

    pub unsafe fn call_verify_skipped_trusted_write_barrier_stub_save_registers(
        &self,
        object: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        self.push_caller_saved(fp_mode, NO_REG);
        self.call_verify_skipped_trusted_write_barrier_stub(object, value);
        self.pop_caller_saved(fp_mode, NO_REG);
    }

    pub unsafe fn call_verify_skipped_trusted_write_barrier_stub(&self, object: Register, value: Register) {
        self.move_pair(C_ARG_REGS.p()[0], object, C_ARG_REGS.p()[1], value);
        self.prepare_call_c_function(2);
        self.call_c_function(
            ExternalReference::verify_skipped_trusted_write_barrier(),
            2,
            SetIsolateDataSlots::Yes,
            Ptr::null(),
        );
    }

    // ---------------------------------------------------------------------------
    // GC Support

    /// Performs a fast check for whether `value` is a read-only object or a small
    /// Smi. Only enabled in some configurations.
    pub unsafe fn maybe_jump_if_read_only_or_small_smi(&self, value: Register, dest: Ptr<Label>) {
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
        self.jump_if_unsigned_less_than(value, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as i32, dest);
    }

    /// For page containing |object| mark region covering |address|
    /// dirty. |object| is the object being stored into, |value| is the
    /// object being stored. The address and value registers are clobbered by the
    /// operation.  record_write filters out smis so it does not update
    /// the write barrier if the value is a smi.
    pub unsafe fn record_write(
        &self,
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
                self.push_register(object); // Use object register as scratch
                let scratch = object;
                self.push_register(slot_address); // Use slot address register to load the value into
                let value_in_slot = slot_address;
                self.load_trusted_pointer_field(
                    value_in_slot,
                    {
                        rt::local!(v = Operand::construct(slot_address, 0));
                        *v
                    },
                    CppHeapPointerTagRange::new(slot.trusted_pointer_tag()),
                    scratch,
                );
                Assembler::cmp_tagged::<Register, Register>(self, value, value_in_slot);
                // These pops don't affect the flag registers, so we can do them before
                // the conditional jump below.
                self.pop(slot_address);
                self.pop(object);
            } else {
                Assembler::cmp_tagged::<Register, Operand>(self, value, {
                    rt::local!(v = Operand::construct(slot_address, 0));
                    *v
                });
            }
            self.j(Condition::Equal, ok.p(), LabelDistance::Near);
            self.int3();
            self.bind(ok.p());
        }
        // First, check if a write barrier is even needed. The tests below
        // catch stores of smis and read-only objects, as well as stores into the
        // young generation.
        let mut done = Label::new();
        if matches!(ro_check, ReadOnlyCheck::Inline) {
            self.maybe_jump_if_read_only_or_small_smi(value, done.p());
        }
        if matches!(smi_check, SmiCheck::Inline) {
            // Skip barrier if writing a smi.
            self.jump_if_smi(value, done.p(), LabelDistance::Far);
        }
        if slot.contains_trusted_pointer() {
            // The indirect pointer write barrier is only enabled during marking.
            self.jump_if_not_marking(done.p(), LabelDistance::Far);
        } else {
            self.check_page_flag(
                value,
                /* Used as scratch. */ value,
                MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                Condition::ZERO,
                done.p(),
                LabelDistance::Far,
            );
            self.check_page_flag(
                object,
                /* Used as scratch. */ value,
                MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                Condition::ZERO,
                done.p(),
                LabelDistance::Far,
            );
        }
        if slot.contains_direct_pointer() {
            self.call_record_write_stub(object, slot_address, fp_mode, StubCallMode::CallBuiltinPointer);
        } else {
            rt::dcheck!(slot.contains_trusted_pointer());
            self.call_trusted_pointer_barrier(object, slot_address, fp_mode, slot.trusted_pointer_tag());
        }
        self.bind(done.p());
        // Clobber clobbered registers when running with the debug-code flag
        // turned on to provoke errors.
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            self.move_usize(slot_address, ZAP_VALUE, RelocInfoMode::NO_INFO);
            self.move_usize(value, ZAP_VALUE, RelocInfoMode::NO_INFO);
        }
    }

    /// Like assert(), but always enabled.
    pub unsafe fn check(&self, cc: Condition, reason: AbortReason) {
        let mut l = Label::new();
        self.j(cc, l.p(), LabelDistance::Near);
        self.abort(reason);
        // Control will not return here.
        self.bind(l.p());
    }

    /// Same as Check() but expresses that the check is needed for the sandbox.
    pub unsafe fn sbx_check(&self, cc: Condition, reason: AbortReason) { self.check(cc, reason); }

    pub unsafe fn check_stack_alignment(&self) {
        let frame_alignment = OS::activation_frame_alignment();
        let frame_alignment_mask = frame_alignment.wrapping_sub(1);
        if frame_alignment > SYSTEM_POINTER_SIZE {
            rt::dcheck!(is_power_of_two_i32(frame_alignment));
            let mut alignment_as_expected = Label::new();
            self.testq_register::<Immediate>(RSP, Immediate::new(frame_alignment_mask));
            self.j(Condition::ZERO, alignment_as_expected.p(), LabelDistance::Near);
            // Abort if stack is not aligned.
            self.int3();
            self.bind(alignment_as_expected.p());
        }
    }

    pub unsafe fn align_stack_pointer(&self) {
        let frame_alignment = OS::activation_frame_alignment();
        if frame_alignment > 0 {
            rt::dcheck!(is_power_of_two_i32(frame_alignment));
            rt::dcheck!(is_int8(frame_alignment as isize));
            self.andq_register::<Immediate>(RSP, Immediate::new(-frame_alignment));
        }
    }

    /// Print a message to stdout and abort execution.
    pub unsafe fn abort(&self, reason: AbortReason) {
        if FlagValues::CODE_COMMENTS.to_value() {
            self.record_comment(string_view::of(c"Abort message:"), SourceLocation::new());
            self.record_comment(string_view::from_value(get_abort_reason(reason)), SourceLocation::new());
        }
        // Without debug code, save the code size and just trap.
        if !FlagValues::DEBUG_CODE.to_value() || FlagValues::TRAP_ON_ABORT.to_value() {
            self.int3();
            return;
        }
        if self.should_abort_hard() {
            // We don't care if we constructed a frame. Just pretend we did.
            let _assume_frame = rt::scoped(FrameScope::new(self.p(), StackFrame::NO_FRAME_TYPE));
            self.move_(C_ARG_REGS.p()[0], reason as isize);
            self.prepare_call_c_function(1);
            self.load_address(RAX, ExternalReference::abort_with_reason());
            Assembler::call_register(self, RAX);
            return;
        }
        self.move_smi(RDX, Smi::from_int(reason as i32));
        {
            // We don't actually want to generate a pile of code for this, so just
            // claim there is a stack frame, without generating one.
            let _scope = rt::scoped(FrameScope::new(self.p(), StackFrame::NO_FRAME_TYPE));
            if self.root_array_available() {
                // Generate an indirect call via builtins entry table here in order to
                // ensure that the interpreter_entry_return_pc_offset is the same for
                // InterpreterEntryTrampoline and InterpreterEntryTrampolineForProfiling
                // when v8_flags.debug_code is enabled.
                self.call_operand(self.entry_from_builtin_as_operand(builtin::Abort));
            } else {
                self.call_builtin(builtin::Abort);
            }
        }
        // Control will not return here.
        self.int3();
    }

    // ---------------------------------------------------------------------------
    // Runtime calls

    /// Call a runtime routine.
    pub unsafe fn call_runtime_runtime_function(&self, f: Ptr<RuntimeFunction>, num_arguments: i32) {
        // If the expected number of arguments of the runtime function is
        // constant, we check that the actual number of arguments match the
        // expectation.
        check!(f.nargs < 0 || f.nargs as i32 == num_arguments, c"f->nargs < 0 || f->nargs == num_arguments");
        // TODO(1236192): Most runtime routines don't need the number of
        // arguments passed in because it is constant. At some point we
        // should remove this need and make the runtime routine entry code
        // smarter.
        self.move_(RAX, num_arguments as isize);
        self.load_address(RBX, ExternalReference::create_runtime_function(f));
        let switch_to_central = self.options().is_wasm;
        self.call_builtin(Builtins::RuntimeCEntry(f.result_size as i32, switch_to_central));
    }

    /// Convenience function: tail call a runtime routine (jump)
    pub unsafe fn tail_call_runtime(&self, fid: FunctionId) {
        let function = Runtime::function_for_id(fid);
        rt::dcheck!(1 == function.result_size);
        if function.nargs >= 0 {
            self.move_(RAX, function.nargs as isize);
        }
        self.jump_to_external_reference(Ptr::to(&mut ExternalReference::create_function_id(fid)), false);
    }

    /// Jump to a runtime routines
    pub unsafe fn jump_to_external_reference(&self, ext: Ptr<ExternalReference>, builtin_exit_frame: bool) {
        // Set the entry point and jump to the C entry runtime stub.
        self.load_address(RBX, *ext);
        self.tail_call_builtin(Builtins::CEntry(1, ArgvMode::Stack, builtin_exit_frame, false));
    }

    /// TODO(olivf): Rename to GenerateTailCallToUpdatedFunction.
    pub unsafe fn generate_tail_call_to_returned_code(&self, function_id: FunctionId, jump_mode: JumpMode) {
        {
            let _scope = rt::scoped(FrameScope::new(self.p(), StackFrame::INTERNAL));
            // Push a copy of the target function, the new target, the actual argument
            // count, and the dispatch handle.
            self.push_register(JAVA_SCRIPT_CALL_TARGET_REGISTER);
            self.push_register(JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            self.smi_tag(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            self.push_register(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            self.push_dispatch_handle(JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            // Function is also the parameter to the runtime call.
            self.push_register(JAVA_SCRIPT_CALL_TARGET_REGISTER);
            self.call_runtime_with_num_arguments(function_id, 1);
            // Restore target function, new target, actual argument count and dispatch
            // handle.

            self.pop_dispatch_handle(JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            self.pop(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            self.smi_untag_unsigned(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
            self.pop(JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            self.pop(JAVA_SCRIPT_CALL_TARGET_REGISTER);
        }
        self.load_entrypoint_from_js_dispatch_table(RCX, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER);
        rt::dcheck!(matches!(jump_mode, JumpMode::Jump));
        self.jmp_register(RCX, false);
    }

    /// Calculate how much stack space (in bytes) are required to store caller
    /// registers excluding those specified in the arguments.
    pub unsafe fn required_stack_size_for_caller_saved(&self, fp_mode: SaveFPRegsMode, exclusion: Register) -> i32 {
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
    pub unsafe fn push_caller_saved(&self, fp_mode: SaveFPRegsMode, exclusion: Register) -> i32 {
        let mut bytes: i32 = 0;
        bytes = bytes.wrapping_add(self.push_all(CALLER_SAVED.sub_register(exclusion)));
        if matches!(fp_mode, SaveFPRegsMode::Save) {
            bytes =
                bytes.wrapping_add(self.push_all_xmm_register(ALLOCATABLE_DOUBLE_REGISTERS, STACK_SAVED_SAVED_FP_SIZE));
        }
        bytes
    }

    /// Restore caller saved registers from the stack, and return the number of
    /// bytes stack pointer is adjusted.
    pub unsafe fn pop_caller_saved(&self, fp_mode: SaveFPRegsMode, exclusion: Register) -> i32 {
        let mut bytes: i32 = 0;
        if matches!(fp_mode, SaveFPRegsMode::Save) {
            bytes =
                bytes.wrapping_add(self.pop_all_xmm_register(ALLOCATABLE_DOUBLE_REGISTERS, STACK_SAVED_SAVED_FP_SIZE));
        }
        bytes = bytes.wrapping_add(self.pop_all(CALLER_SAVED.sub_register(exclusion)));
        bytes
    }

    pub unsafe fn push_all(&self, registers: RegListBase<Register>) -> i32 {
        let mut bytes: i32 = 0;
        let begin = registers.begin();
        let end = registers.end();
        while begin.ne(end) {
            let reg = begin.deref();
            self.pushq(reg);
            bytes = bytes.wrapping_add(SYSTEM_POINTER_SIZE);
            begin.inc();
        }
        bytes
    }

    pub unsafe fn pop_all(&self, registers: RegListBase<Register>) -> i32 {
        let mut bytes: i32 = 0;
        let range = reversed_register(registers);
        let begin = range.begin_2();
        let end = range.end_2();
        while begin.ne(end) {
            let reg = begin.deref();
            self.popq(reg);
            bytes = bytes.wrapping_add(SYSTEM_POINTER_SIZE);
            begin.inc();
        }
        bytes
    }

    pub unsafe fn push_all_xmm_register(&self, registers: RegListBase<XMMRegister>, stack_slot_size: i32) -> i32 {
        if registers.is_empty() {
            return 0;
        }
        let delta = stack_slot_size.wrapping_mul(registers.count() as i32);
        self.allocate_stack_space_i32(delta);
        let mut slot: i32 = 0;
        let begin = registers.begin();
        let end = registers.end();
        while begin.ne(end) {
            let reg = begin.deref();
            if stack_slot_size == DOUBLE_SIZE {
                self.movsd::<Operand, XMMRegister>(
                    {
                        rt::local!(v = Operand::construct(RSP, slot));
                        *v
                    },
                    reg,
                );
            } else if stack_slot_size == SIMD256_SIZE {
                self.vmovdqu_operand_ymm_register(
                    {
                        rt::local!(v = Operand::construct(RSP, slot));
                        *v
                    },
                    YMMRegister::from_code(reg.code() as i32),
                );
            } else {
                rt::dcheck!(stack_slot_size == 2 * DOUBLE_SIZE);
                self.movdqu::<Operand, XMMRegister>(
                    {
                        rt::local!(v = Operand::construct(RSP, slot));
                        *v
                    },
                    reg,
                );
            }
            slot = slot.wrapping_add(stack_slot_size);
            begin.inc();
        }
        // DCHECK_EQ(slot, stack_slot_size * registers.Count());
        delta
    }

    pub unsafe fn pop_all_xmm_register(&self, registers: RegListBase<XMMRegister>, stack_slot_size: i32) -> i32 {
        if registers.is_empty() {
            return 0;
        }
        let mut slot: i32 = 0;
        let begin = registers.begin();
        let end = registers.end();
        while begin.ne(end) {
            let reg = begin.deref();
            if stack_slot_size == DOUBLE_SIZE {
                self.movsd::<XMMRegister, Operand>(reg, {
                    rt::local!(v = Operand::construct(RSP, slot));
                    *v
                });
            } else if stack_slot_size == SIMD256_SIZE {
                self.vmovdqu_ymm_register(YMMRegister::from_code(reg.code() as i32), {
                    rt::local!(v = Operand::construct(RSP, slot));
                    *v
                });
            } else {
                rt::dcheck!(stack_slot_size == 2 * DOUBLE_SIZE);
                self.movdqu::<XMMRegister, Operand>(reg, {
                    rt::local!(v = Operand::construct(RSP, slot));
                    *v
                });
            }
            slot = slot.wrapping_add(stack_slot_size);
            begin.inc();
        }
        // DCHECK_EQ(slot, stack_slot_size * registers.Count());
        let delta = slot;
        self.addq::<Register, Immediate>(RSP, Immediate::new(delta));
        delta
    }

    /// Define movq here instead of using AVX_OP. movq is defined using templates
    /// and there is a function template `void movq(P1)`, while technically
    /// impossible, will be selected when deducing the arguments for AvxHelper.
    pub unsafe fn movq(&self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmovq(dst, src);
        } else {
            Assembler::movq_xmm_register(self, dst, src);
        }
    }

    pub unsafe fn movq_register(&self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmovq_register(dst, src);
        } else {
            Assembler::movq_register_xmm_register(self, dst, src);
        }
    }

    pub unsafe fn pextrq(&self, dst: Register, src: XMMRegister, imm8: i8) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpextrq(dst, src, imm8);
        } else {
            Assembler::pextrq(self, dst, src, imm8);
        }
    }

    pub unsafe fn cvtss2sd(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtss2sd(dst, src, src);
        } else {
            Assembler::cvtss2sd(self, dst, src);
        }
    }

    pub unsafe fn cvtss2sd_operand(&self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtss2sd_operand(dst, dst, src);
        } else {
            Assembler::cvtss2sd_operand(self, dst, src);
        }
    }

    pub unsafe fn cvtsd2ss(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtsd2ss(dst, src, src);
        } else {
            Assembler::cvtsd2ss(self, dst, src);
        }
    }

    pub unsafe fn cvtsd2ss_operand(&self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtsd2ss_operand(dst, dst, src);
        } else {
            Assembler::cvtsd2ss_operand(self, dst, src);
        }
    }

    pub unsafe fn cvtlsi2sd(&self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtlsi2sd(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(self, dst, dst);
            Assembler::cvtlsi2sd_register(self, dst, src);
        }
    }

    pub unsafe fn cvtlsi2sd_operand(&self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtlsi2sd_operand(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(self, dst, dst);
            Assembler::cvtlsi2sd(self, dst, src);
        }
    }

    pub unsafe fn cvtlsi2ss(&self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtlsi2ss(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(self, dst, dst);
            Assembler::cvtlsi2ss_register(self, dst, src);
        }
    }

    pub unsafe fn cvtlsi2ss_operand(&self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtlsi2ss_operand(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(self, dst, dst);
            Assembler::cvtlsi2ss(self, dst, src);
        }
    }

    /// cvtsi2sd and cvtsi2ss instructions only write to the low 64/32-bit of dst
    /// register, which hinders register renaming and makes dependence chains
    /// longer. So we use xorpd to clear the dst register before cvtsi2sd for
    /// non-AVX and a scratch XMM register as first src for AVX to solve this
    /// issue.
    pub unsafe fn cvtqsi2ss(&self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtqsi2ss(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(self, dst, dst);
            Assembler::cvtqsi2ss_register(self, dst, src);
        }
    }

    pub unsafe fn cvtqsi2ss_operand(&self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtqsi2ss_operand(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorps(self, dst, dst);
            Assembler::cvtqsi2ss(self, dst, src);
        }
    }

    pub unsafe fn cvtqsi2sd(&self, dst: XMMRegister, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtqsi2sd(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(self, dst, dst);
            Assembler::cvtqsi2sd_register(self, dst, src);
        }
    }

    pub unsafe fn cvtqsi2sd_operand(&self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvtqsi2sd_operand(dst, SCRATCH_DOUBLE_REG, src);
        } else {
            Assembler::xorpd(self, dst, dst);
            Assembler::cvtqsi2sd(self, dst, src);
        }
    }

    pub unsafe fn cvtlui2ss(&self, dst: XMMRegister, src: Register) {
        // Zero-extend the 32 bit value to 64 bit.
        self.movl::<Register, Register>(SCRATCH_REGISTER, src);
        self.cvtqsi2ss(dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtlui2ss_operand(&self, dst: XMMRegister, src: Operand) {
        // Zero-extend the 32 bit value to 64 bit.
        self.movl::<Register, Operand>(SCRATCH_REGISTER, src);
        self.cvtqsi2ss(dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtlui2sd(&self, dst: XMMRegister, src: Register) {
        // Zero-extend the 32 bit value to 64 bit.
        self.movl::<Register, Register>(SCRATCH_REGISTER, src);
        self.cvtqsi2sd(dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtlui2sd_operand(&self, dst: XMMRegister, src: Operand) {
        // Zero-extend the 32 bit value to 64 bit.
        self.movl::<Register, Operand>(SCRATCH_REGISTER, src);
        self.cvtqsi2sd(dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtqui2ss(&self, dst: XMMRegister, src: Register) {
        let mut done = Label::new();
        self.cvtqsi2ss(dst, src);
        self.testq_register::<Register>(src, src);
        self.j(Condition::Positive, done.p(), LabelDistance::Near);
        // Compute {src/2 | (src&1)} (retain the LSB to avoid rounding errors).
        if src.ne(SCRATCH_REGISTER.base) {
            Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, src);
        }
        self.shrq_register(SCRATCH_REGISTER, Immediate::new(1));
        // The LSB is shifted into CF. If it is set, set the LSB in {tmp}.
        let mut msb_not_set = Label::new();
        self.j(Condition::NOT_CARRY, msb_not_set.p(), LabelDistance::Near);
        self.orq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(1));
        self.bind(msb_not_set.p());
        self.cvtqsi2ss(dst, SCRATCH_REGISTER);
        self.addss::<XMMRegister>(dst, dst);
        self.bind(done.p());
    }

    pub unsafe fn cvtqui2ss_operand(&self, dst: XMMRegister, src: Operand) {
        Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, src);
        self.cvtqui2ss(dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvtqui2sd(&self, dst: XMMRegister, src: Register) {
        let mut done = Label::new();
        self.cvtqsi2sd(dst, src);
        self.testq_register::<Register>(src, src);
        self.j(Condition::Positive, done.p(), LabelDistance::Near);
        // Compute {src/2 | (src&1)} (retain the LSB to avoid rounding errors).
        if src.ne(SCRATCH_REGISTER.base) {
            Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, src);
        }
        self.shrq_register(SCRATCH_REGISTER, Immediate::new(1));
        // The LSB is shifted into CF. If it is set, set the LSB in {tmp}.
        let mut msb_not_set = Label::new();
        self.j(Condition::NOT_CARRY, msb_not_set.p(), LabelDistance::Near);
        self.orq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(1));
        self.bind(msb_not_set.p());
        self.cvtqsi2sd(dst, SCRATCH_REGISTER);
        self.addsd::<XMMRegister>(dst, dst);
        self.bind(done.p());
    }

    pub unsafe fn cvtqui2sd_operand(&self, dst: XMMRegister, src: Operand) {
        Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, src);
        self.cvtqui2sd(dst, SCRATCH_REGISTER);
    }

    pub unsafe fn cvttss2si(&self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttss2si(dst, src);
        } else {
            Assembler::cvttss2si_xmm_register(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2si<XMMRegister>: cvttss2si(&self, dst: Register, src: XMMRegister) = Self::cvttss2si);

impl MacroAssembler {
    pub unsafe fn cvttss2si_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttss2si_operand(dst, src);
        } else {
            Assembler::cvttss2si(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2si<Operand>: cvttss2si(&self, dst: Register, src: Operand) = Self::cvttss2si_operand);

impl MacroAssembler {
    pub unsafe fn cvttsd2si(&self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttsd2si(dst, src);
        } else {
            Assembler::cvttsd2si_xmm_register(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2si<XMMRegister>: cvttsd2si(&self, dst: Register, src: XMMRegister) = Self::cvttsd2si);

impl MacroAssembler {
    pub unsafe fn cvttsd2si_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttsd2si_operand(dst, src);
        } else {
            Assembler::cvttsd2si(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2si<Operand>: cvttsd2si(&self, dst: Register, src: Operand) = Self::cvttsd2si_operand);

impl MacroAssembler {
    pub unsafe fn cvttss2siq(&self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttss2siq(dst, src);
        } else {
            Assembler::cvttss2siq(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2siq<XMMRegister>: cvttss2siq(&self, dst: Register, src: XMMRegister) = Self::cvttss2siq);

impl MacroAssembler {
    pub unsafe fn cvttss2siq_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttss2siq_operand(dst, src);
        } else {
            Assembler::cvttss2siq_operand(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttss2siq<Operand>: cvttss2siq(&self, dst: Register, src: Operand) = Self::cvttss2siq_operand);

impl MacroAssembler {
    pub unsafe fn cvttsd2siq(&self, dst: Register, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttsd2siq(dst, src);
        } else {
            Assembler::cvttsd2siq(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2siq<XMMRegister>: cvttsd2siq(&self, dst: Register, src: XMMRegister) = Self::cvttsd2siq);

impl MacroAssembler {
    pub unsafe fn cvttsd2siq_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcvttsd2siq_operand(dst, src);
        } else {
            Assembler::cvttsd2siq_operand(self, dst, src);
        }
    }
}

rt::forward!(MacroAssembler as Cvttsd2siq<Operand>: cvttsd2siq(&self, dst: Register, src: Operand) = Self::cvttsd2siq_operand);

impl MacroAssembler {
    pub unsafe fn cvtph2pd(&self, dst: XMMRegister, src: XMMRegister) {
        self.vcvtph2ps(dst, src);
        self.cvtss2sd(dst, dst);
    }

    pub unsafe fn cvtpd2ph(&self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        let tmp2 = SCRATCH_REGISTER;
        // DCHECK_NE(tmp, tmp2);
        // DCHECK_NE(dst, src);
        // Conversion algo from
        // https://github.com/tc39/proposal-float16array/issues/12#issuecomment-2256642971
        let mut f32tof16 = Label::new();
        // Convert Float64 -> Float32.
        self.cvtsd2ss(dst, src);
        self.vmovd_register(tmp, dst);
        // Mask off sign bit.
        self.andl_register::<Immediate>(tmp, Immediate::new(FP32_WITHOUT_SIGN_MASK as i32));
        // Underflow to zero.
        self.cmpl::<Register, Immediate>(tmp, Immediate::new(FP32_MIN_FP16_ZERO_REPRESENTABLE as i32));
        self.j(Condition::Below, f32tof16.p(), LabelDistance::Far);
        // Overflow to infinity.
        self.cmpl::<Register, Immediate>(tmp, Immediate::new(FP32_MAX_FP16_REPRESENTABLE as i32));
        self.j(Condition::AboveEqual, f32tof16.p(), LabelDistance::Far);
        // Detection of subnormal numbers.
        self.cmpl::<Register, Immediate>(tmp, Immediate::new(FP32_SUBNORMAL_THRESHOLD_OF_FP16 as i32));
        if use_apx_setzucc() {
            self.setzucc(Condition::AboveEqual, tmp2);
        } else {
            self.setcc(Condition::AboveEqual, tmp2);
            self.movzxbl::<Register>(tmp2, tmp2);
        }
        // Compute 0x1000 for normal and 0x0000 for denormal numbers.
        self.shll_register(tmp2, Immediate::new(12));
        // Look at the last thirteen bits of the mantissa which will be shifted out
        // when converting from float32 to float16. (The round and sticky bits.)
        // Normal numbers: If the round bit is set and sticky bits are zero, then
        // adjust the float32 mantissa.
        // Denormal numbers: If all bits are zero, then adjust the mantissa.
        self.andl_register::<Immediate>(tmp, Immediate::new(0x1fff));
        // Check round and sticky bits.
        self.cmpl::<Register, Register>(tmp, tmp2);
        self.j(Condition::NotEqual, f32tof16.p(), LabelDistance::Far);
        // Adjust mantissa by -1/0/+1.
        self.move_xmm_register_u32(SCRATCH_DOUBLE_REG, 1);
        Assembler::psignd(self, SCRATCH_DOUBLE_REG, src);
        Assembler::paddd(self, dst, SCRATCH_DOUBLE_REG);
        self.bind(f32tof16.p());
        // Convert Float32 -> Float16.
        self.vcvtps2ph_xmm_register(dst, dst, 4);
    }
}

pub trait Cvttss2siq<T>: Sized {
    unsafe fn cvttss2siq(&self, dst: Register, src: T);
}

pub trait Cvttsd2siq<T>: Sized {
    unsafe fn cvttsd2siq(&self, dst: Register, src: T);
}

pub unsafe fn convert_float_to_uint64<OperandOrXMMRegister: Copy>(
    masm: Ptr<MacroAssembler>,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: Ptr<Label>,
) where
    MacroAssembler: Cvttss2siq<OperandOrXMMRegister>,
    Assembler: Vaddss<OperandOrXMMRegister> + Addss<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttss2siq<OperandOrXMMRegister>>::cvttss2siq(&masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    masm.testq_register::<Register>(dst, dst);
    masm.j(Condition::Positive, success.p(), LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    masm.move_xmm_register(SCRATCH_DOUBLE_REG, -9223372036854775808.0);
    masm.addss::<OperandOrXMMRegister>(SCRATCH_DOUBLE_REG, src);
    masm.cvttss2siq(dst, SCRATCH_DOUBLE_REG);
    masm.testq_register::<Register>(dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    masm.j(Condition::Negative, if !fail.is_null() { fail } else { success.p() }, LabelDistance::Far);
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    masm.move_(SCRATCH_REGISTER, isize::MIN);
    masm.orq_register::<Register>(dst, SCRATCH_REGISTER);
    masm.bind(success.p());
}

pub unsafe fn convert_float_to_uint64_is_double<OperandOrXMMRegister: Copy>(
    masm: Ptr<MacroAssembler>,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: Ptr<Label>,
) where
    MacroAssembler: Cvttsd2siq<OperandOrXMMRegister>,
    Assembler: Vaddsd<OperandOrXMMRegister> + Addsd<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttsd2siq<OperandOrXMMRegister>>::cvttsd2siq(&masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    masm.testq_register::<Register>(dst, dst);
    masm.j(Condition::Positive, success.p(), LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    masm.move_xmm_register_f64(SCRATCH_DOUBLE_REG, -9223372036854775808.0);
    masm.addsd::<OperandOrXMMRegister>(SCRATCH_DOUBLE_REG, src);
    masm.cvttsd2siq(dst, SCRATCH_DOUBLE_REG);
    masm.testq_register::<Register>(dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    masm.j(Condition::Negative, if !fail.is_null() { fail } else { success.p() }, LabelDistance::Far);
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    masm.move_(SCRATCH_REGISTER, isize::MIN);
    masm.orq_register::<Register>(dst, SCRATCH_REGISTER);
    masm.bind(success.p());
}

pub trait Cvttss2si<T>: Sized {
    unsafe fn cvttss2si(&self, dst: Register, src: T);
}

pub trait Cvttsd2si<T>: Sized {
    unsafe fn cvttsd2si(&self, dst: Register, src: T);
}

pub unsafe fn convert_float_to_uint32<OperandOrXMMRegister: Copy>(
    masm: Ptr<MacroAssembler>,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: Ptr<Label>,
) where
    MacroAssembler: Cvttss2si<OperandOrXMMRegister>,
    Assembler: Vaddss<OperandOrXMMRegister> + Addss<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttss2si<OperandOrXMMRegister>>::cvttss2si(&masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    masm.testl::<Register, Register>(dst, dst);
    masm.j(Condition::Positive, success.p(), LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    masm.move_xmm_register(SCRATCH_DOUBLE_REG, -2147483648.0);
    masm.addss::<OperandOrXMMRegister>(SCRATCH_DOUBLE_REG, src);
    masm.cvttss2si(dst, SCRATCH_DOUBLE_REG);
    masm.testl::<Register, Register>(dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    masm.j(Condition::Negative, if !fail.is_null() { fail } else { success.p() }, LabelDistance::Far);
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    masm.move_(SCRATCH_REGISTER, 0x80000000);
    masm.orl_register::<Register>(dst, SCRATCH_REGISTER);
    masm.bind(success.p());
}

pub unsafe fn convert_float_to_uint32_is_double<OperandOrXMMRegister: Copy>(
    masm: Ptr<MacroAssembler>,
    dst: Register,
    src: OperandOrXMMRegister,
    fail: Ptr<Label>,
) where
    MacroAssembler: Cvttsd2si<OperandOrXMMRegister>,
    Assembler: Vaddsd<OperandOrXMMRegister> + Addsd<OperandOrXMMRegister>,
{
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    <MacroAssembler as Cvttsd2si<OperandOrXMMRegister>>::cvttsd2si(&masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    masm.testl::<Register, Register>(dst, dst);
    masm.j(Condition::Positive, success.p(), LabelDistance::Far);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    masm.move_xmm_register_f64(SCRATCH_DOUBLE_REG, -2147483648.0);
    masm.addsd::<OperandOrXMMRegister>(SCRATCH_DOUBLE_REG, src);
    masm.cvttsd2si(dst, SCRATCH_DOUBLE_REG);
    masm.testl::<Register, Register>(dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    masm.j(Condition::Negative, if !fail.is_null() { fail } else { success.p() }, LabelDistance::Far);
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    masm.move_(SCRATCH_REGISTER, 0x80000000);
    masm.orl_register::<Register>(dst, SCRATCH_REGISTER);
    masm.bind(success.p());
}

impl MacroAssembler {
    pub unsafe fn cvttsd2uiq(&self, dst: Register, src: Operand, fail: Ptr<Label>) {
        convert_float_to_uint64_is_double(self.p(), dst, src, fail);
    }

    pub unsafe fn cvttsd2uiq_xmm_register(&self, dst: Register, src: XMMRegister, fail: Ptr<Label>) {
        convert_float_to_uint64_is_double(self.p(), dst, src, fail);
    }

    pub unsafe fn cvttsd2ui(&self, dst: Register, src: Operand, fail: Ptr<Label>) {
        convert_float_to_uint32_is_double(self.p(), dst, src, fail);
    }

    pub unsafe fn cvttsd2ui_xmm_register(&self, dst: Register, src: XMMRegister, fail: Ptr<Label>) {
        convert_float_to_uint32_is_double(self.p(), dst, src, fail);
    }

    pub unsafe fn cvttss2uiq(&self, dst: Register, src: Operand, fail: Ptr<Label>) {
        convert_float_to_uint64(self.p(), dst, src, fail);
    }

    pub unsafe fn cvttss2uiq_xmm_register(&self, dst: Register, src: XMMRegister, fail: Ptr<Label>) {
        convert_float_to_uint64(self.p(), dst, src, fail);
    }

    pub unsafe fn cvttss2ui(&self, dst: Register, src: Operand, fail: Ptr<Label>) {
        convert_float_to_uint32(self.p(), dst, src, fail);
    }

    pub unsafe fn cvttss2ui_xmm_register(&self, dst: Register, src: XMMRegister, fail: Ptr<Label>) {
        convert_float_to_uint32(self.p(), dst, src, fail);
    }

    pub unsafe fn cmpeqss(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcmpeqss(dst, src);
        } else {
            Assembler::cmpeqss(self, dst, src);
        }
    }

    pub unsafe fn cmpeqsd(&self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vcmpeqsd(dst, src);
        } else {
            Assembler::cmpeqsd(self, dst, src);
        }
    }

    pub unsafe fn s256_not(&self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        if use_avx10_1() {
            // 0x33 = ~src1 (independent of dst and src2).
            self.vpternlogd_ymm_register(dst, src, src, 0x33, OpMask::_0, MaskingType::Merging);
            return;
        }
        if dst.eq(src.base.base) {
            self.vpcmpeqd_ymm_register(scratch, scratch, scratch);
            self.vpxor_ymm_register(dst, dst, scratch);
        } else {
            self.vpcmpeqd_ymm_register(dst, dst, dst);
            self.vpxor_ymm_register(dst, dst, src);
        }
    }

    /// AVX10 path requires dst == mask.
    pub unsafe fn s256_select(
        &self,
        dst: YMMRegister,
        mask: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        scratch: YMMRegister,
    ) {
        if use_avx10_1() {
            // 0xCA = dst ? src1 : src2,
            // so the destination must already hold the mask.
            let _cmp = cmp_eq_impl_lhs_ymm_register(dst, mask);
            rt::check!(_cmp, v8_fatal, c"dst == mask");
            self.vpternlogd_ymm_register(dst, src1, src2, 0xca, OpMask::_0, MaskingType::Merging);
            return;
        }
        // v256.select = v256.or(v256.and(v1, c), v256.andnot(v2, c)).
        // pandn(x, y) = !x & y, so we have to flip the mask and input.
        self.vpandn_ymm_register(scratch, mask, src2);
        self.vpand_ymm_register(dst, src1, mask);
        self.vpor_ymm_register(dst, dst, scratch);
    }

    // ----------------------------------------------------------------------------
    // Smi tagging, untagging and tag detection.

    /// Returns a register holding the smi value. The register MUST NOT be
    /// modified. It may be the "smi 1 constant" register.
    pub unsafe fn get_smi_constant(&self, source: TaggedSmi) -> Register {
        self.move_smi(SCRATCH_REGISTER, source);
        SCRATCH_REGISTER
    }

    pub unsafe fn cmp(&self, dst: Register, src: i32) {
        if src == 0 {
            self.testl::<Register, Register>(dst, dst);
        } else {
            self.cmpl::<Register, Immediate>(dst, Immediate::new(src));
        }
    }

    pub unsafe fn cmpq(&self, dst: Register, src: i32) {
        if src == 0 {
            self.testq_register::<Register>(dst, dst);
        } else {
            Assembler::cmpq::<Register, Immediate>(self, dst, Immediate::new(src));
        }
    }

    pub unsafe fn cmpb(&self, dst: Register, src: i32) {
        if src == 0 {
            self.testb_register(dst, dst);
        } else {
            Assembler::cmpb(self, dst, Immediate::new(src));
        }
    }

    /// SIMD128
    pub unsafe fn i64x2_abs(&self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if use_avx10_1() {
            self.vpabsq(dst, src);
            return;
        }
        self.i64x2_abs_pre_avx10(dst, src, scratch);
    }

    pub unsafe fn i64x2_shr_s(&self, dst: XMMRegister, src: XMMRegister, shift: u8, xmm_tmp: XMMRegister) {
        rt::dcheck!(64 > shift);
        if use_avx10_1() {
            self.vpsraq_u8(dst, src, shift);
            return;
        }
        // DCHECK(xmm_tmp.is_valid());
        // DCHECK_NE(xmm_tmp, dst);
        // DCHECK_NE(xmm_tmp, src);
        self.i64x2_shr_s_pre_avx10(dst, src, shift, xmm_tmp);
    }

    pub unsafe fn i64x2_shr_s_register(
        &self,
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
            self.move_register(tmp_shift, shift);
            self.and(tmp_shift, Immediate::new(0x3F));
            self.movd::<XMMRegister, Register>(xmm_shift, tmp_shift);
            self.vpsraq(dst, src, xmm_shift);
            return;
        }
        // DCHECK(xmm_tmp.is_valid());
        // DCHECK_NE(xmm_tmp, dst);
        // DCHECK_NE(xmm_tmp, src);
        // DCHECK_NE(xmm_tmp, xmm_shift);
        self.i64x2_shr_s_pre_avx10_register(dst, src, shift, xmm_tmp, xmm_shift, tmp_shift);
    }

    pub unsafe fn i64x2_mul(
        &self,
        dst: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if use_avx10_1() {
            self.vpmullq(dst, lhs, rhs);
            return;
        }
        // DCHECK(tmp1.is_valid());
        // DCHECK(tmp2.is_valid());
        // DCHECK(!are_aliased(dst, tmp1, tmp2));
        // DCHECK(!are_aliased(lhs, tmp1, tmp2));
        // DCHECK(!are_aliased(rhs, tmp1, tmp2));
        self.i64x2_mul_pre_avx10(dst, lhs, rhs, tmp1, tmp2);
    }

    pub unsafe fn i8x16_popcnt(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: Register,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if use_avx10_1() {
            self.vpopcntb(dst, src);
            return;
        }
        // DCHECK(tmp1.is_valid());
        // DCHECK(tmp2.is_valid());
        // DCHECK(scratch.is_valid());
        // DCHECK(!are_aliased(dst, tmp1, tmp2));
        // DCHECK(!are_aliased(src, tmp1, tmp2));
        self.i8x16_popcnt_pre_avx10(dst, src, tmp1, tmp2, scratch);
    }

    pub unsafe fn s128_not(&self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if use_avx10_1() {
            // 0x33 = ~src1 (independent of dst and src2).
            self.vpternlogd(dst, src, src, 0x33, OpMask::_0, MaskingType::Merging);
            return;
        }
        self.s128_not_pre_avx10(dst, src, scratch);
    }

    /// AVX10 and SSE paths require dst == mask.
    pub unsafe fn s128_select(
        &self,
        dst: XMMRegister,
        mask: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        if use_avx10_1() {
            // 0xCA = dst ? src1 : src2,
            // so the destination must already hold the mask.
            let _cmp = cmp_eq_impl_lhs_xmm_register(dst, mask);
            rt::check!(_cmp, v8_fatal, c"dst == mask");
            self.vpternlogd(dst, src1, src2, 0xca, OpMask::_0, MaskingType::Merging);
            return;
        }
        self.s128_select_pre_avx10(dst, mask, src1, src2, scratch);
    }

    /// SIMD256
    pub unsafe fn i64x4_mul(
        &self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        tmp1: YMMRegister,
        tmp2: YMMRegister,
    ) {
        if use_avx10_1() {
            self.vpmullq_ymm_register(dst, lhs, rhs);
            return;
        }
        // DCHECK(tmp1.is_valid());
        // DCHECK(tmp2.is_valid());
        // DCHECK(!are_aliased(dst, tmp1, tmp2));
        // DCHECK(!are_aliased(lhs, tmp1, tmp2));
        // DCHECK(!are_aliased(rhs, tmp1, tmp2));
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        // 1. Multiply high dword of each qword of left with right.
        self.vpsrlq_ymm_register_u8(tmp1, lhs, 32);
        self.vpmuludq_ymm_register(tmp1, tmp1, rhs);
        // 2. Multiply high dword of each qword of right with left.
        self.vpsrlq_ymm_register_u8(tmp2, rhs, 32);
        self.vpmuludq_ymm_register(tmp2, tmp2, lhs);
        // 3. Add 1 and 2, then shift left by 32 (this is the high dword of result).
        self.vpaddq_ymm_register(tmp2, tmp2, tmp1);
        self.vpsllq_ymm_register_u8(tmp2, tmp2, 32);
        // 4. Multiply low dwords (this is the low dword of result).
        self.vpmuludq_ymm_register(dst, lhs, rhs);
        // 5. Add 3 and 4.
        self.vpaddq_ymm_register(dst, dst, tmp2);
    }

    pub unsafe fn i16x16_splat(&self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vpbroadcastw::<Operand>(dst, src);
    }

    pub unsafe fn i16x16_splat_register(&self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vmovd(dst.base, src);
        self.vpbroadcastw::<YMMRegister>(dst, dst);
    }

    pub unsafe fn i32x8_splat(&self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vpbroadcastd::<Operand>(dst, src);
    }

    pub unsafe fn i32x8_splat_register(&self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vmovd(dst.base, src);
        self.vpbroadcastd::<YMMRegister>(dst, dst);
    }

    pub unsafe fn i64x4_splat(&self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vpbroadcastq_ymm_register::<Operand>(dst, src);
    }

    pub unsafe fn i64x4_splat_register(&self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vmovq(dst.base, src);
        self.vpbroadcastq_ymm_register::<YMMRegister>(dst, dst);
    }

    pub unsafe fn i8x32_splat(&self, dst: YMMRegister, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vpbroadcastb::<Operand>(dst, src);
    }

    pub unsafe fn i8x32_splat_register(&self, dst: YMMRegister, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vmovd(dst.base, src);
        self.vpbroadcastb::<YMMRegister>(dst, dst);
    }

    pub unsafe fn f64x4_splat(&self, dst: YMMRegister, src: XMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vbroadcastsd_xmm_register(dst, src);
    }

    pub unsafe fn f32x8_splat(&self, dst: YMMRegister, src: XMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vbroadcastss_ymm_register_xmm_register(dst, src);
    }

    pub unsafe fn f16x8_splat(&self, dst: XMMRegister, src: XMMRegister) {
        self.vcvtps2ph_xmm_register(dst, src, 0);
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpbroadcastw_xmm_register::<XMMRegister>(dst, dst);
        } else {
            self.vpshuflw(dst, dst, 0);
            self.vpunpcklqdq(dst, dst, dst);
        }
    }

    pub unsafe fn f64x4_min(&self, dst: YMMRegister, lhs: YMMRegister, rhs: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vminpd_ymm_register(scratch, lhs, rhs);
        self.vminpd_ymm_register(dst, rhs, lhs);
        self.vorpd_ymm_register(scratch, scratch, dst);
        self.vcmpunordpd_ymm_register(dst, dst, scratch);
        self.vorpd_ymm_register(scratch, scratch, dst);
        self.vpsrlq_ymm_register_u8(dst, dst, 13);
        self.vandnpd_ymm_register(dst, dst, scratch);
    }

    pub unsafe fn f64x4_max(&self, dst: YMMRegister, lhs: YMMRegister, rhs: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vmaxpd_ymm_register(scratch, lhs, rhs);
        self.vmaxpd_ymm_register(dst, rhs, lhs);
        self.vxorpd_ymm_register(dst, dst, scratch);
        self.vorpd_ymm_register(scratch, scratch, dst);
        self.vsubpd_ymm_register(scratch, scratch, dst);
        self.vcmpunordpd_ymm_register(dst, dst, scratch);
        self.vpsrlq_ymm_register_u8(dst, dst, 13);
        self.vandnpd_ymm_register(dst, dst, scratch);
    }

    pub unsafe fn f32x8_min(&self, dst: YMMRegister, lhs: YMMRegister, rhs: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vminps_ymm_register(scratch, lhs, rhs);
        self.vminps_ymm_register(dst, rhs, lhs);
        self.vorps_ymm_register(scratch, scratch, dst);
        self.vcmpunordps_ymm_register(dst, dst, scratch);
        self.vorps_ymm_register(scratch, scratch, dst);
        self.vpsrld_ymm_register_u8(dst, dst, 10);
        self.vandnps_ymm_register(dst, dst, scratch);
    }

    pub unsafe fn f32x8_max(&self, dst: YMMRegister, lhs: YMMRegister, rhs: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vmaxps_ymm_register(scratch, lhs, rhs);
        self.vmaxps_ymm_register(dst, rhs, lhs);
        self.vxorps_ymm_register(dst, dst, scratch);
        self.vorps_ymm_register(scratch, scratch, dst);
        self.vsubps_ymm_register(scratch, scratch, dst);
        self.vcmpunordps_ymm_register(dst, dst, scratch);
        self.vpsrld_ymm_register_u8(dst, dst, 10);
        self.vandnps_ymm_register(dst, dst, scratch);
    }
}

pub unsafe fn canonicalize_f16x8_nans(
    masm: Ptr<MacroAssembler>,
    dst: XMMRegister,
    value: XMMRegister,
    scratch: XMMRegister,
) {
    masm.vpsllw_u8(dst, value, 1);
    masm.vpsrlw_u8(dst, dst, 1);
    masm.vpcmpeqw(scratch, scratch, scratch);
    masm.vpsrlw_u8(scratch, scratch, 11);
    masm.vpsllw_u8(scratch, scratch, 10);
    masm.vpcmpgtw(dst, dst, scratch);
    masm.vpor(value, value, dst);
    masm.vpsrlw_u8(dst, dst, 7);
    masm.vpandn(dst, dst, value);
}

impl MacroAssembler {
    pub unsafe fn f16x8_min(
        &self,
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
            self.vminph(xscratch, lhs, rhs);
            self.vminph(xdst, rhs, lhs);
            self.vpor(xscratch, xscratch, xdst);
            canonicalize_f16x8_nans(self.p(), xdst, xscratch, xscratch2);
            return;
        }
        self.vcvtph2ps_ymm_register(scratch, lhs);
        self.vcvtph2ps_ymm_register(scratch2, rhs);
        // The minps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform minps in both orders, merge the results, and adjust.
        self.vminps_ymm_register(dst, scratch, scratch2);
        self.vminps_ymm_register(scratch, scratch2, scratch);
        // Propagate -0's and NaNs, which may be non-canonical.
        self.vorps_ymm_register(scratch, scratch, dst);
        // Canonicalize NaNs by quieting and clearing the payload.
        self.vcmpunordps_ymm_register(dst, dst, scratch);
        self.vorps_ymm_register(scratch, scratch, dst);
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpsrld_ymm_register_u8(dst, dst, 10);
        } else {
            let xdst = dst.base;
            let xscratch2 = scratch2.base;
            self.vextractf128(xscratch2, dst, 1);
            self.vpsrld_u8(xdst, xdst, 10);
            self.vpsrld_u8(xscratch2, xscratch2, 10);
            self.vperm2f128(dst, dst, scratch2, 0x20);
        }
        self.vandnps_ymm_register(dst, dst, scratch);
        self.vcvtps2ph(dst.base, dst, 0);
    }

    pub unsafe fn f16x8_max(
        &self,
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
            self.vmaxph(xscratch, lhs, rhs);
            self.vmaxph(xdst, rhs, lhs);
            self.vpxor(xdst, xdst, xscratch);
            self.vpor(xscratch, xscratch, xdst);
            self.vsubph(xscratch, xscratch, xdst);
            canonicalize_f16x8_nans(self.p(), xdst, xscratch, xscratch2);
            return;
        }
        self.vcvtph2ps_ymm_register(scratch, lhs);
        self.vcvtph2ps_ymm_register(scratch2, rhs);
        // The maxps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform maxps in both orders, merge the results, and adjust.
        self.vmaxps_ymm_register(dst, scratch, scratch2);
        self.vmaxps_ymm_register(scratch, scratch2, scratch);
        // Find discrepancies.
        self.vxorps_ymm_register(dst, dst, scratch);
        // Propagate NaNs, which may be non-canonical.
        self.vorps_ymm_register(scratch, scratch, dst);
        // Propagate sign discrepancy and (subtle) quiet NaNs.
        self.vsubps_ymm_register(scratch, scratch, dst);
        // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
        self.vcmpunordps_ymm_register(dst, dst, scratch);
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpsrld_ymm_register_u8(dst, dst, 10);
        } else {
            let xdst = dst.base;
            let xscratch2 = scratch2.base;
            self.vextractf128(xscratch2, dst, 1);
            self.vpsrld_u8(xdst, xdst, 10);
            self.vpsrld_u8(xscratch2, xscratch2, 10);
            self.vperm2f128(dst, dst, scratch2, 0x20);
        }
        self.vandnps_ymm_register(dst, dst, scratch);
        self.vcvtps2ph(dst.base, dst, 0);
    }

    /// 1. Zero extend 4 packed 32-bit integers in src1 to 4 packed 64-bit integers
    /// in scratch
    /// 2. Zero extend 4 packed 32-bit integers in src2 to 4 packed 64-bit integers
    /// in dst
    /// 3. Multiply packed doubleword integers in scratch with dst, the extended zero
    /// are ignored
    pub unsafe fn i64x4_ext_mul(
        &self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.vpmovzxdq_ymm_register_xmm_register(scratch, src1);
        self.vpmovzxdq_ymm_register_xmm_register(dst, src2);
        if is_signed {
            self.vpmuldq_ymm_register(dst, scratch, dst);
        } else {
            self.vpmuludq_ymm_register(dst, scratch, dst);
        }
    }

    /// 1. Extend 8 packed 16-bit integers in src1 to 8 packed 32-bit integers in
    /// scratch
    /// 2. Extend 8 packed 16-bit integers in src2 to 8 packed 32-bit integers in dst
    /// 3. Multiply the packed doubleword integers in scratch and dst and store the
    /// low 32 bits of each product in dst.
    pub unsafe fn i32x8_ext_mul(
        &self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        if is_signed {
            self.vpmovsxwd_ymm_register_xmm_register(scratch, src1);
        } else {
            self.vpmovzxwd_ymm_register_xmm_register(scratch, src1);
        }
        if is_signed {
            self.vpmovsxwd_ymm_register_xmm_register(dst, src2);
        } else {
            self.vpmovzxwd_ymm_register_xmm_register(dst, src2);
        }
        self.vpmulld_ymm_register(dst, dst, scratch);
    }

    pub unsafe fn i16x16_ext_mul(
        &self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        if is_signed {
            self.vpmovsxbw_ymm_register_xmm_register(scratch, src1);
        } else {
            self.vpmovzxbw_ymm_register_xmm_register(scratch, src1);
        }
        if is_signed {
            self.vpmovsxbw_ymm_register_xmm_register(dst, src2);
        } else {
            self.vpmovzxbw_ymm_register_xmm_register(dst, src2);
        }
        self.vpmullw_ymm_register(dst, dst, scratch);
    }

    pub unsafe fn i32x8_ext_add_pairwise_i16x16_s(&self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.move_xmm_register_u32(scratch.base, 1);
        self.vpbroadcastw::<YMMRegister>(scratch, scratch);
        // vpmaddwd multiplies signed words in src and op, producing
        // signed doublewords, then adds pairwise.
        // src = |l0|l1|...|l14|l15|
        // dst = |l0*1+l1*1|l2*1+l3*1|...|l14*1+l15*1|
        self.vpmaddwd_ymm_register(dst, src, scratch);
    }

    pub unsafe fn i32x8_ext_add_pairwise_i16x16_u(&self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        // src = |l0|l1|...l14|l15|
        // scratch = |0|l0|0|l2|...|0|l14|
        self.vpsrld_ymm_register_u8(scratch, src, 16);
        // dst = |0|l1|0|l3|...|0|l15|
        self.vpblendw_ymm_register(dst, src, scratch, 0xAA);
        self.vpaddd_ymm_register(dst, dst, scratch);
    }

    pub unsafe fn i16x16_ext_add_pairwise_i8x32_s(&self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.move_xmm_register_u32(scratch.base, 1);
        self.vpbroadcastb::<YMMRegister>(scratch, scratch);
        // pmaddubsw treats the first operand as unsigned, so scratch here should
        // be first operand
        // src = |l0|l1|...|l34|l35|
        // dst = |l0*1+l1*1|l2*1+l3*1|...|l34*1+l35*1|
        self.vpmaddubsw_ymm_register(dst, scratch, src);
    }

    pub unsafe fn i16x16_ext_add_pairwise_i8x32_u(&self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.move_xmm_register_u32(scratch.base, 1);
        self.vpbroadcastb::<YMMRegister>(scratch, scratch);
        self.vpmaddubsw_ymm_register(dst, src, scratch);
    }

    pub unsafe fn i32x8_s_convert_f32x8(
        &self,
        dst: YMMRegister,
        src: YMMRegister,
        tmp: YMMRegister,
        scratch: Register,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        let int32_overflow_as_float = self.external_reference_as_operand_external_reference(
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
        self.vcmpeqps_ymm_register(tmp, src, src);
        self.vandps_ymm_register(dst, src, tmp);
        self.vcmpgeps_ymm_register_operand(tmp, src, int32_overflow_as_float);
        self.vcvttps2dq_ymm_register(dst, dst);
        self.vpxor_ymm_register(dst, dst, tmp);
    }

    pub unsafe fn i16x8_s_convert_f16x8(
        &self,
        dst: YMMRegister,
        src: XMMRegister,
        tmp: YMMRegister,
        scratch: Register,
    ) {
        let op = self.external_reference_as_operand_external_reference(
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float(),
            scratch,
        );
        // Convert source f16 to f32.
        self.vcvtph2ps_ymm_register(dst, src);
        // Compare it to itself, NaNs are turn to 0s because don't equal to itself.
        self.vcmpeqps_ymm_register(tmp, dst, dst);
        // Reset NaNs.
        self.vandps_ymm_register(dst, dst, tmp);
        // Detect positive Infinity as an overflow above MAX_INT32.
        self.vcmpgeps_ymm_register_operand(tmp, dst, op);
        // Convert f32 to i32.
        self.vcvttps2dq_ymm_register(dst, dst);
        // cvttps2dq sets all out of range lanes to 0x8000'0000,
        // but as soon as source values are result of conversion from f16,
        // and so less than MAX_INT32, only +Infinity is an issue.
        // Convert all infinities to MAX_INT32 and let vpackssdw
        // clamp it to MAX_INT16 later.
        // 0x8000'0000 xor 0xffff'ffff(from 2 steps before) = 0x7fff'ffff (MAX_INT32)
        self.vxorps_ymm_register(dst, dst, tmp);
        // We now have 8 i32 values in {dst}: 4 in the lower 128 bits and 4 in the
        // upper 128 bits. Extract the upper 128 bits into {xtmp} and pack all 8
        // values into {xdst} as saturated i16s.
        let xdst = dst.base;
        let xtmp = tmp.base;
        self.vextractf128(xtmp, dst, 1);
        self.vpackssdw(xdst, xdst, xtmp);
    }

    pub unsafe fn i16x8_trunc_f16x8_u(&self, dst: YMMRegister, src: XMMRegister, tmp: YMMRegister) {
        let op = self.external_reference_as_operand_external_reference(
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float(),
            SCRATCH_REGISTER,
        );
        self.vcvtph2ps_ymm_register(dst, src);
        // NAN->0, negative->0.
        self.vxorps_ymm_register(tmp, tmp, tmp);
        self.vmaxps_ymm_register(dst, dst, tmp);
        // Detect positive Infinity as an overflow above MAX_INT32.
        self.vcmpgeps_ymm_register_operand(tmp, dst, op);
        // Convert to int.
        self.vcvttps2dq_ymm_register(dst, dst);
        // cvttps2dq sets all out of range lanes to 0x8000'0000,
        // but as soon as source values are result of conversion from f16,
        // and so less than MAX_INT32, only +Infinity is an issue.
        // Convert all infinities to MAX_INT32 and let vpackusdw
        // clamp it to MAX_INT16 later.
        // 0x8000'0000 xor 0xffff'ffff(from 2 steps before) = 0x7fff'ffff (MAX_INT32)
        self.vxorps_ymm_register(dst, dst, tmp);
        let xdst = dst.base;
        let xtmp = tmp.base;
        self.vextractf128(xtmp, dst, 1);
        self.vpackusdw(xdst, xdst, xtmp);
    }

    pub unsafe fn f16x8_s_convert_i16x8(&self, dst: XMMRegister, src: XMMRegister, tmp: YMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpmovsxwd_ymm_register_xmm_register(tmp, src);
        } else {
            let xtmp = tmp.base;
            self.vpshufd(xtmp, src, 0x4E);
            self.vpmovsxwd(dst, src);
            self.vpmovsxwd(xtmp, xtmp);
            self.vperm2f128(tmp, YMMRegister::from_code(dst.code() as i32), tmp, 0x20);
        }
        self.vcvtdq2ps_ymm_register(tmp, tmp);
        self.vcvtps2ph(dst, tmp, 0);
    }

    pub unsafe fn f16x8_u_convert_i16x8(&self, dst: XMMRegister, src: XMMRegister, tmp: YMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            self.vpmovzxwd_ymm_register_xmm_register(tmp, src);
        } else {
            let xtmp = tmp.base;
            self.vpshufd(xtmp, src, 0x4E);
            self.vpmovzxwd(dst, src);
            self.vpmovzxwd(xtmp, xtmp);
            self.vperm2f128(tmp, YMMRegister::from_code(dst.code() as i32), tmp, 0x20);
        }
        self.vcvtdq2ps_ymm_register(tmp, tmp);
        self.vcvtps2ph(dst, tmp, 0);
    }

    /// Computes the remainder of {lhs} and {rhs}, as fmod does. Jumps to {slow},
    /// with the inputs unchanged, if this takes more than one division, if {rhs}
    /// is 0, or if an input isn't finite. Needs FMA3.
    pub unsafe fn float64_mod_or_jump(
        &self,
        dst: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        tmp: Register,
        double_tmp: XMMRegister,
        slow: Ptr<Label>,
    ) {
        // DCHECK(!are_aliased(lhs, double_tmp, SCRATCH_DOUBLE_REG));
        // DCHECK(!are_aliased(rhs, double_tmp, SCRATCH_DOUBLE_REG));
        // DCHECK(!are_aliased(tmp, SCRATCH_REGISTER));
        let abs_lhs = SCRATCH_DOUBLE_REG;
        let remainder = double_tmp;
        self.abspd(abs_lhs, lhs, SCRATCH_REGISTER);
        // The quotient has the sign of {rhs}, so its product with {rhs} is positive.
        self.vdivsd(remainder, abs_lhs, rhs);
        self.vroundsd(remainder, remainder, remainder, RoundingMode::RoundToZero);
        self.vfnmadd213sd(remainder, rhs, abs_lhs);
        // The division can round up to the next integer, and large quotients aren't
        // exact. But whatever integer the quotient is, a remainder from 0 to |rhs| is
        // the right one. It is a multiple of the last bit of one of the inputs and
        // not larger than either of them, so it is exact, too. Doubles from 0 to
        // infinity are in the same order as their bits, and the bits of all other
        // doubles are larger numbers.
        self.vmovq_register(tmp, remainder);
        self.vmovq_register(SCRATCH_REGISTER, rhs);
        self.btrq(SCRATCH_REGISTER, Immediate::new(63));
        Assembler::cmpq::<Register, Register>(self, tmp, SCRATCH_REGISTER);
        self.j(Condition::AboveEqual, slow, LabelDistance::Far);
        // The result has the sign of {lhs}, even if it is 0.
        self.vxorpd(SCRATCH_DOUBLE_REG, abs_lhs, lhs);
        self.vorpd(dst, remainder, SCRATCH_DOUBLE_REG);
    }

    pub unsafe fn f16x8_qfma(
        &self,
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
        self.vcvtph2ps_ymm_register(tmp, src1);
        self.vcvtph2ps_ymm_register(tmp2, src2);
        self.vcvtph2ps_ymm_register(dst, src3);
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            self.vfmadd231ps_ymm_register(dst, tmp, tmp2);
        } else {
            self.vmulps_ymm_register(tmp, tmp, tmp2);
            self.vaddps_ymm_register(dst, tmp, dst);
        }
        self.vcvtps2ph(dst.base, dst, 0);
    }

    pub unsafe fn f16x8_qfms(
        &self,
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
        self.vcvtph2ps_ymm_register(tmp, src1);
        self.vcvtph2ps_ymm_register(tmp2, src2);
        self.vcvtph2ps_ymm_register(dst, src3);
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            self.vfnmadd231ps_ymm_register(dst, tmp, tmp2);
        } else {
            self.vmulps_ymm_register(tmp, tmp, tmp2);
            self.vsubps_ymm_register(dst, dst, tmp);
        }
        self.vcvtps2ph(dst.base, dst, 0);
    }

    pub unsafe fn f32x8_qfma(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base.base) {
                self.vfmadd132ps_ymm_register(dst, src3, src2);
            } else if dst.eq(src2.base.base) {
                self.vfmadd213ps_ymm_register(dst, src1, src3);
            } else if dst.eq(src3.base.base) {
                self.vfmadd231ps_ymm_register(dst, src1, src2);
            } else {
                self.vmovups_ymm_register(dst, src2);
                self.vfmadd213ps_ymm_register(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulps_ymm_register(tmp, src1, src2);
            self.vaddps_ymm_register(dst, tmp, src3);
        } else {
            Assembler::movaps(self, tmp.base, src1.base);
            self.mulps(tmp.base, src2.base);
            if dst.ne(src3.base.base) {
                Assembler::movaps(self, dst.base, src3.base);
            }
            Assembler::addps(self, dst.base, tmp.base);
        }
    }

    pub unsafe fn f32x8_qfms(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base.base) {
                self.vfnmadd132ps_ymm_register(dst, src3, src2);
            } else if dst.eq(src2.base.base) {
                self.vfnmadd213ps_ymm_register(dst, src1, src3);
            } else if dst.eq(src3.base.base) {
                self.vfnmadd231ps_ymm_register(dst, src1, src2);
            } else {
                self.vmovups_ymm_register(dst, src2);
                self.vfnmadd213ps_ymm_register(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulps_ymm_register(tmp, src1, src2);
            self.vsubps_ymm_register(dst, src3, tmp);
        } else {
            Assembler::movaps(self, tmp.base, src1.base);
            self.mulps(tmp.base, src2.base);
            if dst.ne(src3.base.base) {
                Assembler::movaps(self, dst.base, src3.base);
            }
            Assembler::subps(self, dst.base, tmp.base);
        }
    }

    pub unsafe fn f64x4_qfma(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base.base) {
                self.vfmadd132pd_ymm_register(dst, src3, src2);
            } else if dst.eq(src2.base.base) {
                self.vfmadd213pd_ymm_register(dst, src1, src3);
            } else if dst.eq(src3.base.base) {
                self.vfmadd231pd_ymm_register(dst, src1, src2);
            } else {
                self.vmovups_ymm_register(dst, src2);
                self.vfmadd213pd_ymm_register(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulpd_ymm_register(tmp, src1, src2);
            self.vaddpd_ymm_register(dst, tmp, src3);
        } else {
            Assembler::movaps(self, tmp.base, src1.base);
            self.mulpd(tmp.base, src2.base);
            if dst.ne(src3.base.base) {
                Assembler::movaps(self, dst.base, src3.base);
            }
            self.addpd(dst.base, tmp.base);
        }
    }

    pub unsafe fn f64x4_qfms(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            if dst.eq(src1.base.base) {
                self.vfnmadd132pd_ymm_register(dst, src3, src2);
            } else if dst.eq(src2.base.base) {
                self.vfnmadd213pd_ymm_register(dst, src1, src3);
            } else if dst.eq(src3.base.base) {
                self.vfnmadd231pd_ymm_register(dst, src1, src2);
            } else {
                self.vmovups_ymm_register(dst, src2);
                self.vfnmadd213pd_ymm_register(dst, src1, src3);
            }
        } else if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulpd_ymm_register(tmp, src1, src2);
            self.vsubpd_ymm_register(dst, src3, tmp);
        } else {
            Assembler::movaps(self, tmp.base, src1.base);
            self.mulpd(tmp.base, src2.base);
            if dst.ne(src3.base.base) {
                Assembler::movaps(self, dst.base, src3.base);
            }
            Assembler::subpd(self, dst.base, tmp.base);
        }
    }

    pub unsafe fn i32x8_dot_i8x32_i7x32_add_s(
        &self,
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
            self.vpdpbssd_ymm_register(dst, src2, src1);
            return;
        } else if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            self.vpdpbusd_ymm_register(dst, src2, src1);
            return;
        }
        // DCHECK_NE(scratch, splat_reg);
        // splat_reg = i16x16.splat(1)
        self.vpcmpeqd_ymm_register(splat_reg, splat_reg, splat_reg);
        self.vpsrlw_ymm_register_u8(splat_reg, splat_reg, 15);
        self.vpmaddubsw_ymm_register(scratch, src2, src1);
        self.vpmaddwd_ymm_register(scratch, splat_reg, scratch);
        self.vpaddd_ymm_register(dst, src3, scratch);
    }

    pub unsafe fn i32x8_trunc_f32x8_u(
        &self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch1: YMMRegister,
        scratch2: YMMRegister,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        // NAN->0, negative->0.
        self.vpxor_ymm_register(scratch1, scratch1, scratch1);
        self.vmaxps_ymm_register(dst, src, scratch1);
        // scratch1: float representation of max_signed.
        self.vpcmpeqd_ymm_register(scratch1, scratch1, scratch1);
        self.vpsrld_ymm_register_u8(scratch1, scratch1, 1); // 0x7fffffff
        self.vcvtdq2ps_ymm_register(scratch1, scratch1); // 0x4f000000
        // scratch2: convert (src-max_signed).
        // Set positive overflow lanes to 0x7FFFFFFF.
        // Set negative lanes to 0.
        self.vsubps_ymm_register(scratch2, dst, scratch1);
        self.vcmpleps_ymm_register(scratch1, scratch1, scratch2);
        self.vcvttps2dq_ymm_register(scratch2, scratch2);
        self.vpxor_ymm_register(scratch2, scratch2, scratch1);
        self.vpxor_ymm_register(scratch1, scratch1, scratch1);
        self.vpmaxsd_ymm_register(scratch2, scratch2, scratch1);
        // Convert to int. Overflow lanes above max_signed will be 0x80000000.
        self.vcvttps2dq_ymm_register(dst, dst);
        // Add (src-max_signed) for overflow lanes.
        self.vpaddd_ymm_register(dst, dst, scratch2);
    }

    pub unsafe fn negpd(&self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        if dst.eq(src.base.base) {
            self.vpcmpeqq_ymm_register(scratch, scratch, scratch);
            self.vpsllq_ymm_register_u8(scratch, scratch, 63);
            self.vpxor_ymm_register(dst, dst, scratch);
        } else {
            self.vpcmpeqq_ymm_register(dst, dst, dst);
            self.vpsllq_ymm_register_u8(dst, dst, 63);
            self.vpxor_ymm_register(dst, dst, src);
        }
    }

    pub unsafe fn negps(&self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        if dst.eq(src.base.base) {
            self.vpcmpeqd_ymm_register(scratch, scratch, scratch);
            self.vpslld_ymm_register_u8(scratch, scratch, 31);
            self.vpxor_ymm_register(dst, dst, scratch);
        } else {
            self.vpcmpeqd_ymm_register(dst, dst, dst);
            self.vpslld_ymm_register_u8(dst, dst, 31);
            self.vpxor_ymm_register(dst, dst, src);
        }
    }

    // ---------------------------------------------------------------------------
    // Conversions between tagged smi values and non-tagged integer values.

    /// Tag an word-size value. The result must be known to be a valid smi value.
    pub unsafe fn smi_tag(&self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        rt::dcheck!(Self::SMI_SHIFT == 1);
        self.addl::<Register, Register>(reg, reg);
    }

    /// Requires dst != src
    pub unsafe fn smi_tag_with_src(&self, dst: Register, src: Register) {
        if dst.ne(src.base) {
            self.movl::<Register, Register>(dst, src);
        }
        self.smi_tag(dst);
    }

    /// Convert smi to word-size sign-extended value.
    pub unsafe fn smi_untag(&self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        // TODO(v8:7703): Is there a way to avoid this sign extension when pointer
        // compression is enabled?
        self.sarl_register(reg, Immediate::new(Self::SMI_SHIFT));
        self.movsxlq(reg, reg);
    }

    pub unsafe fn smi_untag_unsigned(&self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        // This check doesn't make sense for sandbox testing since this value
        // might be legitimately corrupted.
        self.shrl_register(reg, Immediate::new(Self::SMI_SHIFT));
    }

    /// Requires dst != src
    pub unsafe fn smi_untag_with_src(&self, dst: Register, src: Register) {
        // DCHECK(dst != src);
        self.movsxlq(dst, src);
        // TODO(v8:7703): Call smi_untag(reg) if we can find a way to avoid the extra
        // mov when pointer compression is enabled.
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        self.sarq_register(dst, Immediate::new(Self::SMI_SHIFT));
    }

    pub unsafe fn smi_untag_with_src_operand(&self, dst: Register, src: Operand) {
        if smi_values_are32_bits() {
            // Sign extend to 64-bit.
            self.movsxlq_operand(dst, {
                rt::local!(v = Operand::construct_with_operand(src, Self::SMI_SHIFT / BITS_PER_BYTE));
                *v
            });
        } else {
            rt::dcheck!(smi_values_are31_bits());
            self.movsxlq_operand(dst, src);
            self.sarq_register(dst, Immediate::new(Self::SMI_SHIFT));
        }
    }

    pub unsafe fn smi_untag_unsigned_with_src(&self, dst: Register, src: Operand) {
        if smi_values_are32_bits() {
            // Zero extend to 64-bit.
            self.movl::<Register, Operand>(dst, {
                rt::local!(v = Operand::construct_with_operand(src, Self::SMI_SHIFT / BITS_PER_BYTE));
                *v
            });
        } else {
            rt::dcheck!(smi_values_are31_bits());
            self.movl::<Register, Operand>(dst, src);
            // This check doesn't make sense for sandbox testing since this value
            // might be legitimately corrupted.
            self.shrl_register(dst, Immediate::new(Self::SMI_SHIFT));
        }
    }

    /// Convert smi to 32-bit value.
    pub unsafe fn smi_to_int32(&self, reg: Register) {
        const { assert!(SMI_TAG == 0) };
        rt::dcheck!(smi_values_are32_bits() || smi_values_are31_bits());
        self.sarl_register(reg, Immediate::new(Self::SMI_SHIFT));
    }

    pub unsafe fn smi_to_int32_with_src(&self, dst: Register, src: Register) {
        if dst.ne(src.base) {
            self.mov_tagged::<Register>(dst, src);
        }
        self.smi_to_int32(dst);
    }

    /// Simple comparison of smis.  Both sides must be known smis to use these,
    /// otherwise use Cmp.
    pub unsafe fn smi_compare(&self, smi1: Register, smi2: Register) {
        Assembler::cmp_tagged::<Register, Register>(self, smi1, smi2);
    }

    pub unsafe fn smi_compare_smi(&self, dst: Register, src: TaggedSmi) { self.cmp_smi(dst, src); }

    pub unsafe fn cmp_smi(&self, dst: Register, src: TaggedSmi) {
        if src.value() == 0 {
            self.test_tagged(dst, dst);
        } else {
            Assembler::cmp_tagged::<Register, Immediate>(self, dst, Immediate::from_smi(src));
        }
    }

    pub unsafe fn smi_compare_operand(&self, dst: Register, src: Operand) {
        Assembler::cmp_tagged::<Register, Operand>(self, dst, src);
    }

    pub unsafe fn smi_compare_operand_operand(&self, dst: Operand, src: Register) {
        Assembler::cmp_tagged::<Operand, Register>(self, dst, src);
    }

    pub unsafe fn smi_compare_operand_operand_smi(&self, dst: Operand, src: TaggedSmi) {
        if smi_values_are32_bits() {
            self.cmpl::<Operand, Immediate>(
                {
                    rt::local!(v = Operand::construct_with_operand(dst, Self::SMI_SHIFT / BITS_PER_BYTE));
                    *v
                },
                Immediate::new(src.value()),
            );
        } else {
            rt::dcheck!(smi_values_are31_bits());
            self.cmpl::<Operand, Immediate>(dst, Immediate::from_smi(src));
        }
    }

    pub unsafe fn cmp_operand(&self, dst: Operand, src: TaggedSmi) {
        // The Operand cannot use the smi register.
        let smi_reg = self.get_smi_constant(src);
        rt::dcheck!(!dst.address_uses_register(smi_reg));
        Assembler::cmp_tagged::<Operand, Register>(self, dst, smi_reg);
    }

    /// This can be used in testing to ensure we never rely on what is in the
    /// unused smi bits.
    pub unsafe fn clobber_decompressed_smi_bits(&self, src: Register) {
        self.rolq_register(src, Immediate::new(ROT_TO_UNUSED));
        self.xorq_register::<Immediate>(src, Immediate::new(CLOBBER_MASK as i32));
        self.rorq_register(src, Immediate::new(ROT_TO_UNUSED));
    }
}

pub const CLOBBER_MASK: u32 = 0x515151;

pub const ROT_TO_UNUSED: i32 = 64 - SMI_SHIFT_SIZE - SMI_TAG_SIZE - SMI_VALUE_SIZE;

impl MacroAssembler {
    /// Functions performing a check on a known or potential smi. Returns
    /// a condition that is satisfied if the check is successful.
    pub unsafe fn check_smi(&self, src: Register) -> Condition {
        const { assert!(SMI_TAG == 0) };
        self.testb_immediate(src, Immediate::new(SMI_TAG_MASK as i32));
        Condition::ZERO
    }

    pub unsafe fn check_smi_operand(&self, src: Operand) -> Condition {
        const { assert!(SMI_TAG == 0) };
        self.testb_operand(src, Immediate::new(SMI_TAG_MASK as i32));
        Condition::ZERO
    }

    // Test-and-jump functions. Typically combines a check function
    // above with a conditional jump.

    /// Jump to label if the value is a tagged smi.
    pub unsafe fn jump_if_smi(&self, src: Register, on_smi: Ptr<Label>, near_jump: LabelDistance) {
        let smi = self.check_smi(src);
        self.j(smi, on_smi, near_jump);
    }

    /// Jump to label if the value is not a tagged smi.
    pub unsafe fn jump_if_not_smi(&self, src: Register, on_not_smi: Ptr<Label>, near_jump: LabelDistance) {
        let smi = self.check_smi(src);
        self.j(negate_condition(smi), on_not_smi, near_jump);
    }

    /// Jump to label if the value is not a tagged smi.
    pub unsafe fn jump_if_not_smi_operand(&self, src: Operand, on_not_smi: Ptr<Label>, near_jump: LabelDistance) {
        let smi = self.check_smi_operand(src);
        self.j(negate_condition(smi), on_not_smi, near_jump);
    }

    // Operations on tagged smi values.

    // Smis represent a subset of integers. The subset is always equivalent to
    // a two's complement interpretation of a fixed number of bits.

    /// Add an integer constant to a tagged smi, giving a tagged smi as result.
    /// No overflow testing on the result is done.
    pub unsafe fn smi_add_constant(&self, dst: Operand, constant: TaggedSmi) {
        if constant.value() != 0 {
            if smi_values_are32_bits() {
                self.addl::<Operand, Immediate>(
                    {
                        rt::local!(v = Operand::construct_with_operand(dst, Self::SMI_SHIFT / BITS_PER_BYTE));
                        *v
                    },
                    Immediate::new(constant.value()),
                );
            } else if TAGGED_SIZE == INT64_SIZE {
                // Sign-extend value after addition
                self.movl::<Register, Operand>(SCRATCH_REGISTER, dst);
                self.addl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::from_smi(constant));
                self.movsxlq(SCRATCH_REGISTER, SCRATCH_REGISTER);
                Assembler::movq::<Operand, Register>(self, dst, SCRATCH_REGISTER);
            } else {
                rt::dcheck!(TAGGED_SIZE == INT32_SIZE);
                self.addl::<Operand, Immediate>(dst, Immediate::from_smi(constant));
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
    pub unsafe fn smi_to_index(&self, dst: Register, src: Register, shift: i32) -> SmiIndex {
        if smi_values_are32_bits() {
            // DCHECK(is_uint6(shift));
            // There is a possible optimization if shift is in the range 60-63, but that
            // will (and must) never happen.
            if dst.ne(src.base) {
                Assembler::movq::<Register, Register>(self, dst, src);
            }
            if shift < Self::SMI_SHIFT {
                self.sarq_register(dst, Immediate::new(Self::SMI_SHIFT.wrapping_sub(shift)));
            } else {
                self.shlq_register(dst, Immediate::new(shift - Self::SMI_SHIFT));
            }
            SmiIndex::new(dst, ScaleFactor::Times1)
        } else {
            rt::dcheck!(smi_values_are31_bits());
            // We have to sign extend the index register to 64-bit as the SMI might
            // be negative.
            self.movsxlq(dst, src);
            if shift < Self::SMI_SHIFT {
                self.sarq_register(dst, Immediate::new(Self::SMI_SHIFT.wrapping_sub(shift)));
            } else if shift != Self::SMI_SHIFT {
                if shift - Self::SMI_SHIFT <= ScaleFactor::Times8 as i32 {
                    return SmiIndex::new(dst, ScaleFactor::from_raw((shift - Self::SMI_SHIFT) as i8));
                }
                self.shlq_register(dst, Immediate::new(shift - Self::SMI_SHIFT));
            }
            SmiIndex::new(dst, ScaleFactor::Times1)
        }
    }

    /// Caution: if {reg} is a 32-bit negative int, it should be sign-extended to
    /// 64-bit before calling this function.
    pub unsafe fn switch(
        &self,
        scratch: Register,
        reg: Register,
        case_value_base: i32,
        labels: Ptr<Ptr<Label>>,
        num_labels: i32,
    ) {
        let table = scratch;
        let mut fallthrough = Label::new();
        let mut jump_table = Label::new();
        if case_value_base != 0 {
            self.subq_ps::<Register, Immediate>(reg, Immediate::new(case_value_base));
        }
        Assembler::cmpq::<Register, Immediate>(self, reg, Immediate::new(num_labels));
        self.j(Condition::AboveEqual, fallthrough.p(), LabelDistance::Far);
        self.leaq(table, Operand::new(jump_table.p(), 0));
        self.jmp_operand(
            {
                rt::local!(v = Operand::construct_with_index(table, reg, ScaleFactor::Times8, 0));
                *v
            },
            false,
        );
        // Emit the jump table inline, under the assumption that it's not too big.
        self.align(SYSTEM_POINTER_SIZE);
        self.bind(jump_table.p());
        for i in 0..num_labels {
            self.dq(*labels.offset(i as isize));
        }
        self.bind(fallthrough.p());
    }

    pub unsafe fn push_smi(&self, source: TaggedSmi) {
        let smi = source.ptr() as isize;
        if is_int32(smi) {
            self.push_immediate(Immediate::new(smi as i32));
            return;
        }
        let first_byte_set = (count_trailing_zeros64(smi as usize) / 8) as i32;
        let last_byte_set = (63u32.wrapping_sub(count_leading_zeros64(smi as usize)) / 8) as i32;
        if first_byte_set == last_byte_set {
            // This sequence has only 7 bytes, compared to the 12 bytes below.
            self.push_immediate(Immediate::new(0));
            self.movb_operand_immediate(
                {
                    rt::local!(v = Operand::construct(RSP, first_byte_set));
                    *v
                },
                Immediate::new(smi.wrapping_shr(8i32.wrapping_mul(first_byte_set) as u32) as i8 as i32),
            );
            return;
        }
        let constant = self.get_smi_constant(source);
        self.push_register(constant);
    }
}

rt::forward!(MacroAssembler as Push<TaggedSmi>: push(&self, source: TaggedSmi) = Self::push_smi);

impl MacroAssembler {
    // ----------------------------------------------------------------------------

    pub unsafe fn move_smi(&self, dst: Register, source: TaggedSmi) {
        const { assert!(SMI_TAG == 0) };
        let value = source.value();
        if value == 0 {
            self.xorl_register::<Register>(dst, dst);
        } else if smi_values_are32_bits() {
            self.move_usize(dst, source.ptr(), RelocInfoMode::NO_INFO);
        } else {
            let uvalue = source.ptr() as u32;
            self.move_(dst, uvalue as isize);
        }
    }

    pub unsafe fn move_operand_isize(&self, dst: Operand, x: isize) {
        if is_int32(x) {
            Assembler::movq::<Operand, Immediate>(self, dst, Immediate::new(x as i32));
        } else {
            self.move_(SCRATCH_REGISTER, x);
            Assembler::movq::<Operand, Register>(self, dst, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn move_external_reference(&self, dst: Register, ext: ExternalReference) {
        // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
        // non-isolate-independent code. In many cases it might be cheaper than
        // embedding the relocatable value.
        if self.root_array_available() {
            if ext.is_isolate_field_id() {
                self.leaq(dst, {
                    rt::local!(v = Operand::construct(ROOT_REGISTER, ext.offset_from_root_register()));
                    *v
                });
                return;
            } else if self.options().isolate_independent_code {
                self.indirect_load_external_reference(dst, ext);
                return;
            }
        }
        // External references should not get created with IDs if
        // `!root_array_available()`.
        check!(!ext.is_isolate_field_id(), c"!ext.IsIsolateFieldId()");
        Assembler::movq::<Register, Immediate64>(
            self,
            dst,
            Immediate64::new_usize(ext.address(), RelocInfoMode::EXTERNAL_REFERENCE),
        );
    }

    /// Move if the registers are not identical.
    pub unsafe fn move_register(&self, dst: Register, src: Register) {
        if dst.ne(src.base) {
            Assembler::movq::<Register, Register>(self, dst, src);
        }
    }

    pub unsafe fn move_operand_register(&self, dst: Register, src: Operand) {
        Assembler::movq::<Register, Operand>(self, dst, src);
    }

    pub unsafe fn move_immediate(&self, dst: Register, src: Immediate) {
        if matches!(src.rmode(), RelocInfoMode::NO_INFO) {
            self.move_(dst, src.value() as isize);
        } else {
            self.movl::<Register, Immediate>(dst, src);
        }
    }

    pub unsafe fn move_2_xmm_registers(&self, dst: XMMRegister, src: XMMRegister) {
        if dst.ne(src.base) {
            self.movaps(dst, src);
        }
    }

    /// Move src0 to dst0 and src1 to dst1, handling possible overlaps.
    pub unsafe fn move_pair(&self, dst0: Register, src0: Register, dst1: Register, src1: Register) {
        if dst0.ne(src1.base) {
            // Normal case: Writing to dst0 does not destroy src1.
            self.move_register(dst0, src0);
            self.move_register(dst1, src1);
        } else if dst1.ne(src0.base) {
            // Only dst0 and src1 are the same register,
            // but writing to dst1 does not destroy src0.
            self.move_register(dst1, src1);
            self.move_register(dst0, src0);
        } else {
            // dst0 == src1, and dst1 == src0, a swap is required:
            // dst0 \/ src0
            // dst1 /\ src1
            self.xchgq::<Register>(dst0, dst1);
        }
    }

    pub unsafe fn move_number(&self, dst: Register, value: f64) {
        let mut smi: i32 = 0;
        if double_to_smi_integer(value, smi.p()) {
            self.move_smi(dst, Smi::from_int(smi));
        } else {
            self.movq_heap_number(dst, value);
        }
    }

    pub unsafe fn move_xmm_register_u32(&self, dst: XMMRegister, src: u32) {
        if src == 0 {
            self.xorps(dst, dst);
        } else {
            let nlz = count_leading_zeros_u32(src);
            let ntz = count_trailing_zeros_u32(src);
            let pop = count_population_u32(src);
            rt::dcheck!(0 != pop);
            if pop.wrapping_add(ntz).wrapping_add(nlz) == 32 {
                self.pcmpeqd(dst, dst);
                if ntz != 0 {
                    self.pslld(dst, ntz.wrapping_add(nlz) as u8);
                }
                if nlz != 0 {
                    self.psrld(dst, nlz as u8);
                }
            } else {
                self.movl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(src as i32));
                self.movd::<XMMRegister, Register>(dst, SCRATCH_REGISTER);
            }
        }
    }

    pub unsafe fn move_xmm_register_usize(&self, dst: XMMRegister, src: usize) {
        if src == 0 {
            self.xorpd(dst, dst);
        } else {
            let nlz = count_leading_zeros_usize(src);
            let ntz = count_trailing_zeros(src);
            let pop = count_population_usize(src);
            rt::dcheck!(0 != pop);
            if pop.wrapping_add(ntz).wrapping_add(nlz) == 64 {
                self.pcmpeqd(dst, dst);
                if ntz != 0 {
                    self.psllq(dst, ntz.wrapping_add(nlz) as u8);
                }
                if nlz != 0 {
                    self.psrlq::<u8>(dst, nlz as u8);
                }
            } else {
                let lower = src as u32;
                let upper = (src >> 32) as u32;
                if upper == 0 {
                    self.move_xmm_register_u32(dst, lower);
                } else {
                    Assembler::movq_register_usize(self, SCRATCH_REGISTER, src);
                    self.movq(dst, SCRATCH_REGISTER);
                }
            }
        }
    }

    pub unsafe fn move_xmm_register_usize_with_low(&self, dst: XMMRegister, high: usize, low: usize) {
        if high == low {
            self.move_xmm_register_usize(dst, low);
            self.punpcklqdq(dst, dst);
            return;
        }
        self.move_xmm_register_usize(dst, low);
        Assembler::movq_register_usize(self, SCRATCH_REGISTER, high);
        self.pinsrq(dst, dst, SCRATCH_REGISTER, 1, Ptr::null());
    }

    // ----------------------------------------------------------------------------

    pub unsafe fn cmp_object(&self, dst: Register, source: Handle<Object>) {
        if is_smi_object(source.deref_object()) {
            self.cmp_smi(dst, cast::<Smi, Object, _, _>(source.deref_object()));
        } else if self.root_array_available && self.options().isolate_independent_code {
            // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
            // non-isolate-independent code. In many cases it might be cheaper than
            // embedding the relocatable value.
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            self.indirect_load_constant(SCRATCH_REGISTER, cast::<HeapObject, Object, _, _>(source));
            Assembler::cmp_tagged::<Register, Register>(self, dst, SCRATCH_REGISTER);
        } else {
            let index = self.add_embedded_object(cast::<HeapObject, Object, _, _>(source));
            // DCHECK(is_uint32(index));
            self.cmpl::<Register, Immediate>(
                dst,
                Immediate::with_rmode(index as i32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT),
            );
        }
    }

    // ---------------------------------------------------------------------------
    // Macro instructions.

    /// The compressed pointer to {object} as an immediate. This embeds the object
    /// in the code, so it can't be used for embedded builtins.
    pub unsafe fn compressed_object_immediate(&self, object: Handle_2<HeapObject>) -> Immediate {
        check!(true, c"COMPRESS_POINTERS_BOOL");
        check!(!self.options().isolate_independent_code, c"!options().isolate_independent_code");
        let index = self.add_embedded_object(object);
        // DCHECK(is_uint32(index));
        Immediate::with_rmode(index as i32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT)
    }

    pub unsafe fn cmp_operand_object(&self, dst: Operand, source: Handle<Object>) {
        if is_smi_object(source.deref_object()) {
            self.cmp_operand(dst, cast::<Smi, Object, _, _>(source.deref_object()));
        } else if self.root_array_available && self.options().isolate_independent_code {
            // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
            // non-isolate-independent code. In many cases it might be cheaper than
            // embedding the relocatable value.
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            self.indirect_load_constant(SCRATCH_REGISTER, cast::<HeapObject, Object, _, _>(source));
            Assembler::cmp_tagged::<Operand, Register>(self, dst, SCRATCH_REGISTER);
        } else {
            let index = self.add_embedded_object(cast::<HeapObject, Object, _, _>(source));
            // DCHECK(is_uint32(index));
            self.cmpl::<Operand, Immediate>(
                dst,
                Immediate::with_rmode(index as i32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT),
            );
        }
    }

    /// Checks if value is in range [lower_limit, higher_limit] using a single
    /// comparison. Flags CF=1 or ZF=1 indicate the value is in the range
    /// (condition below_equal).
    pub unsafe fn compare_range(&self, value: Register, lower_limit: u32, higher_limit: u32) {
        rt::dcheck!(lower_limit < higher_limit);
        if lower_limit != 0 {
            self.leal(SCRATCH_REGISTER, {
                rt::local!(v = Operand::construct(value, 0u32.wrapping_sub(lower_limit) as i32));
                *v
            });
            self.cmpl::<Register, Immediate>(
                SCRATCH_REGISTER,
                Immediate::new(higher_limit.wrapping_sub(lower_limit) as i32),
            );
        } else {
            self.cmpl::<Register, Immediate>(value, Immediate::new(higher_limit as i32));
        }
    }

    pub unsafe fn jump_if_is_in_range(
        &self,
        value: Register,
        lower_limit: u32,
        higher_limit: u32,
        on_in_range: Ptr<Label>,
        near_jump: LabelDistance,
    ) {
        self.compare_range(value, lower_limit, higher_limit);
        self.j(Condition::BelowEqual, on_in_range, near_jump);
    }

    pub unsafe fn push_heap_object(&self, source: Handle_2<HeapObject>) {
        self.move_heap_object(SCRATCH_REGISTER, source, RelocInfoMode::FULL_EMBEDDED_OBJECT);
        self.push_register(SCRATCH_REGISTER);
    }

    /// `array` points to the first element (the lowest address).
    /// `array` and `size` are not modified.
    pub unsafe fn push_array(&self, array: Register, size: Register, scratch: Register, order: PushArrayOrder) {
        rt::dcheck!(!are_aliased(array, size, scratch));
        let counter = scratch;
        let mut loop_ = Label::new();
        let mut entry = Label::new();
        if matches!(order, PushArrayOrder::Reverse) {
            self.move_(counter, 0);
            self.jmp(entry.p(), LabelDistance::Far);
            self.bind(loop_.p());
            self.push_operand({
                rt::local!(
                    v = Operand::construct_with_index(array, counter, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0)
                );
                *v
            });
            self.incq::<Register>(counter);
            self.bind(entry.p());
            Assembler::cmpq::<Register, Register>(self, counter, size);
            self.j(Condition::Less, loop_.p(), LabelDistance::Near);
        } else {
            Assembler::movq::<Register, Register>(self, counter, size);
            self.jmp(entry.p(), LabelDistance::Far);
            self.bind(loop_.p());
            self.push_operand({
                rt::local!(
                    v = Operand::construct_with_index(array, counter, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0)
                );
                *v
            });
            self.bind(entry.p());
            self.decq(counter);
            self.j(Condition::GreaterEqual, loop_.p(), LabelDistance::Near);
        }
    }

    pub unsafe fn move_heap_object(&self, result: Register, object: Handle_2<HeapObject>, rmode: RelocInfoMode) {
        // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
        // non-isolate-independent code. In many cases it might be cheaper than
        // embedding the relocatable value.
        if self.root_array_available && self.options().isolate_independent_code {
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            self.indirect_load_constant(result, object);
        } else if RelocInfo::is_compressed_embedded_object(rmode) {
            let index = self.add_embedded_object(object);
            // DCHECK(is_uint32(index));
            self.movl::<Register, Immediate>(result, Immediate::with_rmode(index as i32, rmode));
        } else {
            rt::dcheck!(RelocInfo::is_full_embedded_object(rmode));
            Assembler::movq::<Register, Immediate64>(
                self,
                result,
                Immediate64::new_usize(object.base.address(), rmode),
            );
        }
    }

    /// Embeds a pointer to {object} in the code as data.
    pub unsafe fn embed_object(&self, object: Handle_2<HeapObject>) {
        check!(!self.options().isolate_independent_code, c"!options().isolate_independent_code");
        let index = self.add_embedded_object(object);
        // DCHECK(is_uint32(index));
        self.dd(index as u32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
    }

    pub unsafe fn move_operand_heap_object(&self, dst: Operand, object: Handle_2<HeapObject>, rmode: RelocInfoMode) {
        self.move_heap_object(SCRATCH_REGISTER, object, rmode);
        Assembler::movq::<Operand, Register>(self, dst, SCRATCH_REGISTER);
    }

    /// Emit code to discard a non-negative number of pointer-sized elements
    /// from the stack, clobbering only the rsp register.
    pub unsafe fn drop_(&self, stack_elements: i32) {
        if stack_elements > 0 {
            self.addq::<Register, Immediate>(RSP, Immediate::new(stack_elements.wrapping_mul(SYSTEM_POINTER_SIZE)));
        }
    }

    /// Emit code to discard a positive number of pointer-sized elements
    /// from the stack under the return address which remains on the top,
    /// clobbering the rsp register.
    pub unsafe fn drop_under_return_address(&self, stack_elements: i32, scratch: Register) {
        rt::dcheck!(stack_elements > 0);
        if stack_elements == 1 {
            self.popq_operand({
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            });
            return;
        }
        self.pop_return_address_to(scratch);
        self.drop_(stack_elements);
        self.push_return_address_from(scratch);
    }

    // Helpers for argument handling.

    /// Pushes a single tagged-safe (Smi zero) padding slot. Callers decide
    /// whether a padding slot is needed, usually via should_pad_arguments().
    pub unsafe fn push_tagged_stack_padding(&self) {
        // Smi zero is a valid tagged value in case the slot is visited by the GC.
        self.push_immediate(Immediate::new(0));
    }

    /// Drops a single padding slot. Does not clobber EFLAGS.
    pub unsafe fn drop_stack_padding(&self) {
        // leaq instead of addq to preserve EFLAGS.
        self.leaq(RSP, {
            rt::local!(v = Operand::construct(RSP, SYSTEM_POINTER_SIZE));
            *v
        });
    }

    /// Pushes a single stack argument, preceded by a padding slot when the
    /// target requires 16-byte stack alignment. Intended for the common
    /// "Push(arg); CallRuntime(fid, 1)" pattern.
    pub unsafe fn push_argument(&self, arg: Register) {
        if should_pad_arguments(1) {
            self.push_tagged_stack_padding();
        }
        self.push_register(arg);
    }

    pub unsafe fn push_argument_operand(&self, arg: Operand) {
        if should_pad_arguments(1) {
            self.push_tagged_stack_padding();
        }
        self.push_operand(arg);
    }

    /// Drops arguments assuming that the return address was already popped.
    /// With 16-byte stack alignment, also drops the caller's padding slot if
    /// {count} is odd.
    pub unsafe fn drop_arguments(&self, count: Register) {
        self.leaq(RSP, {
            rt::local!(v = Operand::construct_with_index(RSP, count, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
    }

    /// Drops {count} arguments and the return address stays on top of the stack.
    /// With 16-byte stack alignment, also drops the padding slot that the caller
    /// pushed if {count} is odd. {count} is not modified.
    pub unsafe fn drop_arguments_with_scratch(&self, count: Register, scratch: Register) {
        // DCHECK(!are_aliased(count, scratch));
        self.pop_return_address_to(scratch);
        self.drop_arguments(count);
        self.push_return_address_from(scratch);
    }

    /// Drops {argc} (padded, see above) arguments and pushes {receiver} as the
    /// single (padded) stack argument for the following call.
    pub unsafe fn drop_arguments_and_push_new_receiver(&self, argc: Register, receiver: Register, scratch: Register) {
        rt::dcheck!(!are_aliased(argc, receiver, scratch));
        self.pop_return_address_to(scratch);
        self.drop_arguments(argc);
        // The receiver is the single stack argument of the following call.
        self.push_argument(receiver);
        self.push_return_address_from(scratch);
    }

    pub unsafe fn drop_arguments_and_push_new_receiver_operand(
        &self,
        argc: Register,
        receiver: Operand,
        scratch: Register,
    ) {
        // DCHECK(!are_aliased(argc, scratch));
        rt::dcheck!(!receiver.address_uses_register(scratch));
        self.pop_return_address_to(scratch);
        self.drop_arguments(argc);
        // The receiver is the single stack argument of the following call.
        self.push_argument_operand(receiver);
        self.push_return_address_from(scratch);
    }

    pub unsafe fn push_register(&self, src: Register) { self.pushq(src); }
}

rt::forward!(MacroAssembler as Push<Register>: push(&self, src: Register) = Self::push_register);

impl MacroAssembler {
    pub unsafe fn push_operand(&self, src: Operand) { self.pushq_operand(src); }
}

rt::forward!(MacroAssembler as Push<Operand>: push(&self, src: Operand) = Self::push_operand);

impl MacroAssembler {
    pub unsafe fn push_quad(&self, src: Operand) { self.pushq_operand(src); }

    pub unsafe fn push_immediate(&self, value: Immediate) { self.pushq_immediate(value); }

    pub unsafe fn push_imm32(&self, imm32: i32) { self.pushq_imm32(imm32); }

    pub unsafe fn pop(&self, dst: Register) { self.popq(dst); }

    pub unsafe fn pop_operand(&self, dst: Operand) { self.popq_operand(dst); }

    pub unsafe fn pop_quad(&self, dst: Operand) { self.popq_operand(dst); }

    pub unsafe fn jump(&self, reference: Ptr<ExternalReference>) {
        rt::dcheck!(MacroAssemblerBase::root_array_available(self));
        self.jmp_operand(
            {
                rt::local!(
                    v = Operand::construct(
                        ROOT_REGISTER,
                        MacroAssemblerBase::root_register_offset_for_external_reference_table_entry(
                            self.isolate(),
                            reference
                        )
                    )
                );
                *v
            },
            false,
        );
    }

    pub unsafe fn jump_operand(&self, op: Operand) { self.jmp_operand(op, false); }

    pub unsafe fn jump_operand_with_cc(&self, op: Operand, cc: Condition) {
        let mut skip = Label::new();
        self.j(negate_condition(cc), skip.p(), LabelDistance::Near);
        self.jump_operand(op);
        self.bind(skip.p());
    }

    pub unsafe fn jump_usize(&self, destination: usize, rmode: RelocInfoMode) {
        self.move_usize(SCRATCH_REGISTER, destination, rmode);
        self.jmp_register(SCRATCH_REGISTER, false);
    }

    pub unsafe fn jump_usize_with_cc(&self, destination: usize, rmode: RelocInfoMode, cc: Condition) {
        let mut skip = Label::new();
        self.j(negate_condition(cc), skip.p(), LabelDistance::Near);
        self.jump_usize(destination, rmode);
        self.bind(skip.p());
    }

    pub unsafe fn jump_code(&self, code_object: Handle_2<Code>, rmode: RelocInfoMode) {
        // DCHECK_EQ(sandboxing_mode(), code_object->sandboxing_mode());
        // DCHECK_IMPLIES(options().isolate_independent_code, Builtins::is_isolate_independent_builtin(*code_object));
        let mut builtin = builtin::NoBuiltinId;
        if self.isolate().builtins().IsBuiltinHandle(Handle_2::from_handle(code_object), builtin.p()) {
            self.tail_call_builtin(builtin);
            return;
        }
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        self.jmp_code(code_object, rmode);
    }

    pub unsafe fn jump_code_with_cc(&self, code_object: Handle_2<Code>, rmode: RelocInfoMode, cc: Condition) {
        // DCHECK_EQ(sandboxing_mode(), code_object->sandboxing_mode());
        // DCHECK_IMPLIES(options().isolate_independent_code, Builtins::is_isolate_independent_builtin(*code_object));
        let mut builtin = builtin::NoBuiltinId;
        if self.isolate().builtins().IsBuiltinHandle(Handle_2::from_handle(code_object), builtin.p()) {
            self.tail_call_builtin_with_cc(builtin, cc);
            return;
        }
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        self.j_code(cc, code_object, rmode);
    }

    pub unsafe fn call_external_reference(&self, ext: ExternalReference) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        self.load_address(SCRATCH_REGISTER, ext);
        Assembler::call_register(self, SCRATCH_REGISTER);
    }

    pub unsafe fn call_operand(&self, op: Operand) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        if !CpuFeatures::is_supported(CpuFeature::INTEL_ATOM) {
            Assembler::call_operand(self, op);
        } else {
            Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, op);
            Assembler::call_register(self, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn call_usize(&self, destination: usize, rmode: RelocInfoMode) {
        self.move_usize(SCRATCH_REGISTER, destination, rmode);
        Assembler::call_register(self, SCRATCH_REGISTER);
    }

    pub unsafe fn call_code(&self, code_object: Handle_2<Code>, rmode: RelocInfoMode) {
        // DCHECK_IMPLIES(options().isolate_independent_code, Builtins::is_isolate_independent_builtin(*code_object));
        let mut builtin = builtin::NoBuiltinId;
        if self.isolate().builtins().IsBuiltinHandle(Handle_2::from_handle(code_object), builtin.p()) {
            self.call_builtin(builtin);
            return;
        }
        // DCHECK_EQ(sandboxing_mode(), code_object->sandboxing_mode());
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        Assembler::call_code(self, code_object, rmode);
    }

    pub unsafe fn entry_from_builtin_as_operand(&self, builtin: Builtin) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(self));
        rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::builtin_entry_slot_offset(builtin)));
        *v
    }

    pub unsafe fn entry_from_builtin_index_as_operand(&self, builtin_index: Register) -> Operand {
        if smi_values_are32_bits() {
            // The builtin_index register contains the builtin index as a Smi.
            self.move_register(SCRATCH_REGISTER, builtin_index); // Callee checks for equality.
            self.smi_untag_unsigned(SCRATCH_REGISTER);
            rt::local!(
                v = Operand::construct_with_index(
                    ROOT_REGISTER,
                    SCRATCH_REGISTER,
                    ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                    IsolateData::builtin_entry_table_offset()
                )
            );
            *v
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

    pub unsafe fn call_builtin_by_index(&self, builtin_index: Register) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        self.call_operand(self.entry_from_builtin_index_as_operand(builtin_index));
    }

    pub unsafe fn call_builtin(&self, builtin: Builtin) {
        // Check if this builtin call transitions out of sandboxed execution mode.
        let previous_mode = self.switch_sandboxing_mode_before_call_if_needed(Builtins::SandboxingModeOf(builtin));
        match self.options().builtin_call_jump_mode {
            BuiltinCallJumpMode::Absolute => {
                self.call_usize(self.builtin_entry(builtin), RelocInfoMode::OFF_HEAP_TARGET);
            }
            BuiltinCallJumpMode::PCRelative => {
                self.near_call(builtin as isize, RelocInfoMode::NEAR_BUILTIN_ENTRY);
            }
            BuiltinCallJumpMode::Indirect => {
                self.call_operand(self.entry_from_builtin_as_operand(builtin));
            }
            BuiltinCallJumpMode::ForMksnapshot => {
                let code = self.isolate().builtins().code_handle(builtin);
                Assembler::call_code(self, code, RelocInfoMode::CODE_TARGET);
            }
        }
        self.switch_sandboxing_mode_after_call_if_needed(previous_mode);
    }

    pub unsafe fn tail_call_builtin(&self, builtin: Builtin) {
        // We cannot (currently) switch the sandboxing mode on tail calls.
        rt::dcheck!(MacroAssemblerBase::sandboxing_mode(self) == Builtins::SandboxingModeOf(builtin));
        match self.options().builtin_call_jump_mode {
            BuiltinCallJumpMode::Absolute => {
                self.jump_usize(self.builtin_entry(builtin), RelocInfoMode::OFF_HEAP_TARGET);
            }
            BuiltinCallJumpMode::PCRelative => {
                self.near_jmp(builtin as isize, RelocInfoMode::NEAR_BUILTIN_ENTRY);
            }
            BuiltinCallJumpMode::Indirect => {
                self.jump_operand(self.entry_from_builtin_as_operand(builtin));
            }
            BuiltinCallJumpMode::ForMksnapshot => {
                let code = self.isolate().builtins().code_handle(builtin);
                self.jmp_code(code, RelocInfoMode::CODE_TARGET);
            }
        }
    }

    pub unsafe fn tail_call_builtin_with_cc(&self, builtin: Builtin, cc: Condition) {
        // We cannot (currently) switch the sandboxing mode on tail calls.
        rt::dcheck!(MacroAssemblerBase::sandboxing_mode(self) == Builtins::SandboxingModeOf(builtin));
        match self.options().builtin_call_jump_mode {
            BuiltinCallJumpMode::Absolute => {
                self.jump_usize_with_cc(self.builtin_entry(builtin), RelocInfoMode::OFF_HEAP_TARGET, cc);
            }
            BuiltinCallJumpMode::PCRelative => {
                self.near_j(cc, builtin as isize, RelocInfoMode::NEAR_BUILTIN_ENTRY);
            }
            BuiltinCallJumpMode::Indirect => {
                self.jump_operand_with_cc(self.entry_from_builtin_as_operand(builtin), cc);
            }
            BuiltinCallJumpMode::ForMksnapshot => {
                let code = self.isolate().builtins().code_handle(builtin);
                self.j_code(cc, code, RelocInfoMode::CODE_TARGET);
            }
        }
    }

    /// Load the code entry point from the Code object.
    pub unsafe fn load_code_instruction_start(
        &self,
        destination: Register,
        code_object: Register,
        tag: CodeEntrypointTag,
    ) {
        Assembler::movq::<Register, Operand>(
            self,
            destination,
            field_operand(code_object, Code::INSTRUCTION_START_OFFSET as i32),
        );
        if tag != 0 {
            Assembler::movq::<Register, Immediate64>(self, SCRATCH_REGISTER, Immediate64::new(tag as isize));
            self.xorq_register::<Register>(destination, SCRATCH_REGISTER);
        }
    }

    pub unsafe fn call_code_object(&self, code_object: Register, tag: CodeEntrypointTag) {
        self.load_code_instruction_start(code_object, code_object, tag);
        Assembler::call_register(self, code_object);
    }

    pub unsafe fn jump_code_object(&self, code_object: Register, tag: CodeEntrypointTag, jump_mode: JumpMode) {
        // TODO(saelo): can we avoid using this for JavaScript functions
        // (JS_ENTRYPOINT_TAG) and instead use a variant that ensures that the caller
        // and callee agree on the signature (i.e. parameter count)?
        self.load_code_instruction_start(code_object, code_object, tag);
        match jump_mode {
            JumpMode::Jump => {
                self.jmp_register(code_object, false);
            }
            JumpMode::PushAndReturn => {
                self.pushq(code_object);
                self.ret();
            }
        }
    }

    /// Convenience functions to call/jmp to the code of a JSFunction object.
    /// TODO(42204201): These don't work properly with leaptiering as we need to
    /// validate the parameter count at runtime. Instead, we should replace them
    /// with call_js_dispatch_entry that generates a call to a given (compile-time
    /// constant) JSDispatchHandle.
    pub unsafe fn call_js_function(&self, function_object: Register, expected_parameter_count: u16) {
        self.movl::<Register, Operand>(
            R15,
            field_operand(function_object, offset_of!(JSFunction, dispatch_handle) as i32),
        );
        self.load_entrypoint_and_parameter_count_from_js_dispatch_table(RCX, RBX, R15);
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
            self.cmpl::<Register, Immediate>(RBX, Immediate::new(1));
            self.sbx_check(Condition::BelowEqual, AbortReason::JSSignatureMismatch);
        } else {
            self.cmpl::<Register, Immediate>(RBX, Immediate::new(expected_parameter_count as i32));
            self.sbx_check(Condition::Equal, AbortReason::JSSignatureMismatch);
        }
        Assembler::call_register(self, RCX);
    }

    pub unsafe fn call_js_dispatch_entry(&self, dispatch_handle: JSDispatchHandle, argument_count: u16) {
        self.movl::<Register, Immediate>(
            JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER,
            Immediate::with_rmode(*dispatch_handle.value_mut() as i32, RelocInfoMode::JS_DISPATCH_HANDLE),
        );
        self.load_entrypoint_from_js_dispatch_table_js_dispatch_handle(RCX, dispatch_handle);
        check_eq!(
            argument_count,
            self.isolate().js_dispatch_table().get_parameter_count(dispatch_handle),
            c"argument_count == isolate()->js_dispatch_table().GetParameterCount(dispatch_handle)"
        );
        Assembler::call_register(self, RCX);
    }

    pub unsafe fn jump_js_function(&self, function_object: Register, jump_mode: JumpMode) {
        check!(!true, c"!V8_ENABLE_SANDBOX_BOOL");
        // This implementation is not currently used because callers usually need
        // to load both entry point and parameter count and then do something with
        // the latter before the actual call.
        unreachable!()
    }

    pub unsafe fn call_wasm_code_pointer(&self, target: Register, signature_hash: usize, call_jump_mode: CallJumpMode) {
        self.move_external_reference(SCRATCH_REGISTER, ExternalReference::wasm_code_pointer_table());
        // Execute a left shift followed by right shift to achieve two things:
        // - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
        // - shift by `kLeftShift` to translate from index to offset into the table.
        self.shll_register(target, Immediate::new(NUM_CLEARED_HIGH_BITS));
        self.shrl_register(target, Immediate::new(NUM_CLEARED_HIGH_BITS - LEFT_SHIFT));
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
            Assembler::cmpq::<Operand, Immediate>(self, *signature_hash_op, Immediate::new(signature_hash as i32));
            self.sbx_check(Condition::Equal, AbortReason::WasmSignatureMismatch);
        } else {
            // Add `target` and `SCRATCH_REGISTER` early to free `SCRATCH_REGISTER`
            // again.
            self.addq::<Register, Register>(target, SCRATCH_REGISTER);
            rt::local!(signature_hash_op = Operand::construct(target, WasmCodePointerTable::OFFSET_OF_SIGNATURE_HASH));
            self.move_(SCRATCH_REGISTER, signature_hash as isize);
            Assembler::cmpq::<Register, Operand>(self, SCRATCH_REGISTER, *signature_hash_op);
            self.sbx_check(Condition::Equal, AbortReason::WasmSignatureMismatch);
            rt::local!(t = Operand::construct(target, 0));
            *target_op.m() = *t;
        }
        if matches!(call_jump_mode, CallJumpMode::TailCall) {
            self.jmp_operand(*target_op, false);
        } else {
            Assembler::call_operand(self, *target_op);
        }
    }
}

/// Execute a left shift followed by right shift to achieve two things:
/// - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
/// - shift by `kLeftShift` to translate from index to offset into the table.
pub const LEFT_SHIFT: i32 = 4;

pub const NUM_CLEARED_HIGH_BITS: i32 = 9;

impl MacroAssembler {
    pub unsafe fn call_wasm_code_pointer_no_signature_check(&self, target: Register) {
        self.move_external_reference(SCRATCH_REGISTER, ExternalReference::wasm_code_pointer_table());
        // Execute a left shift followed by right shift to achieve two things:
        // - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
        // - shift by `kLeftShift` to translate from index to offset into the table.
        self.shll_register(target, Immediate::new(CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_NUM_CLEARED_HIGH_BITS));
        self.shrl_register(
            target,
            Immediate::new(
                CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_NUM_CLEARED_HIGH_BITS
                    - CALL_WASM_CODE_POINTER_NO_SIGNATURE_CHECK_LEFT_SHIFT,
            ),
        );
        Assembler::call_operand(self, {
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
    pub unsafe fn load_wasm_code_pointer(&self, dst: Register, src: Operand) {
        const { assert!(size_of::<WasmCodePointer>() == 4) };
        self.movl::<Register, Operand>(dst, src);
    }

    pub unsafe fn pextrd_pre_sse41(&self, dst: Register, src: XMMRegister, imm8: u8) {
        if imm8 == 0 {
            self.movd::<Register, XMMRegister>(dst, src);
            return;
        }
        rt::dcheck!(1 == imm8);
        Assembler::movq_register_xmm_register(self, dst, src);
        self.shrq_register(dst, Immediate::new(32));
    }
}

pub unsafe fn pinsrd_pre_sse41_helper<Op: Copy>(
    masm: Ptr<MacroAssembler>,
    dst: XMMRegister,
    src: Op,
    imm8: u8,
    load_pc_offset: Ptr<u32>,
) where
    Assembler: Vmovd<XMMRegister, Op> + Movd<XMMRegister, Op>,
{
    masm.movd::<XMMRegister, Op>(SCRATCH_DOUBLE_REG, src);
    if !load_pc_offset.is_null() {
        *load_pc_offset.m() = masm.pc_offset() as u32;
    }
    if imm8 == 1 {
        masm.punpckldq(dst, SCRATCH_DOUBLE_REG);
    } else {
        // DCHECK_EQ(0, imm8);
        masm.movss_xmm_register(dst, SCRATCH_DOUBLE_REG);
    }
}

impl MacroAssembler {
    pub unsafe fn pinsrd_pre_sse41(&self, dst: XMMRegister, src: Register, imm8: u8, load_pc_offset: Ptr<u32>) {
        pinsrd_pre_sse41_helper(self.p(), dst, src, imm8, load_pc_offset);
    }

    pub unsafe fn pinsrd_pre_sse41_operand(&self, dst: XMMRegister, src: Operand, imm8: u8, load_pc_offset: Ptr<u32>) {
        pinsrd_pre_sse41_helper(self.p(), dst, src, imm8, load_pc_offset);
    }

    pub unsafe fn pinsrq(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        self.pinsr_helper_register(
            self.p().cast(),
            rt::MemberFn::new(Assembler::vpinsrq_plain as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrq_plain as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional_2::from_value(CpuFeature::SSE4_1),
        );
    }

    pub unsafe fn pinsrq_operand(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: Ptr<u32>,
    ) {
        self.pinsr_helper_operand(
            self.p().cast(),
            rt::MemberFn::new(Assembler::vpinsrq_plain_operand as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrq_plain_operand as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            optional_2::from_value(CpuFeature::SSE4_1),
        );
    }

    pub unsafe fn lzcntl(&self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntl(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsrl(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        self.move_(dst, 63); // 63^31 == 32
        self.bind(not_zero_src.p());
        self.xorl_register::<Immediate>(dst, Immediate::new(31)); // for x in [0..31], 31^x == 31 - x
    }

    pub unsafe fn lzcntl_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntl_operand(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsrl_operand(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        self.move_(dst, 63); // 63^31 == 32
        self.bind(not_zero_src.p());
        self.xorl_register::<Immediate>(dst, Immediate::new(31)); // for x in [0..31], 31^x == 31 - x
    }

    pub unsafe fn lzcntq(&self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntq(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsrq(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        self.move_(dst, 127); // 127^63 == 64
        self.bind(not_zero_src.p());
        self.xorl_register::<Immediate>(dst, Immediate::new(63)); // for x in [0..63], 63^x == 63 - x
    }

    pub unsafe fn lzcntq_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            Assembler::lzcntq_operand(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsrq_operand(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        self.move_(dst, 127); // 127^63 == 64
        self.bind(not_zero_src.p());
        self.xorl_register::<Immediate>(dst, Immediate::new(63)); // for x in [0..63], 63^x == 63 - x
    }

    pub unsafe fn tzcntq(&self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntq(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsfq(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        // Define the result of tzcnt(0) separately, because bsf(0) is undefined.
        self.move_(dst, 64);
        self.bind(not_zero_src.p());
    }

    pub unsafe fn tzcntq_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntq_operand(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsfq_operand(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        // Define the result of tzcnt(0) separately, because bsf(0) is undefined.
        self.move_(dst, 64);
        self.bind(not_zero_src.p());
    }

    pub unsafe fn tzcntl(&self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntl(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsfl(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        self.move_(dst, 32); // The result of tzcnt is 32 if src = 0.
        self.bind(not_zero_src.p());
    }

    pub unsafe fn tzcntl_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            Assembler::tzcntl_operand(self, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        self.bsfl_operand(dst, src);
        self.j(Condition::NOT_ZERO, not_zero_src.p(), LabelDistance::Near);
        self.move_(dst, 32); // The result of tzcnt is 32 if src = 0.
        self.bind(not_zero_src.p());
    }

    pub unsafe fn popcntl(&self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntl(self, dst, src);
            return;
        }
        unreachable!()
    }

    pub unsafe fn popcntl_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntl_operand(self, dst, src);
            return;
        }
        unreachable!()
    }

    pub unsafe fn popcntq(&self, dst: Register, src: Register) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntq(self, dst, src);
            return;
        }
        unreachable!()
    }

    pub unsafe fn popcntq_operand(&self, dst: Register, src: Operand) {
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            Assembler::popcntq_operand(self, dst, src);
            return;
        }
        unreachable!()
    }

    // ---------------------------------------------------------------------------
    // Exception handling

    /// Push a new stack handler and link it into stack handler chain.
    pub unsafe fn push_stack_handler(&self) {
        // Adjust this code if not the case.
        const { assert!(StackHandlerConstants::SIZE == 2 * SYSTEM_POINTER_SIZE) };
        const { assert!(StackHandlerConstants::NEXT_OFFSET == 0) };
        self.push_immediate(Immediate::new(0)); // Padding.
        // Link the current handler as the next handler.
        self.push_operand(self.as_mem_operand(IsolateFieldId::Handler));
        // Set this new handler as the current one.
        Assembler::movq::<Operand, Register>(self, self.as_mem_operand(IsolateFieldId::Handler), RSP);
    }

    /// Unlink the stack handler on top of the stack from the stack handler chain.
    pub unsafe fn pop_stack_handler(&self) {
        const { assert!(StackHandlerConstants::NEXT_OFFSET == 0) };
        self.pop_operand(self.as_mem_operand(IsolateFieldId::Handler));
        self.addq::<Register, Immediate>(RSP, Immediate::new(StackHandlerConstants::SIZE - SYSTEM_POINTER_SIZE));
    }

    pub unsafe fn ret(&self) { Assembler::ret(self, 0); }

    /// Return and drop arguments from stack, where the number of arguments
    /// may be bigger than 2^16 - 1.  Requires a scratch register.
    pub unsafe fn ret_with_bytes_dropped(&self, bytes_dropped: i32, scratch: Register) {
        if is_uint16(bytes_dropped) {
            Assembler::ret(self, bytes_dropped);
        } else {
            self.pop_return_address_to(scratch);
            self.addq::<Register, Immediate>(RSP, Immediate::new(bytes_dropped));
            // Push and ret (instead of jmp) to keep the RSB and the CET shadow stack
            // balanced.
            self.push_return_address_from(scratch);
            Assembler::ret(self, 0);
        }
    }

    /// Call incsspq with {number_of_words} only if the cpu supports it.
    /// NOTE: This shouldn't be embedded in optimized code, since the check
    /// for CPU support would be redundant (we could check at compiler time).
    pub unsafe fn incsspq_if_supported(&self, number_of_words: Register, scratch: Register) {
        // Optimized code can validate at runtime whether the cpu supports the
        // incsspq instruction, so it shouldn't use this method.
        check!(self.options().generating_embedded_builtin, c"options().generating_embedded_builtin");
        // DCHECK_NE(number_of_words, scratch);
        let mut not_supported = Label::new();
        let supports_cetss = ExternalReference::supports_cetss_address();
        let supports_cetss_operand = self.external_reference_as_operand_external_reference(supports_cetss, scratch);
        Assembler::cmpb_operand_operand_immediate(self, supports_cetss_operand, Immediate::new(0));
        self.j(Condition::Equal, not_supported.p(), LabelDistance::Near);
        self.incsspq(number_of_words);
        self.bind(not_supported.p());
    }

    pub unsafe fn compare_instance_type_with_unique_compressed_map(&self, map: Register, type_: InstanceType) {
        let expected = unique_map_of_instance_type(type_);
        check_5!(expected, c"expected");
        let expected_ptr = self.read_only_root_ptr(*expected.deref_mut());
        Assembler::cmp_tagged::<Register, Immediate>(self, map, Immediate::new(expected_ptr as i32));
    }

    /// Fast variant which is guaranteed to not actually load the instance type
    /// from the map.
    pub unsafe fn is_object_type_fast(&self, object: Register, type_: InstanceType, compressed_map_scratch: Register) {
        check_5!(unique_map_of_instance_type(type_), c"InstanceTypeChecker::UniqueMapOfInstanceType(type)");
        self.load_compressed_map(compressed_map_scratch, object);
        self.compare_instance_type_with_unique_compressed_map(compressed_map_scratch, type_);
    }

    /// Variant of the above, which only guarantees to set the correct
    /// equal/not_equal flag. Map might not be loaded.
    pub unsafe fn is_object_type(&self, heap_object: Register, type_: InstanceType, map: Register) {
        if unique_map_of_instance_type(type_).to_bool() {
            self.load_compressed_map(map, heap_object);
            self.compare_instance_type_with_unique_compressed_map(map, type_);
            return;
        }
        self.cmp_object_type(heap_object, type_, map);
    }

    /// Variant of the above, which compares against a type range rather than a
    /// single type (lower_limit and higher_limit are inclusive).
    ///
    /// Always use unsigned comparisons: below for a positive result.
    pub unsafe fn is_object_type_in_range(
        &self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        scratch: Register,
    ) {
        rt::dcheck!(lower_limit < higher_limit);
        let range = unique_map_range_of_instance_type_range(lower_limit, higher_limit);
        if range.to_bool_2() {
            self.load_compressed_map(scratch, heap_object);
            self.compare_range(scratch, range.arrow_mut_2().first, range.arrow_mut_2().second);
            return;
        }
        self.load_map(scratch, heap_object);
        self.cmp_instance_type_range(scratch, scratch, lower_limit, higher_limit);
    }

    /// Fast check if the object is a js receiver type. Assumes only primitive
    /// objects or js receivers are passed.
    pub unsafe fn jump_if_js_any_is_not_primitive(
        &self,
        heap_object: Register,
        scratch: Register,
        target: Ptr<Label>,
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
        self.load_compressed_map(scratch, heap_object);
        Assembler::cmp_tagged::<Register, Immediate>(
            self,
            scratch,
            Immediate::new(crate::static_roots::NonJsReceiverMapLimit as i32),
        );
        self.j(cc, target, distance);
    }

    /// Compare object type for heap object.
    /// Always use unsigned comparisons: above and below, not less and greater.
    /// Incoming register is heap_object and outgoing register is map.
    /// They may be the same register, and may be SCRATCH_REGISTER.
    pub unsafe fn cmp_object_type(&self, heap_object: Register, type_: InstanceType, map: Register) {
        self.load_map(map, heap_object);
        self.cmp_instance_type(map, type_);
    }

    /// Compare instance type for map.
    /// Always use unsigned comparisons: above and below, not less and greater.
    pub unsafe fn cmp_instance_type(&self, map: Register, type_: InstanceType) {
        self.cmpw(field_operand(map, offset_of!(Map, instance_type) as i32), Immediate::new(type_ as i32));
    }

    /// Compare instance type ranges for a map (low and high inclusive)
    /// Always use unsigned comparisons: below_equal for a positive result.
    pub unsafe fn cmp_instance_type_range(
        &self,
        map: Register,
        instance_type_out: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) {
        rt::dcheck!(lower_limit < higher_limit);
        self.movzxwl(instance_type_out, field_operand(map, offset_of!(Map, instance_type) as i32));
        self.compare_range(instance_type_out, lower_limit as u32, higher_limit as u32);
    }

    pub unsafe fn cmp_instance_type_range_tagged_register(
        &self,
        map: TaggedRegister,
        instance_type_out: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) {
        rt::dcheck!(lower_limit < higher_limit);
        self.movzxwl(instance_type_out, field_operand_tagged_register(map, offset_of!(Map, instance_type) as i32));
        self.compare_range(instance_type_out, lower_limit as u32, higher_limit as u32);
    }

    pub unsafe fn test_code_is_marked_for_deoptimization(&self, code: Register) {
        let byte_with_deopt_bit_offset: i32 = 0 * BYTE_SIZE;
        let byte_with_deopt_bit_offset_in_bits = byte_with_deopt_bit_offset * 8;
        const { assert!((Code::FLAGS_OFFSET_END as i32 + 1 - Code::FLAGS_OFFSET as i32) * BITS_PER_BYTE == 32) };
        self.testb_operand(
            field_operand(code, Code::FLAGS_OFFSET as i32 + byte_with_deopt_bit_offset),
            Immediate::new(1 << (Code::MARKED_FOR_DEOPTIMIZATION_BIT - byte_with_deopt_bit_offset_in_bits)),
        );
    }

    pub unsafe fn test_code_is_turbofanned(&self, code: Register) {
        self.testl::<Operand, Immediate>(
            field_operand(code, Code::FLAGS_OFFSET as i32),
            Immediate::new(1 << Code::IS_TURBOFANNED_BIT),
        );
    }

    pub unsafe fn cleared_value(&self) -> Immediate { Immediate::new(CLEARED_WEAK_VALUE.ptr() as i32) }

    pub unsafe fn canonicalize_nan_with_src(&self, dst: XMMRegister, src: XMMRegister) {
        // Subtracting 0.0 preserves all inputs except for signalling NaNs, which
        // become quiet NaNs. We use subsd rather than addsd because subsd preserves
        // -0.0 inputs: -0.0 + 0.0 = 0.0, but -0.0 - 0.0 = -0.0.
        self.xorpd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.subsd_with_args(dst, src, SCRATCH_DOUBLE_REG);
    }

    /// ---------------------------------------------------------------------------
    /// In-place weak references.
    pub unsafe fn load_weak_value(&self, in_out: Register, target_if_cleared: Ptr<Label>) {
        self.cmpl::<Register, Immediate>(in_out, Immediate::new(CLEARED_WEAK_HEAP_OBJECT_LOWER32 as i32));
        self.j(Condition::Equal, target_if_cleared, LabelDistance::Far);
        self.andq_register::<Immediate>(in_out, Immediate::new(!(WEAK_HEAP_OBJECT_MASK as i32)));
    }

    pub unsafe fn emit_increment_counter(&self, counter: Ptr<StatsCounter>, value: i32) {
        rt::dcheck!(value > 0);
        if V8_FLAGS.native_code_counters.to_value() && counter.enabled() {
            let counter_operand = self.external_reference_as_operand_external_reference(
                ExternalReference::create_stats_counter(counter),
                SCRATCH_REGISTER,
            );
            // This operation has to be exactly 32-bit wide in case the external
            // reference table redirects the counter to a uint32_t dummy_stats_counter
            // field.
            if value == 1 {
                self.incl::<Operand>(counter_operand);
            } else {
                self.addl::<Operand, Immediate>(counter_operand, Immediate::new(value));
            }
        }
    }

    pub unsafe fn emit_decrement_counter(&self, counter: Ptr<StatsCounter>, value: i32) {
        rt::dcheck!(value > 0);
        if V8_FLAGS.native_code_counters.to_value() && counter.enabled() {
            let counter_operand = self.external_reference_as_operand_external_reference(
                ExternalReference::create_stats_counter(counter),
                SCRATCH_REGISTER,
            );
            // This operation has to be exactly 32-bit wide in case the external
            // reference table redirects the counter to a uint32_t dummy_stats_counter
            // field.
            if value == 1 {
                self.decl::<Operand>(counter_operand);
            } else {
                self.subl::<Operand, Immediate>(counter_operand, Immediate::new(value));
            }
        }
    }

    /// Invoke the JavaScript function in the given register. Changes the
    /// current context to the context in the function before invoking.
    pub unsafe fn invoke_function(
        &self,
        function: Register,
        new_target: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
        argument_adaption_mode: ArgumentAdaptionMode,
    ) {
        // DCHECK_EQ(function, rdi);
        self.load_tagged_field(RSI, field_operand(function, offset_of!(JSFunction, context) as i32));
        self.invoke_function_code(RDI, new_target, actual_parameter_count, type_, argument_adaption_mode);
    }

    // ---------------------------------------------------------------------------
    // JavaScript invokes

    // The way we invoke JSFunctions differs depending on whether leaptiering is
    // enabled. As such, these functions exist in two variants. In the future,
    // leaptiering will be used on all platforms. At that point, the
    // non-leaptiering variants will disappear.

    /// Invoke the JavaScript function code by either calling or jumping.
    pub unsafe fn invoke_function_code(
        &self,
        function: Register,
        new_target: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
        argument_adaption_mode: ArgumentAdaptionMode,
    ) {
        // You can't call a function without a valid frame.
        rt::dcheck!(!matches!(type_, InvokeType::Call) || MacroAssemblerBase::has_frame(self));
        // DCHECK_EQ(function, rdi);
        // DCHECK_IMPLIES(new_target.is_valid(), new_target == rdx);
        let dispatch_handle = JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER;
        self.movl::<Register, Operand>(
            dispatch_handle,
            field_operand(function, offset_of!(JSFunction, dispatch_handle) as i32),
        );
        // On function call, call into the debugger if necessary.
        let mut debug_hook = Label::new();
        let mut continue_after_hook = Label::new();
        let debug_hook_active = ExternalReference::debug_hook_on_function_call_address(self.isolate());
        let debug_hook_active_operand =
            self.external_reference_as_operand_external_reference(debug_hook_active, SCRATCH_REGISTER);
        Assembler::cmpb_operand_operand_immediate(self, debug_hook_active_operand, Immediate::new(0));
        self.j(Condition::NotEqual, debug_hook.p(), LabelDistance::Far);
        self.bind(continue_after_hook.p());
        // Clear the new.target register if not given.
        if !new_target.is_valid() {
            self.load_root(RDX, RootIndex::UndefinedValue);
        }
        // We call indirectly through the code field in the function to
        // allow recompilation to take effect without changing any of the
        // call sites.
        let missing_argument_count = RBX;
        let mut missing_arguments = Label::new();
        let mut invoke = Label::new();
        let mut done = Label::new();
        if matches!(argument_adaption_mode, ArgumentAdaptionMode::Adapt) {
            self.load_entrypoint_and_parameter_count_from_js_dispatch_table(
                RCX,
                missing_argument_count,
                dispatch_handle,
            );
            // If overapplication or if the actual argument count is equal to the
            // formal parameter count, no need to push extra undefined values.
            self.subq_ps::<Register, Register>(missing_argument_count, actual_parameter_count);
            self.j(Condition::Greater, missing_arguments.p(), LabelDistance::Far);
        } else {
            self.load_entrypoint_from_js_dispatch_table(RCX, dispatch_handle);
        }
        self.bind(invoke.p());
        match type_ {
            InvokeType::Call => {
                Assembler::call_register(self, RCX);
                self.jmp(done.p(), LabelDistance::Far);
            }
            InvokeType::Jump => {
                // The tail jump does not return, so jumping to `done` here would be
                // unreachable dead code.
                self.jmp_register(RCX, false);
            }
        }
        // Deferred code for calls with fewer arguments than parameters.
        if matches!(argument_adaption_mode, ArgumentAdaptionMode::Adapt) {
            self.bind(missing_arguments.p());
            // This keeps rcx.
            self.push_missing_arguments(missing_argument_count, actual_parameter_count, type_);
            self.jmp(invoke.p(), LabelDistance::Far);
        }
        // Deferred debug hook.
        self.bind(debug_hook.p());
        self.call_debug_on_function_call(function, new_target, dispatch_handle, actual_parameter_count);
        self.jmp(continue_after_hook.p(), LabelDistance::Far);
        self.bind(done.p());
    }

    /// ---------------------------------------------------------------------------
    /// Stack limit utilities
    pub unsafe fn stack_limit_as_operand(&self, kind: StackLimitKind) -> Operand {
        rt::dcheck!(MacroAssemblerBase::root_array_available(self));
        let offset = if matches!(kind, StackLimitKind::RealStackLimit) {
            IsolateData::real_jslimit_offset()
        } else {
            IsolateData::jslimit_offset()
        } as isize;
        check!(is_int32(offset), c"is_int32(offset)");
        rt::local!(v = Operand::construct(ROOT_REGISTER, offset as i32));
        *v
    }

    pub unsafe fn stack_overflow_check(
        &self,
        num_args: Register,
        stack_overflow: Ptr<Label>,
        stack_overflow_distance: LabelDistance,
    ) {
        // DCHECK_NE(num_args, SCRATCH_REGISTER);
        // Check the stack for overflow. We are not trying to catch
        // interruptions (e.g. debug break and preemption) here, so the "real stack
        // limit" is checked.
        Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, RSP);
        // Make SCRATCH_REGISTER the space we have left. The stack might already be
        // overflowed here which will cause SCRATCH_REGISTER to become negative.
        self.subq_ps::<Register, Operand>(
            SCRATCH_REGISTER,
            self.stack_limit_as_operand(StackLimitKind::RealStackLimit),
        );
        // TODO(victorgomes): Use ia32 approach with leaq, since it requires less
        // instructions.
        self.sarq_register(SCRATCH_REGISTER, Immediate::new(SYSTEM_POINTER_SIZE_LOG2));
        // Check if the arguments will overflow the stack.
        Assembler::cmpq::<Register, Register>(self, SCRATCH_REGISTER, num_args);
        // Signed comparison.
        // TODO(victorgomes):  Save some bytes in the builtins that use stack checks
        // by jumping to a builtin that throws the exception.
        self.j(Condition::LessEqual, stack_overflow, stack_overflow_distance);
    }

    /// Helper functions for generating invokes.
    /// Moves the arguments (and the return address if this is a jump) down and
    /// adds {missing_argument_count} times undefined. Keeps rcx.
    pub unsafe fn push_missing_arguments(
        &self,
        missing_argument_count: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
    ) {
        let mut stack_overflow = Label::new();
        let mut done = Label::new();
        self.stack_overflow_check(missing_argument_count, stack_overflow.p(), LabelDistance::Far);
        // Underapplication. Move the arguments already in the stack, including the
        // receiver and the return address.
        let mut copy = Label::new();
        let mut check = Label::new();
        let src = R8;
        let dest = RSP;
        let num = R9;
        let current = R11;
        // DCHECK_EQ(actual_parameter_count, rax);
        // DCHECK(!are_aliased(missing_argument_count, rax, src, num, current, SCRATCH_REGISTER));
        Assembler::movq::<Register, Register>(self, src, RSP);
        self.leaq(SCRATCH_REGISTER, {
            rt::local!(
                v = Operand::construct_with_scale(missing_argument_count, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0)
            );
            *v
        });
        self.allocate_stack_space(SCRATCH_REGISTER);
        // Extra words are for the return address (if a jump).
        let extra_words: i32 = if matches!(type_, InvokeType::Call) { 0 } else { RETURN_ADDRESS_STACK_SLOT_COUNT };
        self.leaq(num, {
            rt::local!(v = Operand::construct(RAX, extra_words));
            *v
        }); // Number of words to copy.
        self.move_(current, 0);
        // Fall-through to the loop body because there are non-zero words to copy.
        self.bind(copy.p());
        Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(src, current, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
        Assembler::movq::<Operand, Register>(
            self,
            {
                rt::local!(v = Operand::construct_with_index(dest, current, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
        self.incq::<Register>(current);
        self.bind(check.p());
        Assembler::cmpq::<Register, Register>(self, current, num);
        self.j(Condition::Less, copy.p(), LabelDistance::Far);
        self.leaq(R8, {
            rt::local!(v = Operand::construct_with_index(RSP, num, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
        // Fill remaining expected arguments with undefined values.
        self.load_root(SCRATCH_REGISTER, RootIndex::UndefinedValue);
        let mut loop_ = Label::new();
        self.bind(loop_.p());
        self.decq(missing_argument_count);
        Assembler::movq::<Operand, Register>(
            self,
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        R8,
                        missing_argument_count,
                        ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                        0
                    )
                );
                *v
            },
            SCRATCH_REGISTER,
        );
        self.j(Condition::Greater, loop_.p(), LabelDistance::Near);
        self.jmp(done.p(), LabelDistance::Far);
        self.bind(stack_overflow.p());
        {
            let _frame = rt::scoped(FrameScope::new(
                self.p(),
                if self.has_frame() { StackFrame::NO_FRAME_TYPE } else { StackFrame::INTERNAL },
            ));
            self.call_runtime(FunctionId::ThrowStackOverflow);
            self.int3(); // This should be unreachable.
        }
        self.bind(done.p());
    }

    /// On function call, call into the debugger.
    pub unsafe fn call_debug_on_function_call(
        &self,
        fun: Register,
        new_target: Register,
        dispatch_handle: Register,
        actual_parameter_count: Register,
    ) {
        // Load receiver to pass it later to DebugOnFunctionCall hook.
        // Receiver is located on top of the stack if we have a frame (usually a
        // construct frame), or after the return address if we do not yet have a
        // frame.
        Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct(RSP, if self.has_frame() { 0 } else { SYSTEM_POINTER_SIZE }));
            *v
        });
        let _frame = rt::scoped(FrameScope::new(
            self.p(),
            if self.has_frame() { StackFrame::NO_FRAME_TYPE } else { StackFrame::INTERNAL },
        ));
        // We must not Smi-tag the dispatch handle, because its top bits are
        // meaningful; and we also don't need to, because its low bits are zero.
        const { assert!(JS_DISPATCH_HANDLE_SHIFT >= 1) };
        self.push_register(dispatch_handle);
        self.smi_tag(actual_parameter_count);
        self.push_register(actual_parameter_count);
        self.smi_untag(actual_parameter_count);
        if new_target.is_valid() {
            self.push_register(new_target);
        }
        self.push_register(fun);
        self.push_register(fun);
        self.push_register(SCRATCH_REGISTER);
        self.call_runtime(FunctionId::DebugOnFunctionCall);
        self.pop(fun);
        if new_target.is_valid() {
            self.pop(new_target);
        }
        self.pop(actual_parameter_count);
        self.smi_untag(actual_parameter_count);
        self.pop(dispatch_handle);
    }

    /// Generates function and stub prologue code.
    pub unsafe fn stub_prologue(&self, type_: StackFrameType) {
        self.pushq(RBP); // Caller's frame pointer.
        Assembler::movq::<Register, Register>(self, RBP, RSP);
        self.push_immediate(Immediate::new(StackFrame::type_to_marker(type_)));
    }

    pub unsafe fn prologue(&self) {
        self.pushq(RBP); // Caller's frame pointer.
        Assembler::movq::<Register, Register>(self, RBP, RSP);
        self.push_register(CONTEXT_REGISTER); // Callee's context.
        self.push_register(JS_FUNCTION_REGISTER); // Callee's JS function.
        self.push_register(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER); // Actual argument count.
    }

    /// Activation support.
    pub unsafe fn enter_frame(&self, type_: StackFrameType) {
        self.pushq(RBP);
        Assembler::movq::<Register, Register>(self, RBP, RSP);
        if !StackFrame::is_java_script(type_) {
            const { assert!(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET == -SYSTEM_POINTER_SIZE) };
            self.push_immediate(Immediate::new(StackFrame::type_to_marker(type_)));
        }
        if type_ == StackFrame::WASM {
            self.push_register(WASM_IMPLICIT_ARG_REGISTER);
        }
    }

    pub unsafe fn leave_frame(&self, type_: StackFrameType) {
        // TODO(v8:11429): Consider passing BASELINE instead, and checking for
        // IsJSFrame or similar. Could then unify with manual frame leaves in the
        // interpreter too.
        if FlagValues::DEBUG_CODE.to_value() && !StackFrame::is_java_script(type_) {
            let mut ok = Label::new();
            Assembler::cmpq::<Operand, Immediate>(
                self,
                {
                    rt::local!(v = Operand::construct(RBP, CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET));
                    *v
                },
                Immediate::new(StackFrame::type_to_marker(type_)),
            );
            self.j(Condition::Equal, ok.p(), LabelDistance::Near);
            self.abort(AbortReason::StackFrameTypesMustMatch);
            self.bind(ok.p());
        }
        Assembler::movq::<Register, Register>(self, RSP, RBP);
        self.popq(RBP);
    }

    /// Allocates an EXIT/BUILTIN_EXIT/API_CALLBACK_EXIT frame with given number
    /// of slots in non-GCed area.
    pub unsafe fn enter_exit_frame(&self, extra_slots: i32, frame_type: StackFrameType) {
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
        self.pushq(RBP);
        Assembler::movq::<Register, Register>(self, RBP, RSP);
        self.push_immediate(Immediate::new(StackFrame::type_to_marker(frame_type)));
        rt::dcheck!(-2 * SYSTEM_POINTER_SIZE == ExitFrameConstants::SP_OFFSET);
        self.push_immediate(Immediate::new(0)); // Saved entry sp, patched below.
        // DCHECK(!are_aliased(rbp, CONTEXT_REGISTER));
        Assembler::movq::<Operand, Register>(self, self.as_mem_operand(IsolateFieldId::CEntryFP), RBP);
        Assembler::movq::<Operand, Register>(self, self.as_mem_operand(IsolateFieldId::Context), CONTEXT_REGISTER);
        self.allocate_stack_space_i32(extra_slots.wrapping_mul(SYSTEM_POINTER_SIZE));
        self.align_stack_pointer();
        // Patch the saved entry sp.
        Assembler::movq::<Operand, Register>(
            self,
            {
                rt::local!(v = Operand::construct(RBP, ExitFrameConstants::SP_OFFSET));
                *v
            },
            RSP,
        );
    }

    pub unsafe fn leave_exit_frame(&self) {
        self.leave();
        // Restore the current context from top and clear it in debug mode.
        Assembler::movq::<Register, Operand>(self, RSI, self.as_mem_operand(IsolateFieldId::Context));
        // Clear the top frame.
        self.move_operand_isize(self.as_mem_operand(IsolateFieldId::CEntryFP), 0);
    }

    /// Load the native context slot with the current index.
    pub unsafe fn load_native_context_slot(&self, dst: Register, index: i32) {
        // Load native context.
        let tagged = TaggedRegister::new(dst);
        self.load_map_tagged_register(tagged, RSI);
        self.load_tagged_field_tagged_register(
            tagged,
            field_operand_tagged_register(
                tagged,
                offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
            ),
        );
        // Load value from native context.
        self.load_tagged_field(dst, field_operand_tagged_register(tagged, Context::offset_of_element_at(index)));
    }

    /// Falls through and sets scratch_and_result to 0 on failure, jumps to
    /// on_result on success.
    pub unsafe fn try_load_optimized_osr_code(
        &self,
        scratch_and_result: Register,
        min_opt_level: CodeKind,
        feedback_vector: Register,
        slot: FeedbackSlot,
        on_result: Ptr<Label>,
        distance: LabelDistance,
    ) {
        let mut fallthrough = Label::new();
        let mut on_mark_deopt = Label::new();
        self.load_tagged_field(
            scratch_and_result,
            field_operand(feedback_vector, FeedbackVector::offset_of_element_at(slot.to_int())),
        );
        self.load_weak_value(scratch_and_result, fallthrough.p());
        // Is it marked_for_deoptimization? If yes, clear the slot.
        // The entry references a CodeWrapper object. Unwrap it now.
        self.load_code_pointer_field(
            scratch_and_result,
            field_operand(scratch_and_result, offset_of!(CodeWrapper, code) as i32),
            SCRATCH_REGISTER,
        );
        self.test_code_is_marked_for_deoptimization(scratch_and_result);
        if matches!(min_opt_level, CodeKind::TURBOFAN_JS) {
            self.j(Condition::NOT_ZERO, on_mark_deopt.p(), LabelDistance::Near);
            self.test_code_is_turbofanned(scratch_and_result);
            self.j(Condition::NOT_ZERO, on_result, distance);
            self.jmp(fallthrough.p(), LabelDistance::Far);
        } else {
            rt::dcheck!(matches!(min_opt_level, CodeKind::MAGLEV));
            self.j(Condition::Equal, on_result, distance);
        }
        self.bind(on_mark_deopt.p());
        self.store_tagged_field(
            field_operand(feedback_vector, FeedbackVector::offset_of_element_at(slot.to_int())),
            self.cleared_value(),
        );
        self.bind(fallthrough.p());
        self.move_(scratch_and_result, 0);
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
    pub unsafe fn prepare_call_c_function(&self, num_arguments: i32) {
        let frame_alignment = OS::activation_frame_alignment();
        rt::dcheck!(frame_alignment != 0);
        rt::dcheck!(num_arguments >= 0);
        // Make stack end at alignment and allocate space for arguments and old rsp.
        Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, RSP);
        rt::dcheck!(is_power_of_two_i32(frame_alignment));
        let argument_slots_on_stack = Self::argument_stack_slots_for_c_function_call(num_arguments);
        self.allocate_stack_space_i32(argument_slots_on_stack.wrapping_add(1).wrapping_mul(SYSTEM_POINTER_SIZE));
        self.andq_register::<Immediate>(RSP, Immediate::new(frame_alignment.wrapping_neg()));
        Assembler::movq::<Operand, Register>(
            self,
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
        &self,
        function: ExternalReference,
        num_arguments: i32,
        set_isolate_data_slots: SetIsolateDataSlots,
        return_location: Ptr<Label>,
    ) -> i32 {
        // Note: The "CallCFunction" code comment will be generated by the other
        // call_c_function method called below.
        self.load_address(RAX, function);
        self.call_c_function_register(
            RAX,
            num_arguments,
            set_isolate_data_slots,
            return_location,
            CodeSandboxingMode::Unsandboxed,
        )
    }

    pub unsafe fn call_c_function_register(
        &self,
        function: Register,
        num_arguments: i32,
        set_isolate_data_slots: SetIsolateDataSlots,
        return_location: Ptr<Label>,
        target_sandboxing_mode: CodeSandboxingMode,
    ) -> i32 {
        // DCHECK_LE(num_arguments, kMaxCParameters);
        rt::dcheck!(MacroAssemblerBase::has_frame(self));
        // Check stack alignment.
        if FlagValues::DEBUG_CODE.to_value() {
            self.check_stack_alignment();
        }
        let previous_mode = self.switch_sandboxing_mode_before_call_if_needed(target_sandboxing_mode);
        // Save the frame pointer and PC so that the stack layout remains iterable,
        // even without an ExitFrame which normally exists between JS and C frames.
        let mut get_pc = Label::new();
        if matches!(set_isolate_data_slots, SetIsolateDataSlots::Yes) {
            // DCHECK(!are_aliased(SCRATCH_REGISTER, function));
            self.leaq(SCRATCH_REGISTER, Operand::new(get_pc.p(), 0));
            check!(self.root_array_available(), c"root_array_available()");
            Assembler::movq::<Operand, Register>(
                self,
                self.external_reference_as_operand(IsolateFieldId::FastCCallCallerPC),
                SCRATCH_REGISTER,
            );
            Assembler::movq::<Operand, Register>(
                self,
                self.external_reference_as_operand(IsolateFieldId::FastCCallCallerFP),
                RBP,
            );
        }
        Assembler::call_register(self, function);
        let call_pc_offset = self.pc_offset();
        self.bind(get_pc.p());
        if !return_location.is_null() {
            self.bind(return_location);
        }
        rt::dcheck!(OS::activation_frame_alignment() != 0);
        rt::dcheck!(num_arguments >= 0);
        let argument_slots_on_stack = Self::argument_stack_slots_for_c_function_call(num_arguments);
        // Restoring the stack pointer has to happen right after the call. The
        // deoptimizer may overwrite everything after restoring the SP.
        Assembler::movq::<Register, Operand>(self, RSP, {
            rt::local!(v = Operand::construct(RSP, argument_slots_on_stack.wrapping_mul(SYSTEM_POINTER_SIZE)));
            *v
        });
        if matches!(set_isolate_data_slots, SetIsolateDataSlots::Yes) {
            // We don't unset the PC; the FP is the source of truth.
            Assembler::movq::<Operand, Immediate>(
                self,
                self.external_reference_as_operand(IsolateFieldId::FastCCallCallerFP),
                Immediate::new(0),
            );
        }
        self.switch_sandboxing_mode_after_call_if_needed(previous_mode);
        call_pc_offset
    }

    pub unsafe fn memory_chunk_header_from_object(&self, object: Register, header: Register) {
        let alignment_mask: isize = 262143;
        // A move between registers costs nothing here: recent processors fuse it with
        // the instruction after it, or eliminate it when they rename registers.
        if header.ne(object.base) {
            Assembler::movq::<Register, Register>(self, header, object);
        }
        self.andq_register::<Immediate>(header, Immediate::new(!alignment_mask as i32));
    }

    pub unsafe fn check_page_flag(
        &self,
        object: Register,
        scratch: Register,
        mask: i32,
        cc: Condition,
        condition_met: Ptr<Label>,
        condition_met_distance: LabelDistance,
    ) {
        rt::dcheck!(matches!(cc, Condition::ZERO | Condition::NOT_ZERO));
        self.memory_chunk_header_from_object(object, scratch);
        if mask < 1 << BITS_PER_BYTE {
            self.testb_operand(
                {
                    rt::local!(v = Operand::construct(scratch, MemoryChunk::flags_offset() as i32));
                    *v
                },
                Immediate::new(mask as u8 as i32),
            );
        } else {
            self.testl::<Operand, Immediate>(
                {
                    rt::local!(v = Operand::construct(scratch, MemoryChunk::flags_offset() as i32));
                    *v
                },
                Immediate::new(mask),
            );
        }
        self.j(cc, condition_met, condition_met_distance);
    }

    pub unsafe fn jump_if_marking(&self, is_marking: Ptr<Label>, condition_met_distance: LabelDistance) {
        Assembler::cmpb_operand_operand_immediate(
            self,
            {
                rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::is_marking_flag_offset()));
                *v
            },
            Immediate::new(0),
        );
        self.j(Condition::NotEqual, is_marking, condition_met_distance);
    }

    pub unsafe fn jump_if_not_marking(&self, not_marking: Ptr<Label>, condition_met_distance: LabelDistance) {
        Assembler::cmpb_operand_operand_immediate(
            self,
            {
                rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::is_marking_flag_offset()));
                *v
            },
            Immediate::new(0),
        );
        self.j(Condition::Equal, not_marking, condition_met_distance);
    }

    pub unsafe fn pre_check_skipped_write_barrier(
        &self,
        object: Register,
        value: Register,
        scratch: Register,
        ok: Ptr<Label>,
    ) {
        // DCHECK(!are_aliased(object, scratch));
        // DCHECK(!are_aliased(value, scratch));
        // The most common case: Static write barrier elimination is allowed on the
        // last young allocation.
        self.leaq(scratch, {
            rt::local!(v = Operand::construct(object, -HEAP_OBJECT_TAG));
            *v
        });
        Assembler::cmpq::<Register, Operand>(self, scratch, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::last_young_allocation_offset()));
            *v
        });
        self.j(Condition::Equal, ok, LabelDistance::Far);
        self.jump_if_unsigned_less_than(value, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as i32, ok);
        let mut not_ok = Label::new();
        // Handle allocation folding, allow WB removal if:
        //   LAB start <= last_young_allocation < (object address+1) < LAB top
        // Note that object has tag bit set, so object == object address+1.

        // Check LAB start <= last_young_allocation.
        Assembler::movq::<Register, Operand>(self, scratch, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::last_young_allocation_offset()));
            *v
        });
        Assembler::cmpq::<Register, Operand>(self, scratch, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::new_allocation_info_start_offset()));
            *v
        });
        self.j(Condition::UNSIGNED_LESS_THAN, not_ok.p(), LabelDistance::Far);
        // Check last_young_allocation < (object address+1).
        Assembler::cmpq::<Register, Register>(self, scratch, object);
        self.j(Condition::UNSIGNED_GREATER_THAN_EQUAL, not_ok.p(), LabelDistance::Far);
        // Check (object address+1) < LAB top.
        Assembler::cmpq::<Register, Operand>(self, object, {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::new_allocation_info_top_offset()));
            *v
        });
        self.j(Condition::UNSIGNED_LESS_THAN, ok, LabelDistance::Far);
        // Slow path: Potentially check more cases in C++.
        self.bind(not_ok.p());
    }

    pub unsafe fn check_mark_bit(
        &self,
        object: Register,
        scratch0: Register,
        scratch1: Register,
        cc: Condition,
        condition_met: Ptr<Label>,
        condition_met_distance: LabelDistance,
    ) {
        rt::dcheck!(matches!(cc, Condition::CARRY | Condition::NOT_CARRY));
        rt::dcheck!(!are_aliased(object, scratch0, scratch1));
        // Computing cell.
        self.memory_chunk_header_from_object(object, scratch0);
        self.movl::<Register, Operand>(scratch0, {
            rt::local!(v = Operand::construct(scratch0, MemoryChunk::metadata_index_offset() as i32));
            *v
        });
        self.andl_register::<Immediate>(
            scratch0,
            Immediate::new(MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE_MASK as i32),
        );
        self.shll_register(scratch0, Immediate::new(SYSTEM_POINTER_SIZE_LOG2));
        self.load_address(scratch1, ExternalReference::memory_chunk_metadata_table_address());
        Assembler::movq::<Register, Operand>(self, scratch0, {
            rt::local!(v = Operand::construct_with_index(scratch1, scratch0, ScaleFactor::Times1, 0));
            *v
        });
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            self.push_register(object);
            Assembler::movq::<Register, Operand>(self, scratch1, {
                rt::local!(v = Operand::construct(scratch0, BasePage::area_start_offset() as i32));
                *v
            });
            self.memory_chunk_header_from_object(scratch1, scratch1);
            self.memory_chunk_header_from_object(object, object);
            Assembler::cmpq::<Register, Register>(self, object, scratch1);
            self.check(Condition::Equal, AbortReason::MetadataAreaStartDoesNotMatch);
            self.pop(object);
        }
        self.addq::<Register, Immediate>(scratch0, Immediate::new(MutablePage::marking_bitmap_offset() as i32));
        Assembler::movq::<Register, Register>(self, scratch1, object);
        self.andq_register::<Immediate>(
            scratch1,
            Immediate::new(MemoryChunk::get_alignment_mask_for_assembler() as i32),
        );
        // It's important not to fold the next two shifts.
        self.shrq_register(
            scratch1,
            Immediate::new(TAGGED_SIZE_LOG2.wrapping_add(MarkingBitmap::BITS_PER_CELL_LOG2 as i32)),
        );
        self.shlq_register(scratch1, Immediate::new(BITS_PER_BYTE_LOG2));
        self.addq::<Register, Register>(scratch0, scratch1);
        // Computing mask.
        Assembler::movq::<Register, Register>(self, scratch1, object);
        self.andq_register::<Immediate>(
            scratch1,
            Immediate::new(MemoryChunk::get_alignment_mask_for_assembler() as i32),
        );
        self.shrq_register(scratch1, Immediate::new(TAGGED_SIZE_LOG2));
        self.andq_register::<Immediate>(scratch1, Immediate::new(MarkingBitmap::BIT_INDEX_MASK as i32));
        self.btq(
            {
                rt::local!(v = Operand::construct(scratch0, 0));
                *v
            },
            scratch1,
        );
        self.j(cc, condition_met, condition_met_distance);
    }

    /// Compute the start of the generated instruction stream from the current PC.
    /// This is an alternative to embedding the {code_object} handle as a reference.
    pub unsafe fn compute_code_start_address(&self, dst: Register) {
        let mut current = Label::new();
        self.bind(current.p());
        let pc = self.pc_offset();
        // Load effective address to get the address of the current instruction.
        self.leaq(dst, Operand::new(current.p(), pc.wrapping_neg()));
    }

    pub unsafe fn assert_not_deoptimized(&self, scratch: Register) {
        let offset = InstructionStream::CODE_OFFSET as i32 - InstructionStream::HEADER_SIZE as i32;
        self.load_protected_pointer_field(scratch, {
            rt::local!(v = Operand::construct(JAVA_SCRIPT_CALL_CODE_START_REGISTER, offset));
            *v
        });
        self.test_code_is_marked_for_deoptimization(scratch);
    }

    pub unsafe fn call_for_deoptimization(
        &self,
        target: Builtin,
        p2: i32,
        exit: Ptr<Label>,
        kind: DeoptimizeKind,
        ret_: Ptr<Label>,
        p6: Ptr<Label>,
    ) {
        // Note: Assembler::call is used here on purpose to guarantee fixed-size
        // exits even on Atom CPUs; see MacroAssembler::Call for Atom-specific
        // performance tuning which emits a different instruction sequence.
        Assembler::call_operand(self, self.entry_from_builtin_as_operand(target));
        rt::dcheck!(
            Assembler::size_of_code_generated_since(self, exit)
                == if matches!(kind, DeoptimizeKind::Lazy | DeoptimizeKind::LazyAfterFastCall) {
                    *LAZY_DEOPT_EXIT_SIZE.p()
                } else {
                    *EAGER_DEOPT_EXIT_SIZE.p()
                }
        );
    }

    pub unsafe fn trap(&self) { self.int3(); }

    pub unsafe fn debug_break(&self) { self.int3(); }
}

/// Calls an API function. Allocates HandleScope, extracts returned value
/// from handle and propagates exceptions. Clobbers C argument registers
/// and C caller-saved registers. Restores context. On return removes
///   (*argc_operand + slots_to_drop_on_return) * SYSTEM_POINTER_SIZE
/// (GCed, includes the call JS arguments space and the additional space
/// allocated for the fast call).
pub unsafe fn call_api_function_and_return(
    masm: Ptr<MacroAssembler>,
    with_profiling: bool,
    function_address: Register,
    thunk_ref: ExternalReference,
    thunk_arg: Register,
    slots_to_drop_on_return: i32,
    argc_operand: Ptr<Operand>,
    return_value_operand: Operand,
    handle_interceptor_result: bool,
) {
    let mut propagate_exception = Label::new();
    let mut delete_allocated_handles = Label::new();
    let mut leave_exit_frame = Label::new();
    let isolate = masm.isolate();
    let next_mem_op = masm.external_reference_as_operand_external_reference(
        ExternalReference::handle_scope_next_address(isolate),
        NO_REG,
    );
    let limit_mem_op = masm.external_reference_as_operand_external_reference(
        ExternalReference::handle_scope_limit_address(isolate),
        NO_REG,
    );
    let level_mem_op = masm.external_reference_as_operand_external_reference(
        ExternalReference::handle_scope_level_address(isolate),
        NO_REG,
    );
    let return_value = RAX;
    let scratch = C_ARG_REGS.p()[3];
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
    Assembler::movq::<Register, Operand>(&*masm, prev_next_address_reg, next_mem_op);
    Assembler::movq::<Register, Operand>(&*masm, prev_limit_reg, limit_mem_op);
    masm.addl::<Operand, Immediate>(level_mem_op, Immediate::new(1));
    rt::dcheck!(matches!(MacroAssemblerBase::sandboxing_mode(&*masm), CodeSandboxingMode::Sandboxed));
    masm.exit_sandbox();
    let mut profiler_or_side_effects_check_enabled = Label::new();
    let mut done_api_call = Label::new();
    let mut done_reading_result = Label::new();
    if with_profiling {
        masm.record_comment(
            string_view::of(c"Check if profiler or side effects check is enabled"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_515_VALUE.p() }),
        );
        Assembler::cmpb_operand_operand_immediate(
            &*masm,
            masm.external_reference_as_operand(IsolateFieldId::ExecutionMode),
            Immediate::new(0),
        );
        masm.j(Condition::NOT_ZERO, profiler_or_side_effects_check_enabled.p(), LabelDistance::Far);
    }
    masm.record_comment(
        string_view::of(c"Call the api function directly."),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
    );
    Assembler::call_register(&*masm, function_address);
    masm.bind(done_api_call.p());
    if handle_interceptor_result {
        // Skip reading return value if the callback returned kInterceptedNo,
        // this would make the builtin return NOT_INTERCEPTED_SENTINEL value.
        // Size is important here, otherwise the C++ function could have returned
        // one- or two-byte value with junk in the upper part.
        masm.testb_register(return_value, return_value);
        masm.j(Condition::NOT_ZERO, done_reading_result.p(), LabelDistance::Far);
    }
    masm.record_comment(
        string_view::of(c"Load the value from ReturnValue"),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_435_VALUE.p() }),
    );
    Assembler::movq::<Register, Operand>(&*masm, return_value, return_value_operand);
    masm.bind(done_reading_result.p());
    masm.subl::<Operand, Immediate>(level_mem_op, Immediate::new(1));
    Assembler::movq::<Operand, Register>(&*masm, next_mem_op, prev_next_address_reg);
    Assembler::cmpq::<Register, Operand>(&*masm, prev_limit_reg, limit_mem_op);
    masm.j(Condition::NotEqual, delete_allocated_handles.p(), LabelDistance::Far);
    masm.record_comment(
        string_view::of(c"Leave the API exit frame."),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_12_VALUE.p() }),
    );
    masm.bind(leave_exit_frame.p());
    let argc_reg = prev_limit_reg;
    if !argc_operand.is_null() {
        Assembler::movq::<Register, Operand>(&*masm, argc_reg, *argc_operand);
    }
    masm.leave_exit_frame();
    masm.enter_sandbox();
    masm.compare_root(
        masm.external_reference_as_operand_external_reference(ExternalReference::exception_address(isolate), NO_REG),
        RootIndex::TheHoleValue,
    );
    masm.j(Condition::NotEqual, propagate_exception.p(), LabelDistance::Far);
    // This check doesn't make sense for sandbox testing since
    // Sandbox.getObjectAt(..) might legitimately return non-JSAny values
    // and this check just hinders debugging.
    if FlagValues::DEBUG_CODE.to_value() {
        let mut ok = Label::new();
        if handle_interceptor_result {
            masm.cmp(return_value, NOT_INTERCEPTED_SENTINEL as i32);
            masm.j(Condition::Equal, ok.p(), LabelDistance::Far);
        }
        masm.bind(ok.p());
    }
    if argc_operand.is_null() {
        rt::dcheck!(slots_to_drop_on_return != 0);
        // {slots_to_drop_on_return} is expected to account for argument padding.
        masm.ret_with_bytes_dropped(slots_to_drop_on_return.wrapping_mul(SYSTEM_POINTER_SIZE), scratch);
    } else {
        masm.pop_return_address_to(scratch);
        // {argc_operand} was loaded into {argc_reg} above.
        masm.leaq(RSP, {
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
        masm.push_return_address_from(scratch);
        Assembler::ret(&*masm, 0);
    }
    if with_profiling {
        // Call the api function via thunk wrapper.
        masm.bind(profiler_or_side_effects_check_enabled.p());
        // Additional parameter if provided.
        if thunk_arg.is_valid() {
            let thunk_arg_mem_op = masm.external_reference_as_operand(IsolateFieldId::ApiCallbackThunkArgument);
            Assembler::movq::<Operand, Register>(&*masm, thunk_arg_mem_op, thunk_arg);
        }
        masm.call_external_reference(thunk_ref);
        masm.jmp(done_api_call.p(), LabelDistance::Far);
    }
    masm.record_comment(
        string_view::of(c"An exception was thrown. Propagate it."),
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_719_VALUE.p() }),
    );
    masm.bind(propagate_exception.p());
    masm.tail_call_runtime(FunctionId::PropagateException);
    masm.bind(delete_allocated_handles.p());
    Assembler::movq::<Operand, Register>(&*masm, limit_mem_op, prev_limit_reg);
    // Save the return value in a callee-save register.
    let saved_result = prev_limit_reg;
    Assembler::movq::<Register, Register>(&*masm, saved_result, return_value);
    masm.load_address(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
    masm.call_external_reference(ExternalReference::delete_handle_scope_extensions());
    Assembler::movq::<Register, Register>(&*masm, return_value, saved_result);
    masm.jmp(leave_exit_frame.p(), LabelDistance::Far);
}
