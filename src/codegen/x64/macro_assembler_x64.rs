// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/macro-assembler-x64.cc, src/codegen/x64/macro-assembler-x64.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    Internals, SmiValuesAre32Bits, TagRange, kExternalPointerIndexShift, kExternalPointerPayloadMask,
    kExternalPointerShiftedTagMask, kExternalPointerTableEntrySize, kExternalPointerTagShift, kHeapObjectTag,
    kNullTrustedPointerHandle, kSandboxedPointerShift, kSmiShiftSize, kSmiTag, kSmiTagMask, kSmiTagSize, kSmiValueSize,
    kTrustedPointerHandleShift, kTrustedPointerTableEntrySize,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_pair_u32_u32};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_1c1a8, __Cr_source_location___impl_value_36083,
    __Cr_source_location___impl_value_4038d, __Cr_source_location___impl_value_7d985,
    __Cr_source_location___impl_value_d5cbf, source_location,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_InstanceType_Label_ptr_Distance;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::{CodeObjectRequiredTag, JSDispatchHandleAliasTag};
use crate::src::base::bit_field::{
    BitFieldUnion_9d51, BitField_ElementsKind_2_6_u8, BitField_i32_0_10, BitField_u32_0_3_u8, base_kShift_185f4,
    base_kShift_e82a8,
};
use crate::src::base::bits::{CountLeadingZeros64, CountTrailingZeros64, CountTrailingZeros_usize_64};
use crate::src::base::bounds::base_IsInRange_T_T_T_20_87e67;
use crate::src::base::build_config::kReturnAddressStackSlotCount;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_eb435};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, SlotDescriptor, builtin_call_jump_mode};
use crate::src::codegen::bailout_reason::{AbortReason, GetAbortReason, abort_reason};
use crate::src::codegen::cpu_features::{
    AVX, AVX2, AVX_VNNI, AVX_VNNI_INT8, BMI1, CpuFeatures, FMA3, INTEL_ATOM, LZCNT, POPCNT, SSE4_1,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{TrustedPointerWriteBarrierDescriptor, WriteBarrierDescriptor};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::macro_assembler::{
    ArgumentAdaptionMode, ComparisonMode, FrameScope, InvokeType, JumpMode, ReadOnlyCheck, SetIsolateDataSlots,
    SmiCheck, argument_adaption_mode, comparison_mode, invoke_type, jump_mode, read_only_check, set_isolate_data_slots,
    smi_check,
};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register::ShouldPadArguments;
use crate::src::codegen::reglist::kAllocatableDoubleRegisters;
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_Iterator_, RegListBase_ReverseIterator};
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfo_Mode};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssemblerBase, SharedMacroAssembler_MacroAssembler, kStackSavedSavedFPSize,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Immediate64, NegateCondition, Operand, ScaleFactor, UseApxSetzucc, UseAvx10_1,
    above_equal, below, below_equal, equal, greater, greater_equal, kUnsignedGreaterThanEqual, kUnsignedLessThan, less,
    less_equal, negative, not_carry, not_equal, not_zero, positive, times_1, times_8, times_half_system_pointer_size,
    times_system_pointer_size, zero,
};
use crate::src::codegen::x64::register_x64::{
    Register, TaggedRegister, XMMRegister, YMMRegister, kCArgRegs, kContextRegister, kJSFunctionRegister,
    kJavaScriptCallArgCountRegister, kJavaScriptCallCodeStartRegister, kJavaScriptCallDispatchHandleRegister,
    kJavaScriptCallNewTargetRegister, kJavaScriptCallTargetRegister, kPtrComprCageBaseRegister,
    kRegisterPassedArguments, kRootRegister, kScratchDoubleReg, kScratchRegister, kWasmImplicitArgRegister, no_reg,
    r11, r12, r15, r8, r9, rax, rbp, rbx, rcx, rdi, rdx, rsi, rsp,
};
use crate::src::codegen::x64::reglist_x64::kCallerSaved;
use crate::src::common::globals::{
    CallJumpMode, DeoptimizeKind, SaveFPRegsMode, StubCallMode, WasmCodePointer, argv_mode, call_jump_mode,
    kBitsPerByte, kBitsPerByteLog2, kBitsPerSystemPointer, kByteSize, kClearedWeakHeapObjectLower32,
    kContiguousReadOnlyReservationSize, kDoubleSize, kInt64Size, kJSDispatchHandleShift, kJSDispatchTableEntrySizeLog2,
    kNotInterceptedSentinel, kPCOnStackSize, kSystemPointerSize, kSystemPointerSizeLog2, kTaggedSize, kTaggedSizeLog2,
    kWeakHeapObjectMask, kZapValue, save_fp_regs_mode, stub_call_mode,
};
use crate::src::copies::base::bits::{
    CountLeadingZeros_u32_32, CountLeadingZeros_usize_64, CountPopulation_u32, CountPopulation_usize,
    CountTrailingZeros_u32_32,
};
use crate::src::copies::base::iterator::Reversed_RegListBase_Register;
use crate::src::copies::base::logging::{
    CmpEQImpl_XMMRegister_ref_XMMRegister_ref, CmpEQImpl_YMMRegister_ref_YMMRegister_ref,
};
use crate::src::copies::lib::tuple::{get_0_InstanceType_5f16, get_1_InstanceType_8340, get_2_InstanceType_c18b};
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants};
use crate::src::execution::frames::{StackFrame, StackFrame_Type, StackHandlerConstants};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_constants::MemoryChunkConstants;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::logging::counters::StatsCounter;
use crate::src::numbers::conversions::{
    DoubleToSmiInteger, kFP32MaxFP16Representable, kFP32MinFP16ZeroRepresentable, kFP32SubnormalThresholdOfFP16,
    kFP32WithoutSignMask,
};
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{InstanceType, UniqueMapOfInstanceType, UniqueMapRangeOfInstanceTypeRange};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::InterpreterData;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::runtime::runtime::{Runtime, Runtime_Function, Runtime_FunctionId};
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::code_sandboxing_mode::{CodeSandboxingMode, code_sandboxing_mode};
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::sandbox::trusted_pointer_tag::{
    ComputeUntaggingMaskForFastTrustedPointerTag, IsFastTrustedPointerTagRange, TrustedPointerTag,
    kAllTrustedPointerTags, kCodeTrustedPointerTag, kTrustedPointerTableTagShift,
};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::utils::{FeedbackSlot, is_int32, is_uint16_i32, is_uint32_isize};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTable;
use rt::offset_of;

impl StackArgumentsAccessor {
    // Satisfy cpplint check, but don't include platform-specific header. It is
    // included recursively via macro-assembler.h.

    pub unsafe fn GetArgumentOperand(this: *const Self, index: i32) -> Operand {
        // arg[0] = rsp + kPCOnStackSize;
        // arg[i] = arg[0] + i * kSystemPointerSize;
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rsp, kPCOnStackSize.wrapping_add(index.wrapping_mul(kSystemPointerSize)));
        *v_1
    }
}

impl MacroAssembler {
    // Control-flow integrity:

    /// Define a function entrypoint which will emit a landing pad instruction if
    /// required by the build config.
    pub unsafe fn CodeEntry(this: *mut Self) { Assembler::endbr64(this as *mut Assembler); }

    /// Define an exception handler.
    pub unsafe fn ExceptionHandler(this: *mut Self) {
        Self::CodeEntry(this);
        // Exception handlers are always invoked in sandboxed execution mode.
        Self::AssertInSandboxedExecutionMode(this);
        // In case we're currently assembling the code of an unsandboxed builtin
        // (e.g. RunMicrotasks), we now need to exit sandboxed execution mode.
        if MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase) == code_sandboxing_mode::kUnsandboxed
        {
            Self::ExitSandbox(this);
        }
    }

    /// Loads and stores the value of an external reference.
    /// Special case code for load and store to take advantage of
    /// load_rax/store_rax if possible/necessary.
    /// For other operations, just use:
    ///   Operand operand = ExternalReferenceAsOperand(extref);
    ///   operation(operand, ..);
    pub unsafe fn Load(this: *mut Self, destination: Register, source: ExternalReference) {
        if (*(this as *mut MacroAssemblerBase)).root_array_available_
            && (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access
        {
            let delta = MacroAssemblerBase::RootRegisterOffsetForExternalReference(
                MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                &raw const source,
            );
            if is_int32(delta) {
                Assembler::movq_Register_Operand(this as *mut Assembler, destination, {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, kRootRegister, delta as i32);
                    *v_1
                });
                return;
            }
        }
        // Safe code.
        if destination.base.op_eq(rax.base)
            && !(*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            Assembler::load_rax(this as *mut Assembler, source);
        } else {
            Assembler::movq_Register_Operand(
                this as *mut Assembler,
                destination,
                Self::ExternalReferenceAsOperand_ExternalReference(this, source, kScratchRegister),
            );
        }
    }

    pub unsafe fn Store(this: *mut Self, destination: ExternalReference, source: Register) {
        if (*(this as *mut MacroAssemblerBase)).root_array_available_
            && (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access
        {
            let delta = MacroAssemblerBase::RootRegisterOffsetForExternalReference(
                MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                &raw const destination,
            );
            if is_int32(delta) {
                Assembler::movq_Operand_Register(
                    this as *mut Assembler,
                    {
                        rt::local!(v_1, Operand);
                        Operand::ctor_Register_i32(v_1, kRootRegister, delta as i32);
                        *v_1
                    },
                    source,
                );
                return;
            }
        }
        // Safe code.
        if source.base.op_eq(rax.base)
            && !(*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            Assembler::store_rax(this as *mut Assembler, destination);
        } else {
            Assembler::movq_Operand_Register(
                this as *mut Assembler,
                Self::ExternalReferenceAsOperand_ExternalReference(this, destination, kScratchRegister),
                source,
            );
        }
    }

    pub unsafe fn LoadFromConstantsTable(this: *mut Self, destination: Register, constant_index: i32) {
        Self::LoadRoot(this, destination, root_index::kBuiltinsConstantsTable);
        Self::LoadTaggedField(
            this,
            destination,
            FieldOperand(
                destination,
                <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(constant_index),
            ),
        );
    }

    pub unsafe fn LoadRootRegisterOffset(this: *mut Self, destination: Register, offset: isize) {
        if offset == 0 {
            Self::Move_Register_Register(this, destination, kRootRegister);
        } else {
            Assembler::leaq_Register_Operand(this as *mut Assembler, destination, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, kRootRegister, offset as i32);
                *v_1
            });
        }
    }

    pub unsafe fn LoadRootRelative(this: *mut Self, destination: Register, offset: i32) {
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, kRootRegister, offset);
            *v_1
        });
    }

    pub unsafe fn StoreRootRelative(this: *mut Self, offset: i32, value: Register) {
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, kRootRegister, offset);
                *v_1
            },
            value,
        );
    }

    /// Loads the address of the external reference into the destination
    /// register.
    pub unsafe fn LoadAddress(this: *mut Self, destination: Register, source: ExternalReference) {
        if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
            if source.IsIsolateFieldId() {
                Assembler::leaq_Register_Operand(this as *mut Assembler, destination, {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(
                        v_1,
                        kRootRegister,
                        ExternalReference::offset_from_root_register(&raw const source),
                    );
                    *v_1
                });
                return;
            }
            if (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access {
                let delta = MacroAssemblerBase::RootRegisterOffsetForExternalReference(
                    MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                    &raw const source,
                );
                if is_int32(delta) {
                    Assembler::leaq_Register_Operand(this as *mut Assembler, destination, {
                        rt::local!(v_2, Operand);
                        Operand::ctor_Register_i32(v_2, kRootRegister, delta as i32);
                        *v_2
                    });
                    return;
                }
            } else if (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code {
                MacroAssemblerBase::IndirectLoadExternalReference(this as *mut MacroAssemblerBase, destination, source);
                return;
            }
        }
        Self::Move_Register_ExternalReference(this, destination, source);
    }

    /// Operand pointing to an external reference.
    /// May emit code to set up the scratch register. The operand is
    /// only guaranteed to be correct as long as the scratch register
    /// isn't changed.
    /// If the operand is used more than once, use a scratch register
    /// that is guaranteed not to be clobbered.
    pub unsafe fn ExternalReferenceAsOperand_ExternalReference(
        this: *mut Self,
        reference: ExternalReference,
        scratch: Register,
    ) -> Operand {
        if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
            if reference.IsIsolateFieldId() {
                return {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(
                        v_1,
                        kRootRegister,
                        ExternalReference::offset_from_root_register(&raw const reference),
                    );
                    *v_1
                };
            }
            if (*AssemblerBase::options(this as *const AssemblerBase)).enable_root_relative_access {
                let delta = MacroAssemblerBase::RootRegisterOffsetForExternalReference(
                    MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                    &raw const reference,
                );
                if is_int32(delta) {
                    return {
                        rt::local!(v_2, Operand);
                        Operand::ctor_Register_i32(v_2, kRootRegister, delta as i32);
                        *v_2
                    };
                }
            }
            if (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code {
                if MacroAssemblerBase::IsAddressableThroughRootRegister(
                    MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                    &raw const reference,
                ) {
                    // Some external references can be efficiently loaded as an offset from
                    // kRootRegister.
                    let offset = MacroAssemblerBase::RootRegisterOffsetForExternalReference(
                        MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                        &raw const reference,
                    );
                    rt::check!(is_int32(offset), V8_Fatal, c"is_int32(offset)");
                    return {
                        rt::local!(v_3, Operand);
                        Operand::ctor_Register_i32(v_3, kRootRegister, offset as i32);
                        *v_3
                    };
                } else {
                    // Otherwise, do a memory load from the external reference table.
                    Assembler::movq_Register_Operand(this as *mut Assembler, scratch, {
                        rt::local!(v_4, Operand);
                        Operand::ctor_Register_i32(
                            v_4,
                            kRootRegister,
                            MacroAssemblerBase::RootRegisterOffsetForExternalReferenceTableEntry(
                                MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                                &raw const reference,
                            ),
                        );
                        *v_4
                    });
                    return {
                        rt::local!(v_5, Operand);
                        Operand::ctor_Register_i32(v_5, scratch, 0);
                        *v_5
                    };
                }
            }
        }
        Self::Move_Register_ExternalReference(this, scratch, reference);
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, scratch, 0);
            *v_6
        }
    }

    /// Pushes the address of the external reference onto the stack.
    pub unsafe fn PushAddress(this: *mut Self, source: ExternalReference, scratch: Register) {
        Self::LoadAddress(this, scratch, source);
        Self::Push_Register(this, scratch);
    }

    /// Operations on roots in the root-array.
    pub unsafe fn RootAsOperand(this: *mut Self, index: RootIndex) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, kRootRegister, MacroAssemblerBase::RootRegisterOffsetForRootIndex(index));
        *v_1
    }

    pub unsafe fn LoadTaggedRoot(this: *mut Self, destination: Register, index: RootIndex) {
        if MacroAssemblerBase::CanBeImmediate(index) {
            Assembler::mov_tagged_Register_Immediate(
                this as *mut Assembler,
                destination,
                Immediate::new(MacroAssemblerBase::ReadOnlyRootPtr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, Self::RootAsOperand(this, index));
    }

    pub unsafe fn StoreTaggedRoot(this: *mut Self, destination: Operand, index: RootIndex) {
        if MacroAssemblerBase::CanBeImmediate(index) {
            Self::StoreTaggedField_Immediate(
                this,
                destination,
                Immediate::new(MacroAssemblerBase::ReadOnlyRootPtr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        Self::LoadTaggedRoot(this, kScratchRegister, index);
        Self::StoreTaggedField(this, destination, kScratchRegister);
    }

    pub unsafe fn LoadRoot(this: *mut Self, destination: Register, index: RootIndex) {
        if MacroAssemblerBase::CanBeImmediate(index) {
            Self::DecompressTagged(
                this,
                destination,
                MacroAssemblerBase::ReadOnlyRootPtr(this as *mut MacroAssemblerBase, index),
            );
            return;
        }
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, Self::RootAsOperand(this, index));
    }

    /// Operations on roots in the root-array.
    /// Load a root value where the index (or part of it) is variable.
    /// The variable_offset register is added to the fixed_offset value
    /// to get the index into the root-array.
    pub unsafe fn PushRoot(this: *mut Self, index: RootIndex) { Self::Push(this, Self::RootAsOperand(this, index)); }

    pub unsafe fn CompareRoot_Register(this: *mut Self, with: Register, index: RootIndex, mode: ComparisonMode) {
        if mode == comparison_mode::kFullPointer
            || !base_IsInRange_T_T_T_20_87e67(
                index,
                root_index::kFirstStrongOrReadOnlyRoot,
                root_index::kLastStrongOrReadOnlyRoot,
            )
        {
            // Some smi roots contain system pointer size values like stack limits.
            Assembler::cmpq_Register_Operand(this as *mut Assembler, with, Self::RootAsOperand(this, index));
            return;
        }
        Self::CompareTaggedRoot(this, with, index);
    }

    pub unsafe fn CompareTaggedRoot(this: *mut Self, with: Register, index: RootIndex) {
        if MacroAssemblerBase::CanBeImmediate(index) {
            Assembler::cmp_tagged_Register_Immediate(
                this as *mut Assembler,
                with,
                Immediate::new(MacroAssemblerBase::ReadOnlyRootPtr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        // Some smi roots contain system pointer size values like stack limits.
        Assembler::cmp_tagged_Register_Operand(this as *mut Assembler, with, Self::RootAsOperand(this, index));
    }

    pub unsafe fn CompareRoot(this: *mut Self, with: Operand, index: RootIndex) {
        if MacroAssemblerBase::CanBeImmediate(index) {
            Assembler::cmp_tagged_Operand_Immediate(
                this as *mut Assembler,
                with,
                Immediate::new(MacroAssemblerBase::ReadOnlyRootPtr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        if base_IsInRange_T_T_T_20_87e67(
            index,
            root_index::kFirstStrongOrReadOnlyRoot,
            root_index::kLastStrongOrReadOnlyRoot,
        ) {
            Assembler::mov_tagged_Register_Operand(
                this as *mut Assembler,
                kScratchRegister,
                Self::RootAsOperand(this, index),
            );
            Assembler::cmp_tagged_Operand_Register(this as *mut Assembler, with, kScratchRegister);
        } else {
            // Some smi roots contain system pointer size values like stack limits.
            Assembler::movq_Register_Operand(
                this as *mut Assembler,
                kScratchRegister,
                Self::RootAsOperand(this, index),
            );
            Assembler::cmpq_Operand_Register(this as *mut Assembler, with, kScratchRegister);
        }
    }

    pub unsafe fn LoadCompressedMap(this: *mut Self, destination: Register, object: Register) {
        Assembler::mov_tagged_Register_Operand(
            this as *mut Assembler,
            destination,
            FieldOperand(object, offset_of!(HeapObject, map_) as i32),
        );
    }

    pub unsafe fn LoadMap(this: *mut Self, destination: Register, object: Register) {
        Self::LoadTaggedField(this, destination, FieldOperand(object, offset_of!(HeapObject, map_) as i32));
    }

    pub unsafe fn LoadFeedbackCell(this: *mut Self, dst: Register, closure: Register) {
        Self::LoadTaggedField(this, dst, FieldOperand(closure, offset_of!(JSFunction, feedback_cell_) as i32));
    }

    pub unsafe fn LoadFeedbackVectorFromCell(
        this: *mut Self,
        dst: Register,
        feedback_cell: Register,
        scratch: Register,
        fbv_undef: *mut Label,
        distance: Label_Distance,
    ) {
        let mut done = Label::new();
        Self::LoadTaggedField(this, dst, FieldOperand(feedback_cell, offset_of!(FeedbackCell, value_) as i32));
        // Check if feedback vector is valid.
        Self::IsObjectType(this, dst, instance_types::FEEDBACK_VECTOR_TYPE, scratch);
        Assembler::j_Label_ptr(this as *mut Assembler, equal, &raw mut done, Label::kNear);
        // Not valid, load undefined.
        Self::LoadRoot(this, dst, root_index::kUndefinedValue);
        Assembler::jmp_Label_ptr(this as *mut Assembler, fbv_undef, distance);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    pub unsafe fn LoadFeedbackVector(
        this: *mut Self,
        dst: Register,
        closure: Register,
        fbv_undef: *mut Label,
        distance: Label_Distance,
    ) {
        Self::LoadFeedbackCell(this, dst, closure);
        Self::LoadFeedbackVectorFromCell(this, dst, dst, rcx, fbv_undef, distance);
    }

    pub unsafe fn LoadInterpreterDataBytecodeArray(this: *mut Self, destination: Register, interpreter_data: Register) {
        Self::LoadProtectedPointerField(
            this,
            destination,
            FieldOperand(interpreter_data, offset_of!(InterpreterData, bytecode_array_) as i32),
        );
    }

    pub unsafe fn LoadInterpreterDataInterpreterTrampoline(
        this: *mut Self,
        destination: Register,
        interpreter_data: Register,
    ) {
        Self::LoadProtectedPointerField(
            this,
            destination,
            FieldOperand(interpreter_data, offset_of!(InterpreterData, interpreter_trampoline_) as i32),
        );
    }

    // ---------------------------------------------------------------------------
    // Pointer compression support

    /// Loads a field containing any tagged value and decompresses it if necessary.
    pub unsafe fn LoadTaggedField(this: *mut Self, destination: Register, field_operand: Operand) {
        Self::DecompressTagged_Operand(this, destination, field_operand);
    }

    /// Loads a field containing any tagged value but does not decompress it when
    /// pointer compression is enabled.
    pub unsafe fn LoadTaggedField_TaggedRegister(
        this: *mut Self,
        mut destination: TaggedRegister,
        field_operand: Operand,
    ) {
        Self::LoadTaggedFieldWithoutDecompressing(this, TaggedRegister::reg(&raw mut destination), field_operand);
    }

    pub unsafe fn LoadTaggedFieldWithoutDecompressing(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::mov_tagged_Register_Operand(this as *mut Assembler, destination, field_operand);
    }

    /// Loads a field containing a Smi and decompresses it if pointer compression
    /// is enabled.
    pub unsafe fn LoadTaggedSignedField(this: *mut Self, destination: Register, field_operand: Operand) {
        Self::DecompressTaggedSigned(this, destination, field_operand);
    }

    /// Loads a field containing any tagged value, decompresses it if necessary and
    /// pushes the full pointer to the stack. When pointer compression is enabled,
    /// uses |scratch| to decompress the value.
    pub unsafe fn PushTaggedField(this: *mut Self, field_operand: Operand, scratch: Register) {
        Self::DecompressTagged_Operand(this, scratch, field_operand);
        Self::Push_Register(this, scratch);
    }

    /// Loads a field containing smi value and untags it.
    pub unsafe fn SmiUntagField(this: *mut Self, dst: Register, src: Operand) {
        Self::SmiUntag_Operand(this, dst, src);
    }

    pub unsafe fn SmiUntagFieldUnsigned(this: *mut Self, dst: Register, src: Operand) {
        Self::SmiUntagUnsigned_Operand(this, dst, src);
    }

    /// Compresses tagged value if necessary and stores it to given on-heap
    /// location.
    pub unsafe fn StoreTaggedField_Immediate(this: *mut Self, dst_field_operand: Operand, value: Immediate) {
        Assembler::movl_Operand_Immediate(this as *mut Assembler, dst_field_operand, value);
    }

    pub unsafe fn StoreTaggedField(this: *mut Self, dst_field_operand: Operand, value: Register) {
        Assembler::movl_Operand_Register(this as *mut Assembler, dst_field_operand, value);
    }

    pub unsafe fn StoreTaggedSignedField(this: *mut Self, dst_field_operand: Operand, value: Tagged_Smi) {
        if SmiValuesAre32Bits() {
            Self::Move_Register_Tagged_Smi(this, kScratchRegister, value);
            Assembler::movq_Operand_Register(this as *mut Assembler, dst_field_operand, kScratchRegister);
        } else {
            Self::StoreTaggedField_Immediate(this, dst_field_operand, Immediate::new_Tagged_Smi(value));
        }
    }

    pub unsafe fn AtomicStoreTaggedField(this: *mut Self, dst_field_operand: Operand, value: Register) {
        Assembler::movl_Register_Register(this as *mut Assembler, kScratchRegister, value);
        Assembler::xchgl_Register_Operand(this as *mut Assembler, kScratchRegister, dst_field_operand);
    }

    /// The following macros work even when pointer compression is not enabled.
    pub unsafe fn DecompressTaggedSigned(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movl_Register_Operand(this as *mut Assembler, destination, field_operand);
    }

    pub unsafe fn DecompressTagged_Operand(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movl_Register_Operand(this as *mut Assembler, destination, field_operand);
        Assembler::orq_Register_Register(this as *mut Assembler, destination, kPtrComprCageBaseRegister);
    }

    pub unsafe fn DecompressTagged_Register(this: *mut Self, destination: Register, source: Register) {
        Assembler::movl_Register_Register(this as *mut Assembler, destination, source);
        Assembler::orq_Register_Register(this as *mut Assembler, destination, kPtrComprCageBaseRegister);
    }

    pub unsafe fn DecompressTagged(this: *mut Self, destination: Register, immediate: u32) {
        Assembler::leaq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, kPtrComprCageBaseRegister, immediate as i32);
            *v_1
        });
    }

    pub unsafe fn DecompressProtected(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movl_Register_Operand(this as *mut Assembler, destination, field_operand);
        Assembler::orq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, kRootRegister, IsolateData::trusted_cage_base_offset());
            *v_1
        });
    }

    /// Notify the garbage collector that we wrote a pointer into an object.
    /// |object| is the object being stored into, |value| is the object being
    /// stored.  value and scratch registers are clobbered by the operation.
    /// The offset is the offset from the start of the object, not the offset from
    /// the tagged HeapObject pointer.  For use with FieldOperand(reg, off).
    pub unsafe fn RecordWriteField(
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
        // First, check if a write barrier is even needed. The tests below
        // catch stores of Smis and read-only objects.
        let mut done = Label::new();
        if ro_check == read_only_check::kInline {
            Self::MaybeJumpIfReadOnlyOrSmallSmi(this, value, &raw mut done);
        }
        // Skip barrier if writing a smi.
        if smi_check == smi_check::kInline {
            Self::JumpIfSmi(this, value, &raw mut done, Label::kFar);
        }
        // Although the object register is tagged, the offset is relative to the start
        // of the object, so the offset must be a multiple of kTaggedSize.
        Assembler::leaq_Register_Operand(this as *mut Assembler, slot_address, FieldOperand(object, offset));
        if FlagValues::slow_debug_code.to_bool() {
            let mut ok = Label::new();
            Assembler::testb_Register_Immediate(this as *mut Assembler, slot_address, Immediate::new(kTaggedSize - 1));
            Assembler::j_Label_ptr(this as *mut Assembler, zero, &raw mut ok, Label::kNear);
            Assembler::int3(this as *mut Assembler);
            Assembler::bind(this as *mut Assembler, &raw mut ok);
        }
        Self::RecordWrite(this, object, slot_address, value, save_fp, smi_check::kOmit, read_only_check::kOmit, slot);
        Assembler::bind(this as *mut Assembler, &raw mut done);
        // Clobber clobbered input registers when running with the debug-code flag
        // turned on to provoke errors.
        if FlagValues::slow_debug_code.to_bool() {
            Self::Move_Register_usize_Mode(this, value, kZapValue, RelocInfo::NO_INFO);
            Self::Move_Register_usize_Mode(this, slot_address, kZapValue, RelocInfo::NO_INFO);
        }
    }

    // ---------------------------------------------------------------------------
    // V8 Sandbox support

    /// Enter/exit sandboxed execution mode for the current thread.
    ///
    /// When in sandboxed mode, and if hardware sandboxing support is active,
    /// out-of-sandbox memory cannot be written to (but can be read from). See
    /// SandboxHardwareSupport for more details.
    pub unsafe fn EnterSandbox(this: *mut Self) {}

    pub unsafe fn ExitSandbox(this: *mut Self) {}

    pub unsafe fn AssertInSandboxedExecutionMode(this: *mut Self) {}

    /// Helper functions for temporarily switching sandboxed execution mode if the
    /// current code runs in the a different sandboxing mode than the call target.
    ///
    /// These are mostly useful inside shared routines that are used for both
    /// sandboxed- and unsandboxed code. Examples include CallBuiltin and
    /// CallCFunction which may both need to temporarily switch out of sandboxed
    /// execution mode.
    /// SwitchSandboxingModeBeforeCallIfNeeded will return the old sandboxing mode
    /// which must then be passed into SwitchSandboxingModeAfterCallIfNeeded.
    /// These function will also change the global sandboxing_mode(). As such,
    /// there must not be any control-flow transfers in between the two function
    /// calls.
    ///
    /// TODO(428152530): In the future, we might want to replace this mechanism
    /// and instead use dedicated trampolines that perform the mode switching.
    pub unsafe fn SwitchSandboxingModeTo(this: *mut Self, mode: CodeSandboxingMode) {
        match mode {
            code_sandboxing_mode::kSandboxed => {
                Self::EnterSandbox(this);
            }
            code_sandboxing_mode::kUnsandboxed => {
                Self::ExitSandbox(this);
            }
            _ => {}
        }
    }

    pub unsafe fn SwitchSandboxingModeBeforeCallIfNeeded(
        this: *mut Self,
        target_sandboxing_mode: CodeSandboxingMode,
    ) -> CodeSandboxingMode {
        let previous_sandboxing_mode = MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase);
        if MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase) != target_sandboxing_mode {
            Self::SwitchSandboxingModeTo(this, target_sandboxing_mode);
            (*(this as *mut MacroAssemblerBase)).sandboxing_mode_ = target_sandboxing_mode;
        }
        previous_sandboxing_mode
    }

    pub unsafe fn SwitchSandboxingModeAfterCallIfNeeded(this: *mut Self, previous_sandboxing_mode: CodeSandboxingMode) {
        if MacroAssemblerBase::sandboxing_mode(this as *const MacroAssemblerBase) != previous_sandboxing_mode {
            Self::SwitchSandboxingModeTo(this, previous_sandboxing_mode);
            (*(this as *mut MacroAssemblerBase)).sandboxing_mode_ = previous_sandboxing_mode;
        }
    }

    /// Transform a SandboxedPointer from/to its encoded form, which is used when
    /// the pointer is stored on the heap and ensures that the pointer will always
    /// point into the sandbox.
    pub unsafe fn EncodeSandboxedPointer(this: *mut Self, value: Register) {
        Assembler::subq_Register_Register(this as *mut Assembler, value, kPtrComprCageBaseRegister);
        Assembler::shlq_Register(this as *mut Assembler, value, Immediate::new(kSandboxedPointerShift as i32));
    }

    pub unsafe fn DecodeSandboxedPointer(this: *mut Self, value: Register) {
        Assembler::shrq_Register(this as *mut Assembler, value, Immediate::new(kSandboxedPointerShift as i32));
        Assembler::addq_Register_Register(this as *mut Assembler, value, kPtrComprCageBaseRegister);
    }

    /// Load and decode a SandboxedPointer from the heap.
    pub unsafe fn LoadSandboxedPointerField(this: *mut Self, destination: Register, field_operand: Operand) {
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, field_operand);
        Self::DecodeSandboxedPointer(this, destination);
    }

    /// Encode and store a SandboxedPointer to the heap.
    pub unsafe fn StoreSandboxedPointerField(this: *mut Self, dst_field_operand: Operand, value: Register) {
        Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, value);
        Self::EncodeSandboxedPointer(this, kScratchRegister);
        Assembler::movq_Operand_Register(this as *mut Assembler, dst_field_operand, kScratchRegister);
    }

    /// Loads a field containing off-heap pointer and does necessary decoding
    /// if pointer compression is enabled.
    pub unsafe fn LoadExternalPointerField(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        tag_range: TagRange,
        scratch: Register,
        isolateRootLocation: MacroAssembler_IsolateRootLocation,
    ) {
        if isolateRootLocation == macro_assembler_isolate_root_location::kInRootRegister {
            // TODO(saelo): consider using an ExternalReference here.
            Assembler::movq_Register_Operand(this as *mut Assembler, scratch, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(
                    v_1,
                    kRootRegister,
                    IsolateData::external_pointer_table_offset()
                        .wrapping_add(Internals::kExternalEntityTableBasePointerOffset),
                );
                *v_1
            });
        } else {
            Assembler::movq_Register_Operand(this as *mut Assembler, scratch, {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(
                    v_2,
                    scratch,
                    IsolateData::external_pointer_table_offset()
                        .wrapping_add(Internals::kExternalEntityTableBasePointerOffset),
                );
                *v_2
            });
        }
        Assembler::movl_Register_Operand(this as *mut Assembler, destination, field_operand);
        Assembler::shrq_Register(
            this as *mut Assembler,
            destination,
            Immediate::new(kExternalPointerIndexShift as i32),
        );
        const { assert!(kExternalPointerTableEntrySize == 8) };
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, scratch, destination, times_8, 0);
            *v_3
        });
        // We don't expect to see empty fields here. If this is ever needed, consider
        // using an dedicated empty value entry for those tags instead (i.e. an entry
        // with the right tag and nullptr payload).
        // Although interceptor callbacks can be empty in general, once we decide
        // to generate a code loading a callback value it's guaranteed that the
        // external pointer handle is not empty.
        if tag_range.Size() == 1 {
            // The common and simple case: we expect exactly one tag.
            Assembler::movq_Register_Register(this as *mut Assembler, scratch, destination);
            Assembler::shrq_Register(this as *mut Assembler, scratch, Immediate::new(kExternalPointerTagShift as i32));
            Assembler::andl_Register_Immediate(
                this as *mut Assembler,
                scratch,
                Immediate::new(kExternalPointerShiftedTagMask as i32),
            );
            Assembler::cmpl_Register_Immediate(this as *mut Assembler, scratch, Immediate::new(tag_range.first as i32));
            Self::SbxCheck(this, equal, abort_reason::kExternalPointerTagMismatch);
            Assembler::movq_Register_Immediate64(
                this as *mut Assembler,
                scratch,
                Immediate64::new(kExternalPointerPayloadMask as isize),
            );
            Assembler::andq_Register_Register(this as *mut Assembler, destination, scratch);
        } else {
            // Not currently supported. Implement once needed.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }

    /// Load a trusted pointer field.
    /// When the sandbox is enabled, these are indirect pointers using the trusted
    /// pointer table. Otherwise they are regular tagged fields.
    pub unsafe fn LoadTrustedPointerField(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        tag_range: TagRange,
        scratch: Register,
    ) {
        let handle = scratch;
        Assembler::movl_Register_Operand(this as *mut Assembler, handle, field_operand);
        Self::ResolveTrustedPointerHandle(this, destination, handle, tag_range);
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
    pub unsafe fn LoadTrustedUnknownPointerField(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        scratch: Register,
        cases: *const initializer_list<tuple_InstanceType_Label_ptr_Distance>,
        mut is_unavailable: *mut Label,
    ) {
        let mut zero_and_fallthrough = Label::new();
        let mut done = Label::new();
        // The label is_unavailable will be used if the field is null (with enabled
        // sandbox) or a Smi (with disabled sandbox). In these two cases, if the
        // label is a nullptr, then we zero the destination register and fall through.
        if is_unavailable.is_null() {
            is_unavailable = &raw mut zero_and_fallthrough;
        }
        let handle = scratch;
        Assembler::movl_Register_Operand(this as *mut Assembler, handle, field_operand);
        const { assert!(kNullTrustedPointerHandle == 0) };
        Assembler::testl_Register_Register(this as *mut Assembler, handle, handle);
        Assembler::j_Label_ptr(this as *mut Assembler, zero, is_unavailable, Label::kNear);
        Self::ResolveTrustedPointerHandle(this, destination, handle, kAllTrustedPointerTags);
        Self::LoadCompressedMap(this, scratch, destination);
        for at_1 in rt::each((*cases).begin(), (*cases).end()) {
            let parts = at_1;
            let type_ = get_0_InstanceType_5f16(parts);
            let label = get_1_InstanceType_8340(parts);
            let distance = get_2_InstanceType_c18b(parts);
            Self::CompareInstanceTypeWithUniqueCompressedMap(this, scratch, *type_);
            Assembler::j_Label_ptr(this as *mut Assembler, equal, *label, *distance);
        }
        Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut done, Label::kNear);
        Assembler::bind(this as *mut Assembler, &raw mut zero_and_fallthrough);
        Assembler::xorq_Register_Register(this as *mut Assembler, destination, destination);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    /// Store a trusted pointer field.
    pub unsafe fn StoreTrustedPointerField(this: *mut Self, dst_field_operand: Operand, value: Register) {
        Assembler::movl_Register_Operand(
            this as *mut Assembler,
            kScratchRegister,
            FieldOperand(value, offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32),
        );
        Assembler::movl_Operand_Register(this as *mut Assembler, dst_field_operand, kScratchRegister);
    }

    /// Retrieve the heap object referenced by the given trusted pointer handle.
    pub unsafe fn ResolveTrustedPointerHandle(
        this: *mut Self,
        destination: Register,
        handle: Register,
        tag_range: TagRange,
    ) {
        Assembler::shrl_Register(this as *mut Assembler, handle, Immediate::new(kTrustedPointerHandleShift as i32));
        const { assert!(kTrustedPointerTableEntrySize == 8) };
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, kRootRegister, IsolateData::trusted_pointer_table_offset());
            *v_1
        });
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, destination, handle, times_8, 0);
            *v_2
        });
        if IsFastTrustedPointerTagRange(tag_range) {
            let mask = ComputeUntaggingMaskForFastTrustedPointerTag(tag_range);
            Assembler::movq_Register_Immediate64(
                this as *mut Assembler,
                kScratchRegister,
                Immediate64::new(mask as isize),
            );
            Assembler::andq_Register_Register(this as *mut Assembler, destination, kScratchRegister);
        } else {
            let scratch = kScratchRegister;
            Assembler::movq_Register_Register(this as *mut Assembler, scratch, destination);
            Assembler::shrq_Register(
                this as *mut Assembler,
                scratch,
                Immediate::new(kTrustedPointerTableTagShift as i32),
            );
            let mut done = Label::new();
            if tag_range.Size() == 1 {
                Assembler::cmpl_Register_Immediate(
                    this as *mut Assembler,
                    scratch,
                    Immediate::new(tag_range.first as i32),
                );
                Assembler::j_Label_ptr(this as *mut Assembler, equal, &raw mut done, Label::kNear);
            } else {
                Assembler::subl_Register_Immediate(
                    this as *mut Assembler,
                    scratch,
                    Immediate::new(tag_range.first as i32),
                );
                Assembler::cmpl_Register_Immediate(
                    this as *mut Assembler,
                    scratch,
                    Immediate::new((tag_range.last as i32).wrapping_sub(tag_range.first as i32)),
                );
                Assembler::j_Label_ptr(this as *mut Assembler, below_equal, &raw mut done, Label::kNear);
            }
            Assembler::xorq_Register_Register(this as *mut Assembler, destination, destination);
            Assembler::bind(this as *mut Assembler, &raw mut done);
            let kUntagShift = (kBitsPerSystemPointer as usize - (kTrustedPointerTableTagShift - 1)) as i32;
            Assembler::shlq_Register(this as *mut Assembler, destination, Immediate::new(kUntagShift));
            Assembler::shrq_Register(this as *mut Assembler, destination, Immediate::new(kUntagShift));
        }
    }

    pub unsafe fn LoadEntrypointFromJSDispatchTable(this: *mut Self, destination: Register, dispatch_handle: Register) {
        rt::check!(
            MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase),
            V8_Fatal,
            c"root_array_available()"
        );
        Assembler::movq_Register_Operand(
            this as *mut Assembler,
            kScratchRegister,
            Self::ExternalReferenceAsOperand(this, isolate_field_id::kJSDispatchTable),
        );
        Assembler::movq_Register_Register(this as *mut Assembler, destination, dispatch_handle);
        Assembler::shrl_Register(this as *mut Assembler, destination, Immediate::new(kJSDispatchHandleShift as i32));
        Assembler::shll_Register(this as *mut Assembler, destination, Immediate::new(kJSDispatchTableEntrySizeLog2));
        Assembler::movq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_1,
                kScratchRegister,
                destination,
                times_1,
                JSDispatchEntry::kEntrypointOffset as i32,
            );
            *v_1
        });
    }

    pub unsafe fn LoadParameterCountFromJSDispatchTable(
        this: *mut Self,
        destination: Register,
        dispatch_handle: Register,
    ) {
        rt::check!(
            MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase),
            V8_Fatal,
            c"root_array_available()"
        );
        Assembler::movq_Register_Operand(
            this as *mut Assembler,
            kScratchRegister,
            Self::ExternalReferenceAsOperand(this, isolate_field_id::kJSDispatchTable),
        );
        Assembler::movq_Register_Register(this as *mut Assembler, destination, dispatch_handle);
        Assembler::shrl_Register(this as *mut Assembler, destination, Immediate::new(kJSDispatchHandleShift as i32));
        Assembler::shll_Register(this as *mut Assembler, destination, Immediate::new(kJSDispatchTableEntrySizeLog2));
        const { assert!(JSDispatchEntry::kParameterCountMask == 0xffff) };
        Assembler::movzxwq_Register_Operand(this as *mut Assembler, destination, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_1,
                kScratchRegister,
                destination,
                times_1,
                JSDispatchEntry::kParameterCountOffset as i32,
            );
            *v_1
        });
    }

    pub unsafe fn LoadEntrypointAndParameterCountFromJSDispatchTable(
        this: *mut Self,
        entrypoint: Register,
        parameter_count: Register,
        dispatch_handle: Register,
    ) {
        rt::check!(
            MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase),
            V8_Fatal,
            c"root_array_available()"
        );
        Assembler::movq_Register_Operand(
            this as *mut Assembler,
            kScratchRegister,
            Self::ExternalReferenceAsOperand(this, isolate_field_id::kJSDispatchTable),
        );
        let offset = parameter_count;
        Assembler::movq_Register_Register(this as *mut Assembler, offset, dispatch_handle);
        Assembler::shrl_Register(this as *mut Assembler, offset, Immediate::new(kJSDispatchHandleShift as i32));
        Assembler::shll_Register(this as *mut Assembler, offset, Immediate::new(kJSDispatchTableEntrySizeLog2));
        Assembler::movq_Register_Operand(this as *mut Assembler, entrypoint, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_1,
                kScratchRegister,
                offset,
                times_1,
                JSDispatchEntry::kEntrypointOffset as i32,
            );
            *v_1
        });
        const { assert!(JSDispatchEntry::kParameterCountMask == 0xffff) };
        Assembler::movzxwq_Register_Operand(this as *mut Assembler, parameter_count, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_2,
                kScratchRegister,
                offset,
                times_1,
                JSDispatchEntry::kParameterCountOffset as i32,
            );
            *v_2
        });
    }

    pub unsafe fn PushDispatchHandle(this: *mut Self, dispatch_handle: Register, scratch: Register) {
        Assembler::andl_Register_Immediate(
            this as *mut Assembler,
            dispatch_handle,
            Immediate::new(!((1 << kJSDispatchHandleShift) - 1)),
        );
        Self::LoadParameterCountFromJSDispatchTable(this, scratch, dispatch_handle);
        Assembler::shlq_Register(this as *mut Assembler, scratch, Immediate::new(32));
        Assembler::orq_Register_Register(this as *mut Assembler, dispatch_handle, scratch);
        Self::Push_Register(this, dispatch_handle);
        // No need to SmiTag since dispatch handles always look like Smis.
        const { assert!(kJSDispatchHandleShift > 0) };
    }

    pub unsafe fn PopDispatchHandle(this: *mut Self, dispatch_handle: Register, scratch: Register) {
        Self::Pop_Register(this, dispatch_handle);
        Self::LoadParameterCountFromJSDispatchTable(this, scratch, dispatch_handle);
        Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, dispatch_handle);
        Assembler::shrq_Register(this as *mut Assembler, kScratchRegister, Immediate::new(32));
        Assembler::movl_Register_Register(this as *mut Assembler, dispatch_handle, dispatch_handle);
        Assembler::cmpq_Register_Register(this as *mut Assembler, scratch, kScratchRegister);
        Self::SbxCheck(this, equal, abort_reason::kJSSignatureMismatch);
    }

    pub unsafe fn LoadProtectedPointerField(this: *mut Self, destination: Register, field_operand: Operand) {
        Self::DecompressProtected(this, destination, field_operand);
    }

    pub unsafe fn CallEphemeronKeyBarrier(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        let registers = WriteBarrierDescriptor::ComputeSavedRegisters(object, slot_address);
        Self::PushAll(this, registers);
        let object_parameter = WriteBarrierDescriptor::ObjectRegister();
        let slot_address_parameter = WriteBarrierDescriptor::SlotAddressRegister();
        Self::MovePair(this, slot_address_parameter, slot_address, object_parameter, object);
        Self::CallBuiltin(this, Builtins::EphemeronKeyBarrier(fp_mode));
        Self::PopAll(this, registers);
    }

    pub unsafe fn CallTrustedPointerBarrier(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
        tag: TrustedPointerTag,
    ) {
        // TODO(saelo) if necessary, we could introduce a "SaveRegisters version of
        // this function and make this code not save clobbered registers. It's
        // probably not currently worth the effort though since stores to indirect
        // pointer fields are fairly rare.
        let registers = TrustedPointerWriteBarrierDescriptor::ComputeSavedRegisters(object, slot_address);
        Self::PushAll(this, registers);
        let object_parameter = TrustedPointerWriteBarrierDescriptor::ObjectRegister();
        let slot_address_parameter = TrustedPointerWriteBarrierDescriptor::SlotAddressRegister();
        Self::MovePair(this, slot_address_parameter, slot_address, object_parameter, object);
        let tag_parameter = TrustedPointerWriteBarrierDescriptor::TrustedPointerTagRegister();
        Self::Move_Register_isize(this, tag_parameter, tag as isize);
        Self::CallBuiltin(this, Builtins::TrustedPointerBarrier(fp_mode));
        Self::PopAll(this, registers);
    }

    pub unsafe fn CallRecordWriteStubSaveRegisters(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
        mode: StubCallMode,
    ) {
        let registers = WriteBarrierDescriptor::ComputeSavedRegisters(object, slot_address);
        Self::PushAll(this, registers);
        let object_parameter = WriteBarrierDescriptor::ObjectRegister();
        let slot_address_parameter = WriteBarrierDescriptor::SlotAddressRegister();
        Self::MovePair(this, object_parameter, object, slot_address_parameter, slot_address);
        Self::CallRecordWriteStub(this, object_parameter, slot_address_parameter, fp_mode, mode);
        Self::PopAll(this, registers);
    }

    pub unsafe fn CallRecordWriteStub(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        fp_mode: SaveFPRegsMode,
        mode: StubCallMode,
    ) {
        // Use CallRecordWriteStubSaveRegisters if the object and slot registers
        // need to be caller saved.
        if mode == stub_call_mode::kCallWasmRuntimeStub {
            // Use {near_call} for direct Wasm call within a module.
            let wasm_target = WasmCode::GetRecordWriteBuiltin(fp_mode);
            // TODO(429142815): replace with a DCHECK_EQ(sandboxing_mode(),
            // target_sandboxing_mode()) once write barrier builtins can run in
            // sandboxed execution mode.
            let previous_mode =
                Self::SwitchSandboxingModeBeforeCallIfNeeded(this, Builtins::SandboxingModeOf(wasm_target));
            Assembler::near_call(this as *mut Assembler, wasm_target as isize, RelocInfo::WASM_STUB_CALL);
            Self::SwitchSandboxingModeAfterCallIfNeeded(this, previous_mode);
        } else {
            Self::CallBuiltin(this, Builtins::RecordWrite(fp_mode));
        }
    }

    pub unsafe fn CallVerifySkippedWriteBarrierStubSaveRegisters(
        this: *mut Self,
        object: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        Self::PushCallerSaved(this, fp_mode, no_reg);
        Self::CallVerifySkippedWriteBarrierStub(this, object, value);
        Self::PopCallerSaved(this, fp_mode, no_reg);
    }

    pub unsafe fn CallVerifySkippedWriteBarrierStub(this: *mut Self, object: Register, value: Register) {
        Self::MovePair(this, (*kCArgRegs.p())[0], object, (*kCArgRegs.p())[1], value);
        Self::PrepareCallCFunction(this, 2);
        Self::CallCFunction(
            this,
            ExternalReference::verify_skipped_write_barrier(),
            2,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }

    pub unsafe fn CallVerifySkippedTrustedWriteBarrierStubSaveRegisters(
        this: *mut Self,
        object: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
    ) {
        Self::PushCallerSaved(this, fp_mode, no_reg);
        Self::CallVerifySkippedTrustedWriteBarrierStub(this, object, value);
        Self::PopCallerSaved(this, fp_mode, no_reg);
    }

    pub unsafe fn CallVerifySkippedTrustedWriteBarrierStub(this: *mut Self, object: Register, value: Register) {
        Self::MovePair(this, (*kCArgRegs.p())[0], object, (*kCArgRegs.p())[1], value);
        Self::PrepareCallCFunction(this, 2);
        Self::CallCFunction(
            this,
            ExternalReference::verify_skipped_trusted_write_barrier(),
            2,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }

    // ---------------------------------------------------------------------------
    // GC Support

    /// Performs a fast check for whether `value` is a read-only object or a small
    /// Smi. Only enabled in some configurations.
    pub unsafe fn MaybeJumpIfReadOnlyOrSmallSmi(this: *mut Self, value: Register, dest: *mut Label) {
        // Quick check for Read-only and small Smi values.
        // This optimization requires contiguous compressed RO space to ensure RO
        // space is at the beginning of the cage; otherwise, objects from other spaces
        // could alias with low addresses.
        Self::JumpIfUnsignedLessThan(this, value, kContiguousReadOnlyReservationSize as i32, dest);
    }

    /// For page containing |object| mark region covering |address|
    /// dirty. |object| is the object being stored into, |value| is the
    /// object being stored. The address and value registers are clobbered by the
    /// operation.  RecordWrite filters out smis so it does not update
    /// the write barrier if the value is a smi.
    pub unsafe fn RecordWrite(
        this: *mut Self,
        object: Register,
        slot_address: Register,
        value: Register,
        fp_mode: SaveFPRegsMode,
        smi_check: SmiCheck,
        ro_check: ReadOnlyCheck,
        slot: SlotDescriptor,
    ) {
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        if FlagValues::slow_debug_code.to_bool() {
            let mut ok = Label::new();
            if slot.contains_trusted_pointer() {
                Self::Push_Register(this, object); // Use object register as scratch
                let scratch = object;
                Self::Push_Register(this, slot_address); // Use slot address register to load the value into
                let value_in_slot = slot_address;
                Self::LoadTrustedPointerField(
                    this,
                    value_in_slot,
                    {
                        rt::local!(v_1, Operand);
                        Operand::ctor_Register_i32(v_1, slot_address, 0);
                        *v_1
                    },
                    TagRange::new(slot.trusted_pointer_tag()),
                    scratch,
                );
                Assembler::cmp_tagged_Register_Register(this as *mut Assembler, value, value_in_slot);
                // These pops don't affect the flag registers, so we can do them before
                // the conditional jump below.
                Self::Pop_Register(this, slot_address);
                Self::Pop_Register(this, object);
            } else {
                Assembler::cmp_tagged_Register_Operand(this as *mut Assembler, value, {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, slot_address, 0);
                    *v_2
                });
            }
            Assembler::j_Label_ptr(this as *mut Assembler, equal, &raw mut ok, Label::kNear);
            Assembler::int3(this as *mut Assembler);
            Assembler::bind(this as *mut Assembler, &raw mut ok);
        }
        // First, check if a write barrier is even needed. The tests below
        // catch stores of smis and read-only objects, as well as stores into the
        // young generation.
        let mut done = Label::new();
        if ro_check == read_only_check::kInline {
            Self::MaybeJumpIfReadOnlyOrSmallSmi(this, value, &raw mut done);
        }
        if smi_check == smi_check::kInline {
            // Skip barrier if writing a smi.
            Self::JumpIfSmi(this, value, &raw mut done, Label::kFar);
        }
        if slot.contains_trusted_pointer() {
            // The indirect pointer write barrier is only enabled during marking.
            Self::JumpIfNotMarking(this, &raw mut done, Label::kFar);
        } else {
            Self::CheckPageFlag(
                this,
                value,
                /* Used as scratch. */ value,
                MemoryChunk::kPointersToHereAreInterestingMask.to_usize() as i32,
                zero,
                &raw mut done,
                Label::kFar,
            );
            Self::CheckPageFlag(
                this,
                object,
                /* Used as scratch. */ value,
                MemoryChunk::kPointersFromHereAreInterestingMask.to_usize() as i32,
                zero,
                &raw mut done,
                Label::kFar,
            );
        }
        if slot.contains_direct_pointer() {
            Self::CallRecordWriteStub(this, object, slot_address, fp_mode, stub_call_mode::kCallBuiltinPointer);
        } else {
            Self::CallTrustedPointerBarrier(this, object, slot_address, fp_mode, slot.trusted_pointer_tag());
        }
        Assembler::bind(this as *mut Assembler, &raw mut done);
        // Clobber clobbered registers when running with the debug-code flag
        // turned on to provoke errors.
        if FlagValues::slow_debug_code.to_bool() {
            Self::Move_Register_usize_Mode(this, slot_address, kZapValue, RelocInfo::NO_INFO);
            Self::Move_Register_usize_Mode(this, value, kZapValue, RelocInfo::NO_INFO);
        }
    }

    /// Like Assert(), but always enabled.
    pub unsafe fn Check(this: *mut Self, cc: Condition, reason: AbortReason) {
        let mut L = Label::new();
        Assembler::j_Label_ptr(this as *mut Assembler, cc, &raw mut L, Label::kNear);
        Self::Abort(this, reason);
        // Control will not return here.
        Assembler::bind(this as *mut Assembler, &raw mut L);
    }

    /// Same as Check() but expresses that the check is needed for the sandbox.
    pub unsafe fn SbxCheck(this: *mut Self, cc: Condition, reason: AbortReason) { Self::Check(this, cc, reason); }

    pub unsafe fn CheckStackAlignment(this: *mut Self) {
        let frame_alignment = OS::ActivationFrameAlignment();
        let frame_alignment_mask = frame_alignment.wrapping_sub(1);
        if frame_alignment > kSystemPointerSize {
            let mut alignment_as_expected = Label::new();
            Assembler::testq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(frame_alignment_mask));
            Assembler::j_Label_ptr(this as *mut Assembler, zero, &raw mut alignment_as_expected, Label::kNear);
            // Abort if stack is not aligned.
            Assembler::int3(this as *mut Assembler);
            Assembler::bind(this as *mut Assembler, &raw mut alignment_as_expected);
        }
    }

    pub unsafe fn AlignStackPointer(this: *mut Self) {
        let kFrameAlignment = OS::ActivationFrameAlignment();
        if kFrameAlignment > 0 {
            Assembler::andq_Register_Immediate(
                this as *mut Assembler,
                rsp,
                Immediate::new(kFrameAlignment.wrapping_neg()),
            );
        }
    }

    /// Print a message to stdout and abort execution.
    pub unsafe fn Abort(this: *mut Self, reason: AbortReason) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Abort message:".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::new(),
            );
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(GetAbortReason(reason)),
                SourceLocation::new(),
            );
        }
        // Without debug code, save the code size and just trap.
        if !FlagValues::debug_code.to_bool() || FlagValues::trap_on_abort.to_bool() {
            Assembler::int3(this as *mut Assembler);
            return;
        }
        if MacroAssemblerBase::should_abort_hard(this as *const MacroAssemblerBase) {
            // We don't care if we constructed a frame. Just pretend we did.
            let _assume_frame = rt::scoped(FrameScope::new(this, StackFrame::NO_FRAME_TYPE, SourceLocation::new()));
            Self::Move_Register_isize(this, (*kCArgRegs.p())[0], reason as isize);
            Self::PrepareCallCFunction(this, 1);
            Self::LoadAddress(this, rax, ExternalReference::abort_with_reason());
            Assembler::call_Register(this as *mut Assembler, rax);
            return;
        }
        Self::Move_Register_Tagged_Smi(this, rdx, Smi::FromInt(reason as i32));
        {
            // We don't actually want to generate a pile of code for this, so just
            // claim there is a stack frame, without generating one.
            let _scope = rt::scoped(FrameScope::new(this, StackFrame::NO_FRAME_TYPE, SourceLocation::new()));
            if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
                // Generate an indirect call via builtins entry table here in order to
                // ensure that the interpreter_entry_return_pc_offset is the same for
                // InterpreterEntryTrampoline and InterpreterEntryTrampolineForProfiling
                // when v8_flags.debug_code is enabled.
                Self::Call(this, Self::EntryFromBuiltinAsOperand(this, builtin::Abort));
            } else {
                Self::CallBuiltin(this, builtin::Abort);
            }
        }
        // Control will not return here.
        Assembler::int3(this as *mut Assembler);
    }

    // ---------------------------------------------------------------------------
    // Runtime calls

    /// Call a runtime routine.
    pub unsafe fn CallRuntime_Function_ptr(this: *mut Self, f: *const Runtime_Function, num_arguments: i32) {
        // If the expected number of arguments of the runtime function is
        // constant, we check that the actual number of arguments match the
        // expectation.
        rt::check!(
            (*f).nargs < 0 || (*f).nargs as i32 == num_arguments,
            V8_Fatal,
            c"f->nargs < 0 || f->nargs == num_arguments"
        );
        // TODO(1236192): Most runtime routines don't need the number of
        // arguments passed in because it is constant. At some point we
        // should remove this need and make the runtime routine entry code
        // smarter.
        Self::Move_Register_isize(this, rax, num_arguments as isize);
        Self::LoadAddress(this, rbx, ExternalReference::Create_Function_ptr(f));
        let switch_to_central = (*AssemblerBase::options(this as *const AssemblerBase)).is_wasm;
        Self::CallBuiltin(this, Builtins::RuntimeCEntry((*f).result_size as i32, switch_to_central));
    }

    /// Convenience function: tail call a runtime routine (jump)
    pub unsafe fn TailCallRuntime(this: *mut Self, fid: Runtime_FunctionId) {
        let function = Runtime::FunctionForId(fid);
        if (*function).nargs >= 0 {
            Self::Move_Register_isize(this, rax, (*function).nargs as isize);
        }
        Self::JumpToExternalReference(this, &ExternalReference::Create(fid), false);
    }

    /// Jump to a runtime routines
    pub unsafe fn JumpToExternalReference(this: *mut Self, ext: *const ExternalReference, builtin_exit_frame: bool) {
        // Set the entry point and jump to the C entry runtime stub.
        Self::LoadAddress(this, rbx, *ext);
        Self::TailCallBuiltin(this, Builtins::CEntry(1, argv_mode::kStack, builtin_exit_frame, false));
    }

    /// TODO(olivf): Rename to GenerateTailCallToUpdatedFunction.
    pub unsafe fn GenerateTailCallToReturnedCode(
        this: *mut Self,
        function_id: Runtime_FunctionId,
        jump_mode: JumpMode,
    ) {
        {
            let _scope = rt::scoped(FrameScope::new(this, StackFrame::INTERNAL, SourceLocation::new()));
            // Push a copy of the target function, the new target, the actual argument
            // count, and the dispatch handle.
            Self::Push_Register(this, kJavaScriptCallTargetRegister);
            Self::Push_Register(this, kJavaScriptCallNewTargetRegister);
            Self::SmiTag(this, kJavaScriptCallArgCountRegister);
            Self::Push_Register(this, kJavaScriptCallArgCountRegister);
            Self::PushDispatchHandle(this, kJavaScriptCallDispatchHandleRegister, rcx);
            // Function is also the parameter to the runtime call.
            Self::Push_Register(this, kJavaScriptCallTargetRegister);
            Self::CallRuntime_i32(this, function_id, 1);
            // Restore target function, new target, actual argument count and dispatch
            // handle.

            Self::PopDispatchHandle(this, kJavaScriptCallDispatchHandleRegister, rcx);
            Self::Pop_Register(this, kJavaScriptCallArgCountRegister);
            Self::SmiUntagUnsigned(this, kJavaScriptCallArgCountRegister);
            Self::Pop_Register(this, kJavaScriptCallNewTargetRegister);
            Self::Pop_Register(this, kJavaScriptCallTargetRegister);
        }
        Self::LoadEntrypointFromJSDispatchTable(this, rcx, kJavaScriptCallDispatchHandleRegister);
        Assembler::jmp_Register(this as *mut Assembler, rcx, false);
    }

    /// Calculate how much stack space (in bytes) are required to store caller
    /// registers excluding those specified in the arguments.
    pub unsafe fn RequiredStackSizeForCallerSaved(
        this: *const Self,
        fp_mode: SaveFPRegsMode,
        exclusion: Register,
    ) -> i32 {
        let mut bytes: i32 = 0;
        let saved_regs = kCallerSaved.op_sub_Register(exclusion);
        let count = saved_regs.Count() as i32;
        bytes = bytes.wrapping_add(kSystemPointerSize.wrapping_mul(count));
        // R12 to r15 are callee save on all platforms.
        if fp_mode == save_fp_regs_mode::kSave {
            let fp_bytes = kStackSavedSavedFPSize.wrapping_mul(kAllocatableDoubleRegisters.Count() as i32);
            bytes = bytes.wrapping_add(fp_bytes);
        }
        bytes
    }

    // PushCallerSaved and PopCallerSaved do not arrange the registers in any
    // particular order so they are not useful for calls that can cause a GC.
    // The caller can exclude a register that does not need to be saved and
    // restored.

    /// Push caller saved registers on the stack, and return the number of bytes
    /// stack pointer is adjusted.
    pub unsafe fn PushCallerSaved(this: *mut Self, fp_mode: SaveFPRegsMode, exclusion: Register) -> i32 {
        let mut bytes: i32 = 0;
        bytes = bytes.wrapping_add(Self::PushAll(this, kCallerSaved.op_sub_Register(exclusion)));
        if fp_mode == save_fp_regs_mode::kSave {
            bytes = bytes.wrapping_add(Self::PushAll_RegListBase_XMMRegister(
                this,
                kAllocatableDoubleRegisters,
                kStackSavedSavedFPSize,
            ));
        }
        bytes
    }

    /// Restore caller saved registers from the stack, and return the number of
    /// bytes stack pointer is adjusted.
    pub unsafe fn PopCallerSaved(this: *mut Self, fp_mode: SaveFPRegsMode, exclusion: Register) -> i32 {
        let mut bytes: i32 = 0;
        if fp_mode == save_fp_regs_mode::kSave {
            bytes = bytes.wrapping_add(Self::PopAll_RegListBase_XMMRegister(
                this,
                kAllocatableDoubleRegisters,
                kStackSavedSavedFPSize,
            ));
        }
        bytes = bytes.wrapping_add(Self::PopAll(this, kCallerSaved.op_sub_Register(exclusion)));
        bytes
    }

    pub unsafe fn PushAll(this: *mut Self, registers: RegListBase<Register>) -> i32 {
        let mut bytes: i32 = 0;
        let mut begin_1 = registers.begin();
        let end_1 = registers.end();
        while RegListBase_Iterator_::<Register>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<Register>::internal_op_deref_024c1(&raw mut begin_1);
            Assembler::pushq_Register(this as *mut Assembler, reg);
            bytes = bytes.wrapping_add(kSystemPointerSize);
            RegListBase_Iterator_::<Register>::internal_op_inc_39d95(&raw mut begin_1);
        }
        bytes
    }

    pub unsafe fn PopAll(this: *mut Self, registers: RegListBase<Register>) -> i32 {
        let mut bytes: i32 = 0;
        let range_1 = Reversed_RegListBase_Register(registers);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while RegListBase_ReverseIterator::<Register>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_ReverseIterator::<Register>::internal_op_deref_fca94(&raw mut begin_1);
            Assembler::popq_Register(this as *mut Assembler, reg);
            bytes = bytes.wrapping_add(kSystemPointerSize);
            RegListBase_ReverseIterator::<Register>::internal_op_inc_9768e(&raw mut begin_1);
        }
        bytes
    }

    pub unsafe fn PushAll_RegListBase_XMMRegister(
        this: *mut Self,
        registers: RegListBase<XMMRegister>,
        stack_slot_size: i32,
    ) -> i32 {
        if registers.is_empty() {
            return 0;
        }
        let delta = stack_slot_size.wrapping_mul(registers.Count() as i32);
        Self::AllocateStackSpace(this, delta);
        let mut slot: i32 = 0;
        let mut begin_1 = registers.begin();
        let end_1 = registers.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            if stack_slot_size == kDoubleSize {
                SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    {
                        rt::local!(v_1, Operand);
                        Operand::ctor_Register_i32(v_1, rsp, slot);
                        *v_1
                    },
                    reg,
                );
            } else {
                SharedMacroAssemblerBase::Movdqu_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    {
                        rt::local!(v_2, Operand);
                        Operand::ctor_Register_i32(v_2, rsp, slot);
                        *v_2
                    },
                    reg,
                );
            }
            slot = slot.wrapping_add(stack_slot_size);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
        delta
    }

    pub unsafe fn PopAll_RegListBase_XMMRegister(
        this: *mut Self,
        registers: RegListBase<XMMRegister>,
        stack_slot_size: i32,
    ) -> i32 {
        if registers.is_empty() {
            return 0;
        }
        let mut slot: i32 = 0;
        let mut begin_1 = registers.begin();
        let end_1 = registers.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            if stack_slot_size == kDoubleSize {
                SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(this as *mut SharedMacroAssemblerBase, reg, {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, slot);
                    *v_1
                });
            } else {
                SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(this as *mut SharedMacroAssemblerBase, reg, {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, rsp, slot);
                    *v_2
                });
            }
            slot = slot.wrapping_add(stack_slot_size);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
        let delta = slot;
        Assembler::addq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(delta));
        delta
    }

    /// Define movq here instead of using AVX_OP. movq is defined using templates
    /// and there is a function template `void movq(P1)`, while technically
    /// impossible, will be selected when deducing the arguments for AvxHelper.
    pub unsafe fn Movq_XMMRegister(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovq_XMMRegister_Register(this as *mut Assembler, dst, src);
        } else {
            Assembler::movq_XMMRegister_Register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Movq(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovq_Register_XMMRegister(this as *mut Assembler, dst, src);
        } else {
            Assembler::movq_Register_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Pextrq(this: *mut Self, dst: Register, src: XMMRegister, imm8: i8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpextrq(this as *mut Assembler, dst, src, imm8);
        } else {
            Assembler::pextrq(this as *mut Assembler, dst, src, imm8);
        }
    }

    pub unsafe fn Cvtss2sd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtss2sd_XMMRegister(this as *mut Assembler, dst, src, src);
        } else {
            Assembler::cvtss2sd_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtss2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtss2sd(this as *mut Assembler, dst, dst, src);
        } else {
            Assembler::cvtss2sd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtsd2ss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtsd2ss_XMMRegister(this as *mut Assembler, dst, src, src);
        } else {
            Assembler::cvtsd2ss_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtsd2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtsd2ss(this as *mut Assembler, dst, dst, src);
        } else {
            Assembler::cvtsd2ss(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtlsi2sd_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtlsi2sd_Register(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorpd_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2sd_Register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtlsi2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtlsi2sd(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorpd_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2sd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtlsi2ss_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtlsi2ss_Register(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2ss_Register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtlsi2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtlsi2ss(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtlsi2ss(this as *mut Assembler, dst, src);
        }
    }

    /// cvtsi2sd and cvtsi2ss instructions only write to the low 64/32-bit of dst
    /// register, which hinders register renaming and makes dependence chains
    /// longer. So we use xorpd to clear the dst register before cvtsi2sd for
    /// non-AVX and a scratch XMM register as first src for AVX to solve this
    /// issue.
    pub unsafe fn Cvtqsi2ss_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtqsi2ss_Register(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2ss_Register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtqsi2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtqsi2ss(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2ss(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtqsi2sd_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtqsi2sd_Register(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorpd_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2sd_Register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtqsi2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtqsi2sd(this as *mut Assembler, dst, kScratchDoubleReg, src);
        } else {
            Assembler::xorpd_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::cvtqsi2sd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtlui2ss_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl_Register_Register(this as *mut Assembler, kScratchRegister, src);
        Self::Cvtqsi2ss_Register(this, dst, kScratchRegister);
    }

    pub unsafe fn Cvtlui2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl_Register_Operand(this as *mut Assembler, kScratchRegister, src);
        Self::Cvtqsi2ss_Register(this, dst, kScratchRegister);
    }

    pub unsafe fn Cvtlui2sd_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl_Register_Register(this as *mut Assembler, kScratchRegister, src);
        Self::Cvtqsi2sd_Register(this, dst, kScratchRegister);
    }

    pub unsafe fn Cvtlui2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        // Zero-extend the 32 bit value to 64 bit.
        Assembler::movl_Register_Operand(this as *mut Assembler, kScratchRegister, src);
        Self::Cvtqsi2sd_Register(this, dst, kScratchRegister);
    }

    pub unsafe fn Cvtqui2ss_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        let mut done = Label::new();
        Self::Cvtqsi2ss_Register(this, dst, src);
        Assembler::testq_Register_Register(this as *mut Assembler, src, src);
        Assembler::j_Label_ptr(this as *mut Assembler, positive, &raw mut done, Label::kNear);
        // Compute {src/2 | (src&1)} (retain the LSB to avoid rounding errors).
        if src.base.op_ne(kScratchRegister.base) {
            Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, src);
        }
        Assembler::shrq_Register(this as *mut Assembler, kScratchRegister, Immediate::new(1));
        // The LSB is shifted into CF. If it is set, set the LSB in {tmp}.
        let mut msb_not_set = Label::new();
        Assembler::j_Label_ptr(this as *mut Assembler, not_carry, &raw mut msb_not_set, Label::kNear);
        Assembler::orq_Register_Immediate(this as *mut Assembler, kScratchRegister, Immediate::new(1));
        Assembler::bind(this as *mut Assembler, &raw mut msb_not_set);
        Self::Cvtqsi2ss_Register(this, dst, kScratchRegister);
        SharedMacroAssemblerBase::Addss_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, dst);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    pub unsafe fn Cvtqui2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, src);
        Self::Cvtqui2ss_Register(this, dst, kScratchRegister);
    }

    pub unsafe fn Cvtqui2sd_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        let mut done = Label::new();
        Self::Cvtqsi2sd_Register(this, dst, src);
        Assembler::testq_Register_Register(this as *mut Assembler, src, src);
        Assembler::j_Label_ptr(this as *mut Assembler, positive, &raw mut done, Label::kNear);
        // Compute {src/2 | (src&1)} (retain the LSB to avoid rounding errors).
        if src.base.op_ne(kScratchRegister.base) {
            Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, src);
        }
        Assembler::shrq_Register(this as *mut Assembler, kScratchRegister, Immediate::new(1));
        // The LSB is shifted into CF. If it is set, set the LSB in {tmp}.
        let mut msb_not_set = Label::new();
        Assembler::j_Label_ptr(this as *mut Assembler, not_carry, &raw mut msb_not_set, Label::kNear);
        Assembler::orq_Register_Immediate(this as *mut Assembler, kScratchRegister, Immediate::new(1));
        Assembler::bind(this as *mut Assembler, &raw mut msb_not_set);
        Self::Cvtqsi2sd_Register(this, dst, kScratchRegister);
        SharedMacroAssemblerBase::Addsd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, dst);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    pub unsafe fn Cvtqui2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, src);
        Self::Cvtqui2sd_Register(this, dst, kScratchRegister);
    }

    pub unsafe fn Cvttss2si_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttss2si_XMMRegister(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2si_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvttss2si(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttss2si(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2si(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvttsd2si_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttsd2si_XMMRegister(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2si_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvttsd2si(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttsd2si(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2si(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvttss2siq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttss2siq_XMMRegister(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2siq_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvttss2siq(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttss2siq(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttss2siq(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvttsd2siq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttsd2siq_XMMRegister(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2siq_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvttsd2siq(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttsd2siq(this as *mut Assembler, dst, src);
        } else {
            Assembler::cvttsd2siq(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cvtph2pd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Assembler::vcvtph2ps(this as *mut Assembler, dst, src);
        Self::Cvtss2sd_XMMRegister(this, dst, dst);
    }

    pub unsafe fn Cvtpd2ph(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        let tmp2 = kScratchRegister;
        // Conversion algo from
        // https://github.com/tc39/proposal-float16array/issues/12#issuecomment-2256642971
        let mut f32tof16 = Label::new();
        // Convert Float64 -> Float32.
        Self::Cvtsd2ss_XMMRegister(this, dst, src);
        Assembler::vmovd_Register_XMMRegister(this as *mut Assembler, tmp, dst);
        // Mask off sign bit.
        Assembler::andl_Register_Immediate(this as *mut Assembler, tmp, Immediate::new(kFP32WithoutSignMask as i32));
        // Underflow to zero.
        Assembler::cmpl_Register_Immediate(
            this as *mut Assembler,
            tmp,
            Immediate::new(kFP32MinFP16ZeroRepresentable as i32),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, below, &raw mut f32tof16, Label::kFar);
        // Overflow to infinity.
        Assembler::cmpl_Register_Immediate(
            this as *mut Assembler,
            tmp,
            Immediate::new(kFP32MaxFP16Representable as i32),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, above_equal, &raw mut f32tof16, Label::kFar);
        // Detection of subnormal numbers.
        Assembler::cmpl_Register_Immediate(
            this as *mut Assembler,
            tmp,
            Immediate::new(kFP32SubnormalThresholdOfFP16 as i32),
        );
        if UseApxSetzucc() {
            Assembler::setzucc(this as *mut Assembler, above_equal, tmp2);
        } else {
            Assembler::setcc(this as *mut Assembler, above_equal, tmp2);
            Assembler::movzxbl_Register_Register(this as *mut Assembler, tmp2, tmp2);
        }
        // Compute 0x1000 for normal and 0x0000 for denormal numbers.
        Assembler::shll_Register(this as *mut Assembler, tmp2, Immediate::new(12));
        // Look at the last thirteen bits of the mantissa which will be shifted out
        // when converting from float32 to float16. (The round and sticky bits.)
        // Normal numbers: If the round bit is set and sticky bits are zero, then
        // adjust the float32 mantissa.
        // Denormal numbers: If all bits are zero, then adjust the mantissa.
        Assembler::andl_Register_Immediate(this as *mut Assembler, tmp, Immediate::new(0x1fff));
        // Check round and sticky bits.
        Assembler::cmpl_Register_Register(this as *mut Assembler, tmp, tmp2);
        Assembler::j_Label_ptr(this as *mut Assembler, not_equal, &raw mut f32tof16, Label::kFar);
        // Adjust mantissa by -1/0/+1.
        Self::Move_XMMRegister_u32(this, kScratchDoubleReg, 1);
        Assembler::psignd_XMMRegister(this as *mut Assembler, kScratchDoubleReg, src);
        Assembler::paddd_XMMRegister(this as *mut Assembler, dst, kScratchDoubleReg);
        Assembler::bind(this as *mut Assembler, &raw mut f32tof16);
        // Convert Float32 -> Float16.
        Assembler::vcvtps2ph(this as *mut Assembler, dst, dst, 4);
    }
}

pub unsafe fn ConvertFloatToUint64_Operand_0(masm: *mut MacroAssembler, dst: Register, src: Operand, fail: *mut Label) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttss2siq(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    MacroAssembler::Move_XMMRegister_f32(masm, kScratchDoubleReg, -9223372036854775808.0);
    SharedMacroAssemblerBase::Addss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, kScratchDoubleReg, src);
    MacroAssembler::Cvttss2siq_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, isize::MIN);
    Assembler::orq_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn ConvertFloatToUint64_Operand_1(masm: *mut MacroAssembler, dst: Register, src: Operand, fail: *mut Label) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttsd2siq(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    MacroAssembler::Move_XMMRegister_f64(masm, kScratchDoubleReg, -9223372036854775808.0);
    SharedMacroAssemblerBase::Addsd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, kScratchDoubleReg, src);
    MacroAssembler::Cvttsd2siq_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, isize::MIN);
    Assembler::orq_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn ConvertFloatToUint64_XMMRegister_0(
    masm: *mut MacroAssembler,
    dst: Register,
    src: XMMRegister,
    fail: *mut Label,
) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttss2siq_XMMRegister(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    MacroAssembler::Move_XMMRegister_f32(masm, kScratchDoubleReg, -9223372036854775808.0);
    SharedMacroAssemblerBase::Addss_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        kScratchDoubleReg,
        src,
    );
    MacroAssembler::Cvttss2siq_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, isize::MIN);
    Assembler::orq_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn ConvertFloatToUint64_XMMRegister_1(
    masm: *mut MacroAssembler,
    dst: Register,
    src: XMMRegister,
    fail: *mut Label,
) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttsd2siq_XMMRegister(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int64 range. We subtract 2^63
    // and convert it again to see if it is within the uint64 range.
    MacroAssembler::Move_XMMRegister_f64(masm, kScratchDoubleReg, -9223372036854775808.0);
    SharedMacroAssemblerBase::Addsd_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        kScratchDoubleReg,
        src,
    );
    MacroAssembler::Cvttsd2siq_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testq_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x8000000000000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint64 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, isize::MIN);
    Assembler::orq_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn ConvertFloatToUint32_Operand_0(masm: *mut MacroAssembler, dst: Register, src: Operand, fail: *mut Label) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttss2si(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    MacroAssembler::Move_XMMRegister_f32(masm, kScratchDoubleReg, -2147483648.0);
    SharedMacroAssemblerBase::Addss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, kScratchDoubleReg, src);
    MacroAssembler::Cvttss2si_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, 0x80000000);
    Assembler::orl_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn ConvertFloatToUint32_Operand_1(masm: *mut MacroAssembler, dst: Register, src: Operand, fail: *mut Label) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttsd2si(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    MacroAssembler::Move_XMMRegister_f64(masm, kScratchDoubleReg, -2147483648.0);
    SharedMacroAssemblerBase::Addsd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, kScratchDoubleReg, src);
    MacroAssembler::Cvttsd2si_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, 0x80000000);
    Assembler::orl_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn ConvertFloatToUint32_XMMRegister_0(
    masm: *mut MacroAssembler,
    dst: Register,
    src: XMMRegister,
    fail: *mut Label,
) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttss2si_XMMRegister(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    MacroAssembler::Move_XMMRegister_f32(masm, kScratchDoubleReg, -2147483648.0);
    SharedMacroAssemblerBase::Addss_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        kScratchDoubleReg,
        src,
    );
    MacroAssembler::Cvttss2si_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, 0x80000000);
    Assembler::orl_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

pub unsafe fn ConvertFloatToUint32_XMMRegister_1(
    masm: *mut MacroAssembler,
    dst: Register,
    src: XMMRegister,
    fail: *mut Label,
) {
    let mut success = Label::new();
    // There does not exist a native float-to-uint instruction, so we have to use
    // a float-to-int, and postprocess the result.
    MacroAssembler::Cvttsd2si_XMMRegister(masm, dst, src);
    // If the result of the conversion is positive, we are already done.
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    Assembler::j_Label_ptr(masm as *mut Assembler, positive, &raw mut success, Label::kFar);
    // The result of the first conversion was negative, which means that the
    // input value was not within the positive int32 range. We subtract 2^31
    // and convert it again to see if it is within the uint32 range.
    MacroAssembler::Move_XMMRegister_f64(masm, kScratchDoubleReg, -2147483648.0);
    SharedMacroAssemblerBase::Addsd_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        kScratchDoubleReg,
        src,
    );
    MacroAssembler::Cvttsd2si_XMMRegister(masm, dst, kScratchDoubleReg);
    Assembler::testl_Register_Register(masm as *mut Assembler, dst, dst);
    // The only possible negative value here is 0x80000000, which is
    // used on x64 to indicate an integer overflow.
    Assembler::j_Label_ptr(
        masm as *mut Assembler,
        negative,
        if !fail.is_null() { fail } else { &raw mut success },
        Label::kFar,
    );
    // The input value is within uint32 range and the second conversion worked
    // successfully, but we still have to undo the subtraction we did
    // earlier.
    MacroAssembler::Move_Register_isize(masm, kScratchRegister, 0x80000000);
    Assembler::orl_Register_Register(masm as *mut Assembler, dst, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut success);
}

impl MacroAssembler {
    pub unsafe fn Cvttsd2uiq(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        ConvertFloatToUint64_Operand_1(this, dst, src, fail);
    }

    pub unsafe fn Cvttsd2uiq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        ConvertFloatToUint64_XMMRegister_1(this, dst, src, fail);
    }

    pub unsafe fn Cvttsd2ui(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        ConvertFloatToUint32_Operand_1(this, dst, src, fail);
    }

    pub unsafe fn Cvttsd2ui_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        ConvertFloatToUint32_XMMRegister_1(this, dst, src, fail);
    }

    pub unsafe fn Cvttss2uiq(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        ConvertFloatToUint64_Operand_0(this, dst, src, fail);
    }

    pub unsafe fn Cvttss2uiq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        ConvertFloatToUint64_XMMRegister_0(this, dst, src, fail);
    }

    pub unsafe fn Cvttss2ui(this: *mut Self, dst: Register, src: Operand, fail: *mut Label) {
        ConvertFloatToUint32_Operand_0(this, dst, src, fail);
    }

    pub unsafe fn Cvttss2ui_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        ConvertFloatToUint32_XMMRegister_0(this, dst, src, fail);
    }

    pub unsafe fn Cmpeqss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcmpeqss(this as *mut Assembler, dst, src);
        } else {
            Assembler::cmpeqss(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Cmpeqsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcmpeqsd(this as *mut Assembler, dst, src);
        } else {
            Assembler::cmpeqsd(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn S256Not(this: *mut Self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        if UseAvx10_1() {
            // 0x33 = ~src1 (independent of dst and src2).
            Assembler::vpternlogd_YMMRegister(
                this as *mut Assembler,
                dst,
                src,
                src,
                0x33,
                Assembler::k0,
                Assembler::kMerging,
            );
            return;
        }
        if dst.base.base.op_eq(src.base.base) {
            Assembler::vpcmpeqd_YMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpxor_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::vpcmpeqd_YMMRegister(this as *mut Assembler, dst, dst, dst);
            Assembler::vpxor_YMMRegister(this as *mut Assembler, dst, dst, src);
        }
    }

    /// AVX10 path requires dst == mask.
    pub unsafe fn S256Select(
        this: *mut Self,
        dst: YMMRegister,
        mask: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        scratch: YMMRegister,
    ) {
        if UseAvx10_1() {
            // 0xCA = dst ? src1 : src2,
            // so the destination must already hold the mask.
            let _cmp = CmpEQImpl_YMMRegister_ref_YMMRegister_ref(dst, mask);
            rt::check!(_cmp, V8_Fatal, c"dst == mask");
            Assembler::vpternlogd_YMMRegister(
                this as *mut Assembler,
                dst,
                src1,
                src2,
                0xca,
                Assembler::k0,
                Assembler::kMerging,
            );
            return;
        }
        // v256.select = v256.or(v256.and(v1, c), v256.andnot(v2, c)).
        // pandn(x, y) = !x & y, so we have to flip the mask and input.
        Assembler::vpandn_YMMRegister(this as *mut Assembler, scratch, mask, src2);
        Assembler::vpand_YMMRegister(this as *mut Assembler, dst, src1, mask);
        Assembler::vpor_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }

    // ----------------------------------------------------------------------------
    // Smi tagging, untagging and tag detection.

    /// Returns a register holding the smi value. The register MUST NOT be
    /// modified. It may be the "smi 1 constant" register.
    pub unsafe fn GetSmiConstant(this: *mut Self, source: Tagged_Smi) -> Register {
        Self::Move_Register_Tagged_Smi(this, kScratchRegister, source);
        kScratchRegister
    }

    pub unsafe fn Cmp(this: *mut Self, dst: Register, src: i32) {
        if src == 0 {
            Assembler::testl_Register_Register(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmpl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(src));
        }
    }

    pub unsafe fn Cmpq(this: *mut Self, dst: Register, src: i32) {
        if src == 0 {
            Assembler::testq_Register_Register(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmpq_Register_Immediate(this as *mut Assembler, dst, Immediate::new(src));
        }
    }

    pub unsafe fn Cmpb(this: *mut Self, dst: Register, src: i32) {
        if src == 0 {
            Assembler::testb_Register_Register(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmpb_Register_Immediate(this as *mut Assembler, dst, Immediate::new(src));
        }
    }

    /// SIMD128
    pub unsafe fn I64x2Abs(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if UseAvx10_1() {
            Assembler::vpabsq(this as *mut Assembler, dst, src);
            return;
        }
        SharedMacroAssemblerBase::I64x2AbsPreAvx10(this as *mut SharedMacroAssemblerBase, dst, src, scratch);
    }

    pub unsafe fn I64x2ShrS(this: *mut Self, dst: XMMRegister, src: XMMRegister, shift: u8, xmm_tmp: XMMRegister) {
        if UseAvx10_1() {
            Assembler::vpsraq_XMMRegister_XMMRegister_u8(this as *mut Assembler, dst, src, shift);
            return;
        }
        SharedMacroAssemblerBase::I64x2ShrSPreAvx10(this as *mut SharedMacroAssemblerBase, dst, src, shift, xmm_tmp);
    }

    pub unsafe fn I64x2ShrS_Register(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        shift: Register,
        xmm_tmp: XMMRegister,
        xmm_shift: XMMRegister,
        tmp_shift: Register,
    ) {
        if UseAvx10_1() {
            Self::Move_Register_Register(this, tmp_shift, shift);
            SharedMacroAssemblerBase::And(this as *mut SharedMacroAssemblerBase, tmp_shift, Immediate::new(0x3F));
            SharedMacroAssemblerBase::Movd_XMMRegister_Register(
                this as *mut SharedMacroAssemblerBase,
                xmm_shift,
                tmp_shift,
            );
            Assembler::vpsraq_XMMRegister_XMMRegister_XMMRegister(this as *mut Assembler, dst, src, xmm_shift);
            return;
        }
        SharedMacroAssemblerBase::I64x2ShrSPreAvx10_Register(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            shift,
            xmm_tmp,
            xmm_shift,
            tmp_shift,
        );
    }

    pub unsafe fn I64x2Mul(
        this: *mut Self,
        dst: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if UseAvx10_1() {
            Assembler::vpmullq(this as *mut Assembler, dst, lhs, rhs);
            return;
        }
        SharedMacroAssemblerBase::I64x2MulPreAvx10(this as *mut SharedMacroAssemblerBase, dst, lhs, rhs, tmp1, tmp2);
    }

    pub unsafe fn I8x16Popcnt(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: Register,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if UseAvx10_1() {
            Assembler::vpopcntb(this as *mut Assembler, dst, src);
            return;
        }
        SharedMacroAssembler_MacroAssembler::I8x16PopcntPreAvx10(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst,
            src,
            tmp1,
            tmp2,
            scratch,
        );
    }

    pub unsafe fn S128Not(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if UseAvx10_1() {
            // 0x33 = ~src1 (independent of dst and src2).
            Assembler::vpternlogd(this as *mut Assembler, dst, src, src, 0x33, Assembler::k0, Assembler::kMerging);
            return;
        }
        SharedMacroAssemblerBase::S128NotPreAvx10(this as *mut SharedMacroAssemblerBase, dst, src, scratch);
    }

    /// AVX10 and SSE paths require dst == mask.
    pub unsafe fn S128Select(
        this: *mut Self,
        dst: XMMRegister,
        mask: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        if UseAvx10_1() {
            // 0xCA = dst ? src1 : src2,
            // so the destination must already hold the mask.
            let _cmp = CmpEQImpl_XMMRegister_ref_XMMRegister_ref(dst, mask);
            rt::check!(_cmp, V8_Fatal, c"dst == mask");
            Assembler::vpternlogd(this as *mut Assembler, dst, src1, src2, 0xca, Assembler::k0, Assembler::kMerging);
            return;
        }
        SharedMacroAssemblerBase::S128SelectPreAvx10(
            this as *mut SharedMacroAssemblerBase,
            dst,
            mask,
            src1,
            src2,
            scratch,
        );
    }

    /// SIMD256
    pub unsafe fn I64x4Mul(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        tmp1: YMMRegister,
        tmp2: YMMRegister,
    ) {
        if UseAvx10_1() {
            Assembler::vpmullq_YMMRegister(this as *mut Assembler, dst, lhs, rhs);
            return;
        }
        // 1. Multiply high dword of each qword of left with right.
        Assembler::vpsrlq_YMMRegister_YMMRegister_u8(this as *mut Assembler, tmp1, lhs, 32);
        Assembler::vpmuludq_YMMRegister(this as *mut Assembler, tmp1, tmp1, rhs);
        // 2. Multiply high dword of each qword of right with left.
        Assembler::vpsrlq_YMMRegister_YMMRegister_u8(this as *mut Assembler, tmp2, rhs, 32);
        Assembler::vpmuludq_YMMRegister(this as *mut Assembler, tmp2, tmp2, lhs);
        // 3. Add 1 and 2, then shift left by 32 (this is the high dword of result).
        Assembler::vpaddq_YMMRegister(this as *mut Assembler, tmp2, tmp2, tmp1);
        Assembler::vpsllq_YMMRegister_YMMRegister_u8(this as *mut Assembler, tmp2, tmp2, 32);
        // 4. Multiply low dwords (this is the low dword of result).
        Assembler::vpmuludq_YMMRegister(this as *mut Assembler, dst, lhs, rhs);
        // 5. Add 3 and 4.
        Assembler::vpaddq_YMMRegister(this as *mut Assembler, dst, dst, tmp2);
    }

    pub unsafe fn I16x16Splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        Assembler::vpbroadcastw_YMMRegister_Operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn I16x16Splat_Register(this: *mut Self, dst: YMMRegister, src: Register) {
        Assembler::vmovd_XMMRegister_Register(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastw_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn I32x8Splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        Assembler::vpbroadcastd_YMMRegister_Operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn I32x8Splat_Register(this: *mut Self, dst: YMMRegister, src: Register) {
        Assembler::vmovd_XMMRegister_Register(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastd_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn I64x4Splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        Assembler::vpbroadcastq_YMMRegister_Operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn I64x4Splat_Register(this: *mut Self, dst: YMMRegister, src: Register) {
        Assembler::vmovq_XMMRegister_Register(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastq_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn I8x32Splat(this: *mut Self, dst: YMMRegister, src: Operand) {
        Assembler::vpbroadcastb_YMMRegister_Operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn I8x32Splat_Register(this: *mut Self, dst: YMMRegister, src: Register) {
        Assembler::vmovd_XMMRegister_Register(this as *mut Assembler, dst.base, src);
        Assembler::vpbroadcastb_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst);
    }

    pub unsafe fn F64x4Splat(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Assembler::vbroadcastsd_XMMRegister(this as *mut Assembler, dst, src);
    }

    pub unsafe fn F32x8Splat(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Assembler::vbroadcastss_YMMRegister_XMMRegister(this as *mut Assembler, dst, src);
    }

    pub unsafe fn F16x8Splat(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Assembler::vcvtps2ph(this as *mut Assembler, dst, src, 0);
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpbroadcastw_XMMRegister_XMMRegister(this as *mut Assembler, dst, dst);
        } else {
            Assembler::vpshuflw_XMMRegister(this as *mut Assembler, dst, dst, 0);
            Assembler::vpunpcklqdq_XMMRegister(this as *mut Assembler, dst, dst, dst);
        }
    }

    pub unsafe fn F64x4Min(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        Assembler::vminpd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vminpd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vorpd_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordpd_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorpd_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vpsrlq_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 13);
        Assembler::vandnpd_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn F64x4Max(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        Assembler::vmaxpd_YMMRegister(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vmaxpd_YMMRegister(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vxorpd_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorpd_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vsubpd_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordpd_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vpsrlq_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 13);
        Assembler::vandnpd_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn F32x8Min(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        Assembler::vminps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vminps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vpsrld_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 10);
        Assembler::vandnps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn F32x8Max(
        this: *mut Self,
        dst: YMMRegister,
        lhs: YMMRegister,
        rhs: YMMRegister,
        scratch: YMMRegister,
    ) {
        Assembler::vmaxps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, lhs, rhs);
        Assembler::vmaxps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, rhs, lhs);
        Assembler::vxorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        Assembler::vcmpunordps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vpsrld_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 10);
        Assembler::vandnps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }
}

pub unsafe fn CanonicalizeF16x8NaNs(
    masm: *mut MacroAssembler,
    dst: XMMRegister,
    value: XMMRegister,
    scratch: XMMRegister,
) {
    Assembler::vpsllw(masm as *mut Assembler, dst, value, 1);
    Assembler::vpsrlw(masm as *mut Assembler, dst, dst, 1);
    Assembler::vpcmpeqw_XMMRegister(masm as *mut Assembler, scratch, scratch, scratch);
    Assembler::vpsrlw(masm as *mut Assembler, scratch, scratch, 11);
    Assembler::vpsllw(masm as *mut Assembler, scratch, scratch, 10);
    Assembler::vpcmpgtw_XMMRegister(masm as *mut Assembler, dst, dst, scratch);
    Assembler::vpor_XMMRegister(masm as *mut Assembler, value, value, dst);
    Assembler::vpsrlw(masm as *mut Assembler, dst, dst, 7);
    Assembler::vpandn_XMMRegister(masm as *mut Assembler, dst, dst, value);
}

impl MacroAssembler {
    pub unsafe fn F16x8Min(
        this: *mut Self,
        dst: YMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        scratch: YMMRegister,
        scratch2: YMMRegister,
    ) {
        if UseAvx10_1() {
            let xdst = dst.base;
            let xscratch = scratch.base;
            let xscratch2 = scratch2.base;
            Assembler::vminph(this as *mut Assembler, xscratch, lhs, rhs);
            Assembler::vminph(this as *mut Assembler, xdst, rhs, lhs);
            Assembler::vpor_XMMRegister(this as *mut Assembler, xscratch, xscratch, xdst);
            CanonicalizeF16x8NaNs(this, xdst, xscratch, xscratch2);
            return;
        }
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, scratch, lhs);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, scratch2, rhs);
        // The minps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform minps in both orders, merge the results, and adjust.
        Assembler::vminps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, scratch, scratch2);
        Assembler::vminps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch2, scratch);
        // Propagate -0's and NaNs, which may be non-canonical.
        Assembler::vorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        // Canonicalize NaNs by quieting and clearing the payload.
        Assembler::vcmpunordps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpsrld_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 10);
        } else {
            let xdst = dst.base;
            let xscratch2 = scratch2.base;
            Assembler::vextractf128(this as *mut Assembler, xscratch2, dst, 1);
            Assembler::vpsrld(this as *mut Assembler, xdst, xdst, 10);
            Assembler::vpsrld(this as *mut Assembler, xscratch2, xscratch2, 10);
            Assembler::vperm2f128(this as *mut Assembler, dst, dst, scratch2, 0x20);
        }
        Assembler::vandnps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.base, dst, 0);
    }

    pub unsafe fn F16x8Max(
        this: *mut Self,
        dst: YMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        scratch: YMMRegister,
        scratch2: YMMRegister,
    ) {
        if UseAvx10_1() {
            let xdst = dst.base;
            let xscratch = scratch.base;
            let xscratch2 = scratch2.base;
            Assembler::vmaxph(this as *mut Assembler, xscratch, lhs, rhs);
            Assembler::vmaxph(this as *mut Assembler, xdst, rhs, lhs);
            Assembler::vpxor_XMMRegister(this as *mut Assembler, xdst, xdst, xscratch);
            Assembler::vpor_XMMRegister(this as *mut Assembler, xscratch, xscratch, xdst);
            Assembler::vsubph(this as *mut Assembler, xscratch, xscratch, xdst);
            CanonicalizeF16x8NaNs(this, xdst, xscratch, xscratch2);
            return;
        }
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, scratch, lhs);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, scratch2, rhs);
        // The maxps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform maxps in both orders, merge the results, and adjust.
        Assembler::vmaxps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, scratch, scratch2);
        Assembler::vmaxps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch2, scratch);
        // Find discrepancies.
        Assembler::vxorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        // Propagate NaNs, which may be non-canonical.
        Assembler::vorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        // Propagate sign discrepancy and (subtle) quiet NaNs.
        Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch, dst);
        // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
        Assembler::vcmpunordps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpsrld_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 10);
        } else {
            let xdst = dst.base;
            let xscratch2 = scratch2.base;
            Assembler::vextractf128(this as *mut Assembler, xscratch2, dst, 1);
            Assembler::vpsrld(this as *mut Assembler, xdst, xdst, 10);
            Assembler::vpsrld(this as *mut Assembler, xscratch2, xscratch2, 10);
            Assembler::vperm2f128(this as *mut Assembler, dst, dst, scratch2, 0x20);
        }
        Assembler::vandnps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.base, dst, 0);
    }

    /// 1. Zero extend 4 packed 32-bit integers in src1 to 4 packed 64-bit integers
    /// in scratch
    /// 2. Zero extend 4 packed 32-bit integers in src2 to 4 packed 64-bit integers
    /// in dst
    /// 3. Multiply packed doubleword integers in scratch with dst, the extended zero
    /// are ignored
    pub unsafe fn I64x4ExtMul(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        Assembler::vpmovzxdq_YMMRegister_XMMRegister(this as *mut Assembler, scratch, src1);
        Assembler::vpmovzxdq_YMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
        if is_signed {
            Assembler::vpmuldq_YMMRegister(this as *mut Assembler, dst, scratch, dst);
        } else {
            Assembler::vpmuludq_YMMRegister(this as *mut Assembler, dst, scratch, dst);
        }
    }

    /// 1. Extend 8 packed 16-bit integers in src1 to 8 packed 32-bit integers in
    /// scratch
    /// 2. Extend 8 packed 16-bit integers in src2 to 8 packed 32-bit integers in dst
    /// 3. Multiply the packed doubleword integers in scratch and dst and store the
    /// low 32 bits of each product in dst.
    pub unsafe fn I32x8ExtMul(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        if is_signed {
            Assembler::vpmovsxwd_YMMRegister_XMMRegister(this as *mut Assembler, scratch, src1);
        } else {
            Assembler::vpmovzxwd_YMMRegister_XMMRegister(this as *mut Assembler, scratch, src1);
        }
        if is_signed {
            Assembler::vpmovsxwd_YMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
        } else {
            Assembler::vpmovzxwd_YMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
        }
        Assembler::vpmulld_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn I16x16ExtMul(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: YMMRegister,
        is_signed: bool,
    ) {
        if is_signed {
            Assembler::vpmovsxbw_YMMRegister_XMMRegister(this as *mut Assembler, scratch, src1);
        } else {
            Assembler::vpmovzxbw_YMMRegister_XMMRegister(this as *mut Assembler, scratch, src1);
        }
        if is_signed {
            Assembler::vpmovsxbw_YMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
        } else {
            Assembler::vpmovzxbw_YMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
        }
        Assembler::vpmullw_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn I32x8ExtAddPairwiseI16x16S(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        Self::Move_XMMRegister_u32(this, scratch.base, 1);
        Assembler::vpbroadcastw_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch);
        // vpmaddwd multiplies signed words in src and op, producing
        // signed doublewords, then adds pairwise.
        // src = |l0|l1|...|l14|l15|
        // dst = |l0*1+l1*1|l2*1+l3*1|...|l14*1+l15*1|
        Assembler::vpmaddwd_YMMRegister(this as *mut Assembler, dst, src, scratch);
    }

    pub unsafe fn I32x8ExtAddPairwiseI16x16U(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        // src = |l0|l1|...l14|l15|
        // scratch = |0|l0|0|l2|...|0|l14|
        Assembler::vpsrld_YMMRegister_YMMRegister_u8(this as *mut Assembler, scratch, src, 16);
        // dst = |0|l1|0|l3|...|0|l15|
        Assembler::vpblendw_YMMRegister_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, src, scratch, 0xAA);
        Assembler::vpaddd_YMMRegister(this as *mut Assembler, dst, dst, scratch);
    }

    pub unsafe fn I16x16ExtAddPairwiseI8x32S(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        Self::Move_XMMRegister_u32(this, scratch.base, 1);
        Assembler::vpbroadcastb_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch);
        // pmaddubsw treats the first operand as unsigned, so scratch here should
        // be first operand
        // src = |l0|l1|...|l34|l35|
        // dst = |l0*1+l1*1|l2*1+l3*1|...|l34*1+l35*1|
        Assembler::vpmaddubsw_YMMRegister(this as *mut Assembler, dst, scratch, src);
    }

    pub unsafe fn I16x16ExtAddPairwiseI8x32U(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch: YMMRegister,
    ) {
        Self::Move_XMMRegister_u32(this, scratch.base, 1);
        Assembler::vpbroadcastb_YMMRegister_YMMRegister(this as *mut Assembler, scratch, scratch);
        Assembler::vpmaddubsw_YMMRegister(this as *mut Assembler, dst, src, scratch);
    }

    pub unsafe fn I32x8SConvertF32x8(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        tmp: YMMRegister,
        scratch: Register,
    ) {
        let int32_overflow_as_float = Self::ExternalReferenceAsOperand_ExternalReference(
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
        Assembler::vcmpeqps_YMMRegister(this as *mut Assembler, tmp, src, src);
        Assembler::vandps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src, tmp);
        Assembler::vcmpgeps_YMMRegister_YMMRegister_Operand(this as *mut Assembler, tmp, src, int32_overflow_as_float);
        Assembler::vcvttps2dq_YMMRegister(this as *mut Assembler, dst, dst);
        Assembler::vpxor_YMMRegister(this as *mut Assembler, dst, dst, tmp);
    }

    pub unsafe fn I16x8SConvertF16x8(
        this: *mut Self,
        dst: YMMRegister,
        src: XMMRegister,
        tmp: YMMRegister,
        scratch: Register,
    ) {
        let op = Self::ExternalReferenceAsOperand_ExternalReference(
            this,
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float(),
            scratch,
        );
        // Convert source f16 to f32.
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, dst, src);
        // Compare it to itself, NaNs are turn to 0s because don't equal to itself.
        Assembler::vcmpeqps_YMMRegister(this as *mut Assembler, tmp, dst, dst);
        // Reset NaNs.
        Assembler::vandps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, tmp);
        // Detect positive Infinity as an overflow above MAX_INT32.
        Assembler::vcmpgeps_YMMRegister_YMMRegister_Operand(this as *mut Assembler, tmp, dst, op);
        // Convert f32 to i32.
        Assembler::vcvttps2dq_YMMRegister(this as *mut Assembler, dst, dst);
        // cvttps2dq sets all out of range lanes to 0x8000'0000,
        // but as soon as source values are result of conversion from f16,
        // and so less than MAX_INT32, only +Infinity is an issue.
        // Convert all infinities to MAX_INT32 and let vpackssdw
        // clamp it to MAX_INT16 later.
        // 0x8000'0000 xor 0xffff'ffff(from 2 steps before) = 0x7fff'ffff (MAX_INT32)
        Assembler::vxorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, tmp);
        // We now have 8 i32 values in {dst}: 4 in the lower 128 bits and 4 in the
        // upper 128 bits. Extract the upper 128 bits into {xtmp} and pack all 8
        // values into {xdst} as saturated i16s.
        let xdst = dst.base;
        let xtmp = tmp.base;
        Assembler::vextractf128(this as *mut Assembler, xtmp, dst, 1);
        Assembler::vpackssdw_XMMRegister(this as *mut Assembler, xdst, xdst, xtmp);
    }

    pub unsafe fn I16x8TruncF16x8U(this: *mut Self, dst: YMMRegister, src: XMMRegister, tmp: YMMRegister) {
        let op = Self::ExternalReferenceAsOperand_ExternalReference(
            this,
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float(),
            kScratchRegister,
        );
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, dst, src);
        // NAN->0, negative->0.
        Assembler::vxorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, tmp, tmp, tmp);
        Assembler::vmaxps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, tmp);
        // Detect positive Infinity as an overflow above MAX_INT32.
        Assembler::vcmpgeps_YMMRegister_YMMRegister_Operand(this as *mut Assembler, tmp, dst, op);
        // Convert to int.
        Assembler::vcvttps2dq_YMMRegister(this as *mut Assembler, dst, dst);
        // cvttps2dq sets all out of range lanes to 0x8000'0000,
        // but as soon as source values are result of conversion from f16,
        // and so less than MAX_INT32, only +Infinity is an issue.
        // Convert all infinities to MAX_INT32 and let vpackusdw
        // clamp it to MAX_INT16 later.
        // 0x8000'0000 xor 0xffff'ffff(from 2 steps before) = 0x7fff'ffff (MAX_INT32)
        Assembler::vxorps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, tmp);
        let xdst = dst.base;
        let xtmp = tmp.base;
        Assembler::vextractf128(this as *mut Assembler, xtmp, dst, 1);
        Assembler::vpackusdw_XMMRegister(this as *mut Assembler, xdst, xdst, xtmp);
    }

    pub unsafe fn F16x8SConvertI16x8(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: YMMRegister) {
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpmovsxwd_YMMRegister_XMMRegister(this as *mut Assembler, tmp, src);
        } else {
            let xtmp = tmp.base;
            Assembler::vpshufd_XMMRegister(this as *mut Assembler, xtmp, src, 0x4E);
            Assembler::vpmovsxwd_XMMRegister(this as *mut Assembler, dst, src);
            Assembler::vpmovsxwd_XMMRegister(this as *mut Assembler, xtmp, xtmp);
            Assembler::vperm2f128(
                this as *mut Assembler,
                tmp,
                YMMRegister::from_code(dst.base.code() as i32),
                tmp,
                0x20,
            );
        }
        Assembler::vcvtdq2ps_YMMRegister_YMMRegister(this as *mut Assembler, tmp, tmp);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst, tmp, 0);
    }

    pub unsafe fn F16x8UConvertI16x8(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: YMMRegister) {
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpmovzxwd_YMMRegister_XMMRegister(this as *mut Assembler, tmp, src);
        } else {
            let xtmp = tmp.base;
            Assembler::vpshufd_XMMRegister(this as *mut Assembler, xtmp, src, 0x4E);
            Assembler::vpmovzxwd_XMMRegister(this as *mut Assembler, dst, src);
            Assembler::vpmovzxwd_XMMRegister(this as *mut Assembler, xtmp, xtmp);
            Assembler::vperm2f128(
                this as *mut Assembler,
                tmp,
                YMMRegister::from_code(dst.base.code() as i32),
                tmp,
                0x20,
            );
        }
        Assembler::vcvtdq2ps_YMMRegister_YMMRegister(this as *mut Assembler, tmp, tmp);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst, tmp, 0);
    }

    pub unsafe fn F16x8Qfma(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: YMMRegister,
        tmp2: YMMRegister,
    ) {
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, tmp, src1);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, tmp2, src2);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, dst, src3);
        if CpuFeatures::IsSupported(FMA3) {
            Assembler::vfmadd231ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, tmp, tmp2);
        } else {
            Assembler::vmulps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, tmp, tmp, tmp2);
            Assembler::vaddps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, tmp, dst);
        }
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.base, dst, 0);
    }

    pub unsafe fn F16x8Qfms(
        this: *mut Self,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: YMMRegister,
        tmp2: YMMRegister,
    ) {
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, tmp, src1);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, tmp2, src2);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, dst, src3);
        if CpuFeatures::IsSupported(FMA3) {
            Assembler::vfnmadd231ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, tmp, tmp2);
        } else {
            Assembler::vmulps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, tmp, tmp, tmp2);
            Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, dst, tmp);
        }
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.base, dst, 0);
    }

    pub unsafe fn F32x8Qfma(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.base.op_eq(src1.base.base) {
                Assembler::vfmadd132ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.op_eq(src2.base.base) {
                Assembler::vfmadd213ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.op_eq(src3.base.base) {
                Assembler::vfmadd231ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_YMMRegister_YMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulps_XMMRegister(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.op_ne(src3.base.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::addps_XMMRegister(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn F32x8Qfms(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.base.op_eq(src1.base.base) {
                Assembler::vfnmadd132ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.op_eq(src2.base.base) {
                Assembler::vfnmadd213ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.op_eq(src3.base.base) {
                Assembler::vfnmadd231ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_YMMRegister_YMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213ps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulps_XMMRegister(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.op_ne(src3.base.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::subps_XMMRegister(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn F64x4Qfma(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.base.op_eq(src1.base.base) {
                Assembler::vfmadd132pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.op_eq(src2.base.base) {
                Assembler::vfmadd213pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.op_eq(src3.base.base) {
                Assembler::vfmadd231pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_YMMRegister_YMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulpd_YMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddpd_YMMRegister(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulpd_XMMRegister(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.op_ne(src3.base.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::addpd_XMMRegister(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn F64x4Qfms(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        tmp: YMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.base.op_eq(src1.base.base) {
                Assembler::vfnmadd132pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.base.op_eq(src2.base.base) {
                Assembler::vfnmadd213pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.base.op_eq(src3.base.base) {
                Assembler::vfnmadd231pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_YMMRegister_YMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213pd_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulpd_YMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubpd_YMMRegister(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp.base, src1.base);
            Assembler::mulpd_XMMRegister(this as *mut Assembler, tmp.base, src2.base);
            if dst.base.base.op_ne(src3.base.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.base, src3.base);
            }
            Assembler::subpd_XMMRegister(this as *mut Assembler, dst.base, tmp.base);
        }
    }

    pub unsafe fn I32x8DotI8x32I7x32AddS(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        src3: YMMRegister,
        scratch: YMMRegister,
        splat_reg: YMMRegister,
    ) {
        // It's guaranteed in instruction selector
        if CpuFeatures::IsSupported(AVX_VNNI_INT8) {
            Assembler::vpdpbssd_YMMRegister(this as *mut Assembler, dst, src2, src1);
            return;
        } else if CpuFeatures::IsSupported(AVX_VNNI) {
            Assembler::vpdpbusd_YMMRegister(this as *mut Assembler, dst, src2, src1);
            return;
        }
        // splat_reg = i16x16.splat(1)
        Assembler::vpcmpeqd_YMMRegister(this as *mut Assembler, splat_reg, splat_reg, splat_reg);
        Assembler::vpsrlw_YMMRegister_YMMRegister_u8(this as *mut Assembler, splat_reg, splat_reg, 15);
        Assembler::vpmaddubsw_YMMRegister(this as *mut Assembler, scratch, src2, src1);
        Assembler::vpmaddwd_YMMRegister(this as *mut Assembler, scratch, splat_reg, scratch);
        Assembler::vpaddd_YMMRegister(this as *mut Assembler, dst, src3, scratch);
    }

    pub unsafe fn I32x8TruncF32x8U(
        this: *mut Self,
        dst: YMMRegister,
        src: YMMRegister,
        scratch1: YMMRegister,
        scratch2: YMMRegister,
    ) {
        // NAN->0, negative->0.
        Assembler::vpxor_YMMRegister(this as *mut Assembler, scratch1, scratch1, scratch1);
        Assembler::vmaxps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, dst, src, scratch1);
        // scratch1: float representation of max_signed.
        Assembler::vpcmpeqd_YMMRegister(this as *mut Assembler, scratch1, scratch1, scratch1);
        Assembler::vpsrld_YMMRegister_YMMRegister_u8(this as *mut Assembler, scratch1, scratch1, 1); // 0x7fffffff
        Assembler::vcvtdq2ps_YMMRegister_YMMRegister(this as *mut Assembler, scratch1, scratch1); // 0x4f000000
        // scratch2: convert (src-max_signed).
        // Set positive overflow lanes to 0x7FFFFFFF.
        // Set negative lanes to 0.
        Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch2, dst, scratch1);
        Assembler::vcmpleps_YMMRegister_YMMRegister_YMMRegister(this as *mut Assembler, scratch1, scratch1, scratch2);
        Assembler::vcvttps2dq_YMMRegister(this as *mut Assembler, scratch2, scratch2);
        Assembler::vpxor_YMMRegister(this as *mut Assembler, scratch2, scratch2, scratch1);
        Assembler::vpxor_YMMRegister(this as *mut Assembler, scratch1, scratch1, scratch1);
        Assembler::vpmaxsd_YMMRegister(this as *mut Assembler, scratch2, scratch2, scratch1);
        // Convert to int. Overflow lanes above max_signed will be 0x80000000.
        Assembler::vcvttps2dq_YMMRegister(this as *mut Assembler, dst, dst);
        // Add (src-max_signed) for overflow lanes.
        Assembler::vpaddd_YMMRegister(this as *mut Assembler, dst, dst, scratch2);
    }

    pub unsafe fn Negpd(this: *mut Self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        if dst.base.base.op_eq(src.base.base) {
            Assembler::vpcmpeqq_YMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpsllq_YMMRegister_YMMRegister_u8(this as *mut Assembler, scratch, scratch, 63);
            Assembler::vpxor_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::vpcmpeqq_YMMRegister(this as *mut Assembler, dst, dst, dst);
            Assembler::vpsllq_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 63);
            Assembler::vpxor_YMMRegister(this as *mut Assembler, dst, dst, src);
        }
    }

    pub unsafe fn Negps(this: *mut Self, dst: YMMRegister, src: YMMRegister, scratch: YMMRegister) {
        if dst.base.base.op_eq(src.base.base) {
            Assembler::vpcmpeqd_YMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpslld_YMMRegister_YMMRegister_u8(this as *mut Assembler, scratch, scratch, 31);
            Assembler::vpxor_YMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::vpcmpeqd_YMMRegister(this as *mut Assembler, dst, dst, dst);
            Assembler::vpslld_YMMRegister_YMMRegister_u8(this as *mut Assembler, dst, dst, 31);
            Assembler::vpxor_YMMRegister(this as *mut Assembler, dst, dst, src);
        }
    }

    // ---------------------------------------------------------------------------
    // Conversions between tagged smi values and non-tagged integer values.

    /// Tag an word-size value. The result must be known to be a valid smi value.
    pub unsafe fn SmiTag(this: *mut Self, reg: Register) {
        const { assert!(kSmiTag == 0) };
        Assembler::addl_Register_Register(this as *mut Assembler, reg, reg);
    }

    /// Requires dst != src
    pub unsafe fn SmiTag_Register(this: *mut Self, dst: Register, src: Register) {
        if dst.base.op_ne(src.base) {
            Assembler::movl_Register_Register(this as *mut Assembler, dst, src);
        }
        Self::SmiTag(this, dst);
    }

    /// Convert smi to word-size sign-extended value.
    pub unsafe fn SmiUntag(this: *mut Self, reg: Register) {
        const { assert!(kSmiTag == 0) };
        // TODO(v8:7703): Is there a way to avoid this sign extension when pointer
        // compression is enabled?
        Assembler::sarl_Register(this as *mut Assembler, reg, Immediate::new(Self::kSmiShift));
        Assembler::movsxlq_Register(this as *mut Assembler, reg, reg);
    }

    pub unsafe fn SmiUntagUnsigned(this: *mut Self, reg: Register) {
        const { assert!(kSmiTag == 0) };
        // This check doesn't make sense for sandbox testing since this value
        // might be legitimately corrupted.
        Assembler::shrl_Register(this as *mut Assembler, reg, Immediate::new(Self::kSmiShift));
    }

    /// Requires dst != src
    pub unsafe fn SmiUntag_Register(this: *mut Self, dst: Register, src: Register) {
        Assembler::movsxlq_Register(this as *mut Assembler, dst, src);
        // TODO(v8:7703): Call SmiUntag(reg) if we can find a way to avoid the extra
        // mov when pointer compression is enabled.
        const { assert!(kSmiTag == 0) };
        Assembler::sarq_Register(this as *mut Assembler, dst, Immediate::new(Self::kSmiShift));
    }

    pub unsafe fn SmiUntag_Operand(this: *mut Self, dst: Register, src: Operand) {
        if SmiValuesAre32Bits() {
            // Sign extend to 64-bit.
            Assembler::movsxlq(this as *mut Assembler, dst, {
                rt::local!(v_1, Operand);
                Operand::ctor(v_1, src, Self::kSmiShift / kBitsPerByte);
                *v_1
            });
        } else {
            Assembler::movsxlq(this as *mut Assembler, dst, src);
            Assembler::sarq_Register(this as *mut Assembler, dst, Immediate::new(Self::kSmiShift));
        }
    }

    pub unsafe fn SmiUntagUnsigned_Operand(this: *mut Self, dst: Register, src: Operand) {
        if SmiValuesAre32Bits() {
            // Zero extend to 64-bit.
            Assembler::movl_Register_Operand(this as *mut Assembler, dst, {
                rt::local!(v_1, Operand);
                Operand::ctor(v_1, src, Self::kSmiShift / kBitsPerByte);
                *v_1
            });
        } else {
            Assembler::movl_Register_Operand(this as *mut Assembler, dst, src);
            // This check doesn't make sense for sandbox testing since this value
            // might be legitimately corrupted.
            Assembler::shrl_Register(this as *mut Assembler, dst, Immediate::new(Self::kSmiShift));
        }
    }

    /// Convert smi to 32-bit value.
    pub unsafe fn SmiToInt32(this: *mut Self, reg: Register) {
        const { assert!(kSmiTag == 0) };
        Assembler::sarl_Register(this as *mut Assembler, reg, Immediate::new(Self::kSmiShift));
    }

    pub unsafe fn SmiToInt32_Register(this: *mut Self, dst: Register, src: Register) {
        if dst.base.op_ne(src.base) {
            Assembler::mov_tagged_Register_Register(this as *mut Assembler, dst, src);
        }
        Self::SmiToInt32(this, dst);
    }

    /// Simple comparison of smis.  Both sides must be known smis to use these,
    /// otherwise use Cmp.
    pub unsafe fn SmiCompare_Register_Register(this: *mut Self, smi1: Register, smi2: Register) {
        Assembler::cmp_tagged_Register_Register(this as *mut Assembler, smi1, smi2);
    }

    pub unsafe fn SmiCompare_Register_Tagged_Smi(this: *mut Self, dst: Register, src: Tagged_Smi) {
        Self::Cmp_Tagged_Smi(this, dst, src);
    }

    pub unsafe fn Cmp_Tagged_Smi(this: *mut Self, dst: Register, src: Tagged_Smi) {
        if src.value() == 0 {
            Assembler::test_tagged_Register_Register(this as *mut Assembler, dst, dst);
        } else {
            Assembler::cmp_tagged_Register_Immediate(this as *mut Assembler, dst, Immediate::new_Tagged_Smi(src));
        }
    }

    pub unsafe fn SmiCompare_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        Assembler::cmp_tagged_Register_Operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn SmiCompare(this: *mut Self, dst: Operand, src: Register) {
        Assembler::cmp_tagged_Operand_Register(this as *mut Assembler, dst, src);
    }

    pub unsafe fn SmiCompare_Tagged_Smi(this: *mut Self, dst: Operand, src: Tagged_Smi) {
        if SmiValuesAre32Bits() {
            Assembler::cmpl_Operand_Immediate(
                this as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor(v_1, dst, Self::kSmiShift / kBitsPerByte);
                    *v_1
                },
                Immediate::new(src.value()),
            );
        } else {
            Assembler::cmpl_Operand_Immediate(this as *mut Assembler, dst, Immediate::new_Tagged_Smi(src));
        }
    }

    pub unsafe fn Cmp_Operand_Tagged_Smi(this: *mut Self, dst: Operand, src: Tagged_Smi) {
        // The Operand cannot use the smi register.
        let smi_reg = Self::GetSmiConstant(this, src);
        Assembler::cmp_tagged_Operand_Register(this as *mut Assembler, dst, smi_reg);
    }

    /// This can be used in testing to ensure we never rely on what is in the
    /// unused smi bits.
    pub unsafe fn ClobberDecompressedSmiBits(this: *mut Self, src: Register) {
        Assembler::rolq_Register(
            this as *mut Assembler,
            src,
            Immediate::new(MacroAssembler_ClobberDecompressedSmiBits_rot_to_unused),
        );
        Assembler::xorq_Register_Immediate(
            this as *mut Assembler,
            src,
            Immediate::new(MacroAssembler_ClobberDecompressedSmiBits_clobber_mask as i32),
        );
        Assembler::rorq_Register(
            this as *mut Assembler,
            src,
            Immediate::new(MacroAssembler_ClobberDecompressedSmiBits_rot_to_unused),
        );
    }
}

pub const MacroAssembler_ClobberDecompressedSmiBits_clobber_mask: u32 = 0x515151;

pub const MacroAssembler_ClobberDecompressedSmiBits_rot_to_unused: i32 =
    64 - kSmiShiftSize - kSmiTagSize - kSmiValueSize;

impl MacroAssembler {
    /// Functions performing a check on a known or potential smi. Returns
    /// a condition that is satisfied if the check is successful.
    pub unsafe fn CheckSmi_Register(this: *mut Self, src: Register) -> Condition {
        const { assert!(kSmiTag == 0) };
        Assembler::testb_Register_Immediate(this as *mut Assembler, src, Immediate::new(kSmiTagMask as i32));
        zero
    }

    pub unsafe fn CheckSmi(this: *mut Self, src: Operand) -> Condition {
        const { assert!(kSmiTag == 0) };
        Assembler::testb_Immediate(this as *mut Assembler, src, Immediate::new(kSmiTagMask as i32));
        zero
    }

    // Test-and-jump functions. Typically combines a check function
    // above with a conditional jump.

    /// Jump to label if the value is a tagged smi.
    pub unsafe fn JumpIfSmi(this: *mut Self, src: Register, on_smi: *mut Label, near_jump: Label_Distance) {
        let smi = Self::CheckSmi_Register(this, src);
        Assembler::j_Label_ptr(this as *mut Assembler, smi, on_smi, near_jump);
    }

    /// Jump to label if the value is not a tagged smi.
    pub unsafe fn JumpIfNotSmi_Register(
        this: *mut Self,
        src: Register,
        on_not_smi: *mut Label,
        near_jump: Label_Distance,
    ) {
        let smi = Self::CheckSmi_Register(this, src);
        Assembler::j_Label_ptr(this as *mut Assembler, NegateCondition(smi), on_not_smi, near_jump);
    }

    /// Jump to label if the value is not a tagged smi.
    pub unsafe fn JumpIfNotSmi(this: *mut Self, src: Operand, on_not_smi: *mut Label, near_jump: Label_Distance) {
        let smi = Self::CheckSmi(this, src);
        Assembler::j_Label_ptr(this as *mut Assembler, NegateCondition(smi), on_not_smi, near_jump);
    }

    // Operations on tagged smi values.

    // Smis represent a subset of integers. The subset is always equivalent to
    // a two's complement interpretation of a fixed number of bits.

    /// Add an integer constant to a tagged smi, giving a tagged smi as result.
    /// No overflow testing on the result is done.
    pub unsafe fn SmiAddConstant(this: *mut Self, dst: Operand, constant: Tagged_Smi) {
        if constant.value() != 0 {
            if SmiValuesAre32Bits() {
                Assembler::addl_Operand_Immediate(
                    this as *mut Assembler,
                    {
                        rt::local!(v_1, Operand);
                        Operand::ctor(v_1, dst, Self::kSmiShift / kBitsPerByte);
                        *v_1
                    },
                    Immediate::new(constant.value()),
                );
            } else if kTaggedSize == kInt64Size {
                // Sign-extend value after addition
                Assembler::movl_Register_Operand(this as *mut Assembler, kScratchRegister, dst);
                Assembler::addl_Register_Immediate(
                    this as *mut Assembler,
                    kScratchRegister,
                    Immediate::new_Tagged_Smi(constant),
                );
                Assembler::movsxlq_Register(this as *mut Assembler, kScratchRegister, kScratchRegister);
                Assembler::movq_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
            } else {
                Assembler::addl_Operand_Immediate(this as *mut Assembler, dst, Immediate::new_Tagged_Smi(constant));
            }
        }
    }

    // Specialized operations

    /// Converts, if necessary, a smi to a combination of number and
    /// multiplier to be used as a scaled index.
    /// The src register contains a *positive* smi value. The shift is the
    /// power of two to multiply the index value by (e.g. to index by
    /// smi-value * kSystemPointerSize, pass the smi and kSystemPointerSizeLog2).
    /// The returned index register may be either src or dst, depending
    /// on what is most efficient. If src and dst are different registers,
    /// src is always unchanged.
    pub unsafe fn SmiToIndex(this: *mut Self, dst: Register, src: Register, shift: i32) -> SmiIndex {
        if SmiValuesAre32Bits() {
            // There is a possible optimization if shift is in the range 60-63, but that
            // will (and must) never happen.
            if dst.base.op_ne(src.base) {
                Assembler::movq_Register_Register(this as *mut Assembler, dst, src);
            }
            if shift < Self::kSmiShift {
                Assembler::sarq_Register(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(Self::kSmiShift.wrapping_sub(shift)),
                );
            } else {
                Assembler::shlq_Register(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(shift.wrapping_sub(Self::kSmiShift)),
                );
            }
            SmiIndex::new(dst, times_1)
        } else {
            // We have to sign extend the index register to 64-bit as the SMI might
            // be negative.
            Assembler::movsxlq_Register(this as *mut Assembler, dst, src);
            if shift < Self::kSmiShift {
                Assembler::sarq_Register(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(Self::kSmiShift.wrapping_sub(shift)),
                );
            } else if shift != Self::kSmiShift {
                if shift.wrapping_sub(Self::kSmiShift) <= times_8 as i32 {
                    return SmiIndex::new(dst, shift.wrapping_sub(Self::kSmiShift) as ScaleFactor);
                }
                Assembler::shlq_Register(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(shift.wrapping_sub(Self::kSmiShift)),
                );
            }
            SmiIndex::new(dst, times_1)
        }
    }

    /// Caution: if {reg} is a 32-bit negative int, it should be sign-extended to
    /// 64-bit before calling this function.
    pub unsafe fn Switch(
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
            Assembler::subq_Register_Immediate(this as *mut Assembler, reg, Immediate::new(case_value_base));
        }
        Assembler::cmpq_Register_Immediate(this as *mut Assembler, reg, Immediate::new(num_labels));
        Assembler::j_Label_ptr(this as *mut Assembler, above_equal, &raw mut fallthrough, Label::kFar);
        Assembler::leaq_Register_Operand(this as *mut Assembler, table, Operand::new(&raw mut jump_table, 0));
        Assembler::jmp(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, table, reg, times_8, 0);
                *v_1
            },
            false,
        );
        // Emit the jump table inline, under the assumption that it's not too big.
        Assembler::Align(this as *mut Assembler, kSystemPointerSize);
        Assembler::bind(this as *mut Assembler, &raw mut jump_table);
        for i in 0..num_labels {
            Assembler::dq_Label_ptr(this as *mut Assembler, *labels.offset(i as isize));
        }
        Assembler::bind(this as *mut Assembler, &raw mut fallthrough);
    }

    pub unsafe fn Push_Tagged_Smi(this: *mut Self, source: Tagged_Smi) {
        let smi = source.base.ptr() as isize;
        if is_int32(smi) {
            Self::Push_Immediate(this, Immediate::new(smi as i32));
            return;
        }
        let first_byte_set = (CountTrailingZeros64(smi as usize) / 8) as i32;
        let last_byte_set = (63u32.wrapping_sub(CountLeadingZeros64(smi as usize)) / 8) as i32;
        if first_byte_set == last_byte_set {
            // This sequence has only 7 bytes, compared to the 12 bytes below.
            Self::Push_Immediate(this, Immediate::new(0));
            Assembler::movb_Immediate(
                this as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, first_byte_set);
                    *v_1
                },
                Immediate::new(smi.wrapping_shr(8i32.wrapping_mul(first_byte_set) as u32) as i8 as i32),
            );
            return;
        }
        let constant = Self::GetSmiConstant(this, source);
        Self::Push_Register(this, constant);
    }

    // ----------------------------------------------------------------------------

    pub unsafe fn Move_Register_Tagged_Smi(this: *mut Self, dst: Register, source: Tagged_Smi) {
        const { assert!(kSmiTag == 0) };
        let value = source.value();
        if value == 0 {
            Assembler::xorl_Register_Register(this as *mut Assembler, dst, dst);
        } else if SmiValuesAre32Bits() {
            Self::Move_Register_usize_Mode(this, dst, source.base.ptr(), RelocInfo::NO_INFO);
        } else {
            let uvalue = source.base.ptr() as u32;
            Self::Move_Register_isize(this, dst, uvalue as isize);
        }
    }

    pub unsafe fn Move(this: *mut Self, dst: Operand, x: isize) {
        if is_int32(x) {
            Assembler::movq_Operand_Immediate(this as *mut Assembler, dst, Immediate::new(x as i32));
        } else {
            Self::Move_Register_isize(this, kScratchRegister, x);
            Assembler::movq_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
        }
    }

    pub unsafe fn Move_Register_ExternalReference(this: *mut Self, dst: Register, ext: ExternalReference) {
        // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
        // non-isolate-independent code. In many cases it might be cheaper than
        // embedding the relocatable value.
        if MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase) {
            if ext.IsIsolateFieldId() {
                Assembler::leaq_Register_Operand(this as *mut Assembler, dst, {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(
                        v_1,
                        kRootRegister,
                        ExternalReference::offset_from_root_register(&raw const ext),
                    );
                    *v_1
                });
                return;
            } else if (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code {
                MacroAssemblerBase::IndirectLoadExternalReference(this as *mut MacroAssemblerBase, dst, ext);
                return;
            }
        }
        // External references should not get created with IDs if
        // `!root_array_available()`.
        rt::check!(!ext.IsIsolateFieldId(), V8_Fatal, c"!ext.IsIsolateFieldId()");
        Assembler::movq_Register_Immediate64(
            this as *mut Assembler,
            dst,
            Immediate64::new_usize(ExternalReference::address(&raw const ext), RelocInfo::EXTERNAL_REFERENCE),
        );
    }

    /// Move if the registers are not identical.
    pub unsafe fn Move_Register_Register(this: *mut Self, dst: Register, src: Register) {
        if dst.base.op_ne(src.base) {
            Assembler::movq_Register_Register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Move_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        Assembler::movq_Register_Operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn Move_Register_Immediate(this: *mut Self, dst: Register, src: Immediate) {
        if src.rmode() == RelocInfo::NO_INFO {
            Self::Move_Register_isize(this, dst, src.value() as isize);
        } else {
            Assembler::movl_Register_Immediate(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Move_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.op_ne(src.base) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    /// Move src0 to dst0 and src1 to dst1, handling possible overlaps.
    pub unsafe fn MovePair(this: *mut Self, dst0: Register, src0: Register, dst1: Register, src1: Register) {
        if dst0.base.op_ne(src1.base) {
            // Normal case: Writing to dst0 does not destroy src1.
            Self::Move_Register_Register(this, dst0, src0);
            Self::Move_Register_Register(this, dst1, src1);
        } else if dst1.base.op_ne(src0.base) {
            // Only dst0 and src1 are the same register,
            // but writing to dst1 does not destroy src0.
            Self::Move_Register_Register(this, dst1, src1);
            Self::Move_Register_Register(this, dst0, src0);
        } else {
            // dst0 == src1, and dst1 == src0, a swap is required:
            // dst0 \/ src0
            // dst1 /\ src1
            Assembler::xchgq_Register_Register(this as *mut Assembler, dst0, dst1);
        }
    }

    pub unsafe fn MoveNumber(this: *mut Self, dst: Register, value: f64) {
        let mut smi: i32 = 0;
        if DoubleToSmiInteger(value, &raw mut smi) {
            Self::Move_Register_Tagged_Smi(this, dst, Smi::FromInt(smi));
        } else {
            Assembler::movq_heap_number(this as *mut Assembler, dst, value);
        }
    }

    pub unsafe fn Move_XMMRegister_u32(this: *mut Self, dst: XMMRegister, src: u32) {
        if src == 0 {
            SharedMacroAssemblerBase::Xorps_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, dst);
        } else {
            let nlz = CountLeadingZeros_u32_32(src);
            let ntz = CountTrailingZeros_u32_32(src);
            let pop = CountPopulation_u32(src);
            if pop.wrapping_add(ntz).wrapping_add(nlz) == 32 {
                SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    dst,
                );
                if ntz != 0 {
                    SharedMacroAssemblerBase::Pslld_XMMRegister_u8(
                        this as *mut SharedMacroAssemblerBase,
                        dst,
                        ntz.wrapping_add(nlz) as u8,
                    );
                }
                if nlz != 0 {
                    SharedMacroAssemblerBase::Psrld_XMMRegister_u8(
                        this as *mut SharedMacroAssemblerBase,
                        dst,
                        nlz as u8,
                    );
                }
            } else {
                Assembler::movl_Register_Immediate(
                    this as *mut Assembler,
                    kScratchRegister,
                    Immediate::new(src as i32),
                );
                SharedMacroAssemblerBase::Movd_XMMRegister_Register(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    kScratchRegister,
                );
            }
        }
    }

    pub unsafe fn Move_XMMRegister_usize(this: *mut Self, dst: XMMRegister, src: usize) {
        if src == 0 {
            SharedMacroAssemblerBase::Xorpd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, dst);
        } else {
            let nlz = CountLeadingZeros_usize_64(src);
            let ntz = CountTrailingZeros_usize_64(src);
            let pop = CountPopulation_usize(src);
            if pop.wrapping_add(ntz).wrapping_add(nlz) == 64 {
                SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    dst,
                );
                if ntz != 0 {
                    SharedMacroAssemblerBase::Psllq_XMMRegister_u8(
                        this as *mut SharedMacroAssemblerBase,
                        dst,
                        ntz.wrapping_add(nlz) as u8,
                    );
                }
                if nlz != 0 {
                    SharedMacroAssemblerBase::Psrlq_XMMRegister_u8(
                        this as *mut SharedMacroAssemblerBase,
                        dst,
                        nlz as u8,
                    );
                }
            } else {
                let lower = src as u32;
                let upper = (src >> 32) as u32;
                if upper == 0 {
                    Self::Move_XMMRegister_u32(this, dst, lower);
                } else {
                    Assembler::movq_usize(this as *mut Assembler, kScratchRegister, src);
                    Self::Movq_XMMRegister(this, dst, kScratchRegister);
                }
            }
        }
    }

    pub unsafe fn Move_XMMRegister_usize_usize(this: *mut Self, dst: XMMRegister, high: usize, low: usize) {
        if high == low {
            Self::Move_XMMRegister_usize(this, dst, low);
            SharedMacroAssemblerBase::Punpcklqdq_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst,
                dst,
            );
            return;
        }
        Self::Move_XMMRegister_usize(this, dst, low);
        Assembler::movq_usize(this as *mut Assembler, kScratchRegister, high);
        Self::Pinsrq_Register(this, dst, dst, kScratchRegister, 1, std::ptr::null_mut::<u32>());
    }

    // ---------------------------------------------------------------------------
    // Macro instructions.

    // ----------------------------------------------------------------------------

    pub unsafe fn Cmp_Handle_Object(this: *mut Self, dst: Register, source: Handle<Object>) {
        if IsSmi_Tagged_Object(source.internal_op_deref_const_2e33d()) {
            Self::Cmp_Tagged_Smi(
                this,
                dst,
                Cast_Smi_Object_Tagged(source.internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()),
            );
        } else if (*(this as *mut MacroAssemblerBase)).root_array_available_
            && (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
            // non-isolate-independent code. In many cases it might be cheaper than
            // embedding the relocatable value.
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            MacroAssemblerBase::IndirectLoadConstant(
                this as *mut MacroAssemblerBase,
                kScratchRegister,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            Assembler::cmp_tagged_Register_Register(this as *mut Assembler, dst, kScratchRegister);
        } else {
            let index = AssemblerBase::AddEmbeddedObject(
                this as *mut AssemblerBase,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            Assembler::cmpl_Register_Immediate(
                this as *mut Assembler,
                dst,
                Immediate::new_Mode(index as i32, RelocInfo::COMPRESSED_EMBEDDED_OBJECT),
            );
        }
    }

    pub unsafe fn Cmp_Operand_Handle_Object(this: *mut Self, dst: Operand, source: Handle<Object>) {
        if IsSmi_Tagged_Object(source.internal_op_deref_const_2e33d()) {
            Self::Cmp_Operand_Tagged_Smi(
                this,
                dst,
                Cast_Smi_Object_Tagged(source.internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()),
            );
        } else if (*(this as *mut MacroAssemblerBase)).root_array_available_
            && (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
            // non-isolate-independent code. In many cases it might be cheaper than
            // embedding the relocatable value.
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            MacroAssemblerBase::IndirectLoadConstant(
                this as *mut MacroAssemblerBase,
                kScratchRegister,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            Assembler::cmp_tagged_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
        } else {
            let index = AssemblerBase::AddEmbeddedObject(
                this as *mut AssemblerBase,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            Assembler::cmpl_Operand_Immediate(
                this as *mut Assembler,
                dst,
                Immediate::new_Mode(index as i32, RelocInfo::COMPRESSED_EMBEDDED_OBJECT),
            );
        }
    }

    /// Checks if value is in range [lower_limit, higher_limit] using a single
    /// comparison. Flags CF=1 or ZF=1 indicate the value is in the range
    /// (condition below_equal).
    pub unsafe fn CompareRange(this: *mut Self, value: Register, lower_limit: u32, higher_limit: u32) {
        if lower_limit != 0 {
            Assembler::leal_Register_Operand(this as *mut Assembler, kScratchRegister, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, value, 0u32.wrapping_sub(lower_limit) as i32);
                *v_1
            });
            Assembler::cmpl_Register_Immediate(
                this as *mut Assembler,
                kScratchRegister,
                Immediate::new(higher_limit.wrapping_sub(lower_limit) as i32),
            );
        } else {
            Assembler::cmpl_Register_Immediate(this as *mut Assembler, value, Immediate::new(higher_limit as i32));
        }
    }

    pub unsafe fn JumpIfIsInRange(
        this: *mut Self,
        value: Register,
        lower_limit: u32,
        higher_limit: u32,
        on_in_range: *mut Label,
        near_jump: Label_Distance,
    ) {
        Self::CompareRange(this, value, lower_limit, higher_limit);
        Assembler::j_Label_ptr(this as *mut Assembler, below_equal, on_in_range, near_jump);
    }

    pub unsafe fn Push_Handle_HeapObject(this: *mut Self, source: Handle<HeapObject>) {
        Self::Move_Register_Handle_HeapObject_Mode(this, kScratchRegister, source, RelocInfo::FULL_EMBEDDED_OBJECT);
        Self::Push_Register(this, kScratchRegister);
    }

    /// `array` points to the first element (the lowest address).
    /// `array` and `size` are not modified.
    pub unsafe fn PushArray(
        this: *mut Self,
        array: Register,
        size: Register,
        scratch: Register,
        order: MacroAssembler_PushArrayOrder,
    ) {
        let counter = scratch;
        let mut loop_ = Label::new();
        let mut entry = Label::new();
        if order == macro_assembler_push_array_order::kReverse {
            Self::Move_Register_isize(this, counter, 0);
            Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut entry, Label::kFar);
            Assembler::bind(this as *mut Assembler, &raw mut loop_);
            Self::Push(this, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, array, counter, times_system_pointer_size, 0);
                *v_1
            });
            Assembler::incq_Register(this as *mut Assembler, counter);
            Assembler::bind(this as *mut Assembler, &raw mut entry);
            Assembler::cmpq_Register_Register(this as *mut Assembler, counter, size);
            Assembler::j_Label_ptr(this as *mut Assembler, less, &raw mut loop_, Label::kNear);
        } else {
            Assembler::movq_Register_Register(this as *mut Assembler, counter, size);
            Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut entry, Label::kFar);
            Assembler::bind(this as *mut Assembler, &raw mut loop_);
            Self::Push(this, {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_2, array, counter, times_system_pointer_size, 0);
                *v_2
            });
            Assembler::bind(this as *mut Assembler, &raw mut entry);
            Assembler::decq_Register(this as *mut Assembler, counter);
            Assembler::j_Label_ptr(this as *mut Assembler, greater_equal, &raw mut loop_, Label::kNear);
        }
    }

    pub unsafe fn Move_Register_Handle_HeapObject_Mode(
        this: *mut Self,
        result: Register,
        object: Handle<HeapObject>,
        rmode: RelocInfo_Mode,
    ) {
        // TODO(jgruber,v8:8887): Also consider a root-relative load when generating
        // non-isolate-independent code. In many cases it might be cheaper than
        // embedding the relocatable value.
        if (*(this as *mut MacroAssemblerBase)).root_array_available_
            && (*AssemblerBase::options(this as *const AssemblerBase)).isolate_independent_code
        {
            // TODO(v8:9706): Fix-it! This load will always uncompress the value
            // even when we are loading a compressed embedded object.
            MacroAssemblerBase::IndirectLoadConstant(this as *mut MacroAssemblerBase, result, object);
        } else if RelocInfo::IsCompressedEmbeddedObject(rmode) {
            let index = AssemblerBase::AddEmbeddedObject(this as *mut AssemblerBase, object);
            Assembler::movl_Register_Immediate(
                this as *mut Assembler,
                result,
                Immediate::new_Mode(index as i32, rmode),
            );
        } else {
            Assembler::movq_Register_Immediate64(
                this as *mut Assembler,
                result,
                Immediate64::new_usize(object.base.address(), rmode),
            );
        }
    }

    pub unsafe fn Move_Handle_HeapObject(
        this: *mut Self,
        dst: Operand,
        object: Handle<HeapObject>,
        rmode: RelocInfo_Mode,
    ) {
        Self::Move_Register_Handle_HeapObject_Mode(this, kScratchRegister, object, rmode);
        Assembler::movq_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
    }

    /// Emit code to discard a non-negative number of pointer-sized elements
    /// from the stack, clobbering only the rsp register.
    pub unsafe fn Drop_(this: *mut Self, stack_elements: i32) {
        if stack_elements > 0 {
            Assembler::addq_Register_Immediate(
                this as *mut Assembler,
                rsp,
                Immediate::new(stack_elements.wrapping_mul(kSystemPointerSize)),
            );
        }
    }

    /// Emit code to discard a positive number of pointer-sized elements
    /// from the stack under the return address which remains on the top,
    /// clobbering the rsp register.
    pub unsafe fn DropUnderReturnAddress(this: *mut Self, stack_elements: i32, scratch: Register) {
        if stack_elements == 1 {
            Assembler::popq(this as *mut Assembler, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            });
            return;
        }
        Self::PopReturnAddressTo(this, scratch);
        Self::Drop_(this, stack_elements);
        Self::PushReturnAddressFrom(this, scratch);
    }

    // Helpers for argument handling.

    /// Pushes a single tagged-safe (Smi zero) padding slot. Callers decide
    /// whether a padding slot is needed, usually via ShouldPadArguments().
    pub unsafe fn PushTaggedStackPadding(this: *mut Self) {
        // Smi zero is a valid tagged value in case the slot is visited by the GC.
        Self::Push_Immediate(this, Immediate::new(0));
    }

    /// Drops a single padding slot. Does not clobber EFLAGS.
    pub unsafe fn DropStackPadding(this: *mut Self) {
        // leaq instead of addq to preserve EFLAGS.
        Assembler::leaq_Register_Operand(this as *mut Assembler, rsp, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, kSystemPointerSize);
            *v_1
        });
    }

    /// Pushes a single stack argument, preceded by a padding slot when the
    /// target requires 16-byte stack alignment. Intended for the common
    /// "Push(arg); CallRuntime(fid, 1)" pattern.
    pub unsafe fn PushArgument_Register(this: *mut Self, arg: Register) {
        if ShouldPadArguments(1) {
            Self::PushTaggedStackPadding(this);
        }
        Self::Push_Register(this, arg);
    }

    pub unsafe fn PushArgument(this: *mut Self, arg: Operand) {
        if ShouldPadArguments(1) {
            Self::PushTaggedStackPadding(this);
        }
        Self::Push(this, arg);
    }

    /// Drops arguments assuming that the return address was already popped.
    /// With 16-byte stack alignment, also drops the caller's padding slot if
    /// {count} is odd.
    pub unsafe fn DropArguments(this: *mut Self, count: Register) {
        Assembler::leaq_Register_Operand(this as *mut Assembler, rsp, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rsp, count, times_system_pointer_size, 0);
            *v_1
        });
    }

    /// Drops {count} arguments and the return address stays on top of the stack.
    /// With 16-byte stack alignment, also drops the padding slot that the caller
    /// pushed if {count} is odd. {count} is not modified.
    pub unsafe fn DropArguments_Register(this: *mut Self, count: Register, scratch: Register) {
        Self::PopReturnAddressTo(this, scratch);
        Self::DropArguments(this, count);
        Self::PushReturnAddressFrom(this, scratch);
    }

    /// Drops {argc} (padded, see above) arguments and pushes {receiver} as the
    /// single (padded) stack argument for the following call.
    pub unsafe fn DropArgumentsAndPushNewReceiver_Register(
        this: *mut Self,
        argc: Register,
        receiver: Register,
        scratch: Register,
    ) {
        Self::PopReturnAddressTo(this, scratch);
        Self::DropArguments(this, argc);
        // The receiver is the single stack argument of the following call.
        Self::PushArgument_Register(this, receiver);
        Self::PushReturnAddressFrom(this, scratch);
    }

    pub unsafe fn DropArgumentsAndPushNewReceiver(
        this: *mut Self,
        argc: Register,
        receiver: Operand,
        scratch: Register,
    ) {
        Self::PopReturnAddressTo(this, scratch);
        Self::DropArguments(this, argc);
        // The receiver is the single stack argument of the following call.
        Self::PushArgument(this, receiver);
        Self::PushReturnAddressFrom(this, scratch);
    }

    pub unsafe fn Push_Register(this: *mut Self, src: Register) {
        Assembler::pushq_Register(this as *mut Assembler, src);
    }

    pub unsafe fn Push(this: *mut Self, src: Operand) { Assembler::pushq(this as *mut Assembler, src); }

    pub unsafe fn PushQuad(this: *mut Self, src: Operand) { Assembler::pushq(this as *mut Assembler, src); }

    pub unsafe fn Push_Immediate(this: *mut Self, value: Immediate) {
        Assembler::pushq_Immediate(this as *mut Assembler, value);
    }

    pub unsafe fn PushImm32(this: *mut Self, imm32: i32) { Assembler::pushq_imm32(this as *mut Assembler, imm32); }

    pub unsafe fn Pop_Register(this: *mut Self, dst: Register) {
        Assembler::popq_Register(this as *mut Assembler, dst);
    }

    pub unsafe fn Pop(this: *mut Self, dst: Operand) { Assembler::popq(this as *mut Assembler, dst); }

    pub unsafe fn PopQuad(this: *mut Self, dst: Operand) { Assembler::popq(this as *mut Assembler, dst); }

    pub unsafe fn Jump_ExternalReference_ref(this: *mut Self, reference: *const ExternalReference) {
        Assembler::jmp(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(
                    v_1,
                    kRootRegister,
                    MacroAssemblerBase::RootRegisterOffsetForExternalReferenceTableEntry(
                        MacroAssemblerBase::isolate(this as *const MacroAssemblerBase),
                        reference,
                    ),
                );
                *v_1
            },
            false,
        );
    }

    pub unsafe fn Jump(this: *mut Self, op: Operand) { Assembler::jmp(this as *mut Assembler, op, false); }

    pub unsafe fn Jump_Condition(this: *mut Self, op: Operand, cc: Condition) {
        let mut skip = Label::new();
        Assembler::j_Label_ptr(this as *mut Assembler, NegateCondition(cc), &raw mut skip, Label::kNear);
        Self::Jump(this, op);
        Assembler::bind(this as *mut Assembler, &raw mut skip);
    }

    pub unsafe fn Jump_usize_Mode(this: *mut Self, destination: usize, rmode: RelocInfo_Mode) {
        Self::Move_Register_usize_Mode(this, kScratchRegister, destination, rmode);
        Assembler::jmp_Register(this as *mut Assembler, kScratchRegister, false);
    }

    pub unsafe fn Jump_usize_Mode_Condition(this: *mut Self, destination: usize, rmode: RelocInfo_Mode, cc: Condition) {
        let mut skip = Label::new();
        Assembler::j_Label_ptr(this as *mut Assembler, NegateCondition(cc), &raw mut skip, Label::kNear);
        Self::Jump_usize_Mode(this, destination, rmode);
        Assembler::bind(this as *mut Assembler, &raw mut skip);
    }

    pub unsafe fn Jump_Handle_Code_Mode(this: *mut Self, code_object: Handle<Code>, rmode: RelocInfo_Mode) {
        let mut builtin = builtin::NoBuiltinId;
        if Builtins::IsBuiltinHandle(
            Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            Handle::<HeapObject>::new_T_172::<Code>(code_object),
            &raw mut builtin,
        ) {
            Self::TailCallBuiltin(this, builtin);
            return;
        }
        Assembler::jmp_Handle_Code(this as *mut Assembler, code_object, rmode);
    }

    pub unsafe fn Jump_Handle_Code_Mode_Condition(
        this: *mut Self,
        code_object: Handle<Code>,
        rmode: RelocInfo_Mode,
        cc: Condition,
    ) {
        let mut builtin = builtin::NoBuiltinId;
        if Builtins::IsBuiltinHandle(
            Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            Handle::<HeapObject>::new_T_172::<Code>(code_object),
            &raw mut builtin,
        ) {
            Self::TailCallBuiltin_Condition(this, builtin, cc);
            return;
        }
        Assembler::j_Handle_Code(this as *mut Assembler, cc, code_object, rmode);
    }

    pub unsafe fn Call_ExternalReference(this: *mut Self, ext: ExternalReference) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        Self::LoadAddress(this, kScratchRegister, ext);
        Assembler::call_Register(this as *mut Assembler, kScratchRegister);
    }

    pub unsafe fn Call(this: *mut Self, op: Operand) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        if !CpuFeatures::IsSupported(INTEL_ATOM) {
            Assembler::call(this as *mut Assembler, op);
        } else {
            Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, op);
            Assembler::call_Register(this as *mut Assembler, kScratchRegister);
        }
    }

    pub unsafe fn Call_usize(this: *mut Self, destination: usize, rmode: RelocInfo_Mode) {
        Self::Move_Register_usize_Mode(this, kScratchRegister, destination, rmode);
        Assembler::call_Register(this as *mut Assembler, kScratchRegister);
    }

    pub unsafe fn Call_Handle_Code(this: *mut Self, code_object: Handle<Code>, rmode: RelocInfo_Mode) {
        let mut builtin = builtin::NoBuiltinId;
        if Builtins::IsBuiltinHandle(
            Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            Handle::<HeapObject>::new_T_172::<Code>(code_object),
            &raw mut builtin,
        ) {
            Self::CallBuiltin(this, builtin);
            return;
        }
        Assembler::call_Handle_Code(this as *mut Assembler, code_object, rmode);
    }

    pub unsafe fn EntryFromBuiltinAsOperand(this: *mut Self, builtin: Builtin) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, kRootRegister, IsolateData::BuiltinEntrySlotOffset(builtin));
        *v_1
    }

    pub unsafe fn EntryFromBuiltinIndexAsOperand(this: *mut Self, builtin_index: Register) -> Operand {
        if SmiValuesAre32Bits() {
            // The builtin_index register contains the builtin index as a Smi.
            Self::Move_Register_Register(this, kScratchRegister, builtin_index); // Callee checks for equality.
            Self::SmiUntagUnsigned(this, kScratchRegister);
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_1,
                    kRootRegister,
                    kScratchRegister,
                    times_system_pointer_size,
                    IsolateData::builtin_entry_table_offset(),
                );
                *v_1
            }
        } else {
            // The builtin_index register contains the builtin index as a Smi.
            // Untagging is folded into the indexing operand below (we use
            // times_half_system_pointer_size since smis are already shifted by one).
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_2,
                kRootRegister,
                builtin_index,
                times_half_system_pointer_size,
                IsolateData::builtin_entry_table_offset(),
            );
            *v_2
        }
    }

    pub unsafe fn CallBuiltinByIndex(this: *mut Self, builtin_index: Register) {
        // TODO(350324877): can we DCHECK that the sandboxing mode is correct here?
        Self::Call(this, Self::EntryFromBuiltinIndexAsOperand(this, builtin_index));
    }

    pub unsafe fn CallBuiltin(this: *mut Self, builtin: Builtin) {
        // Check if this builtin call transitions out of sandboxed execution mode.
        let previous_mode = Self::SwitchSandboxingModeBeforeCallIfNeeded(this, Builtins::SandboxingModeOf(builtin));
        match (*AssemblerBase::options(this as *const AssemblerBase)).builtin_call_jump_mode {
            builtin_call_jump_mode::kAbsolute => {
                Self::Call_usize(
                    this,
                    MacroAssemblerBase::BuiltinEntry(this as *mut MacroAssemblerBase, builtin),
                    RelocInfo::OFF_HEAP_TARGET,
                );
            }
            builtin_call_jump_mode::kPCRelative => {
                Assembler::near_call(this as *mut Assembler, builtin as isize, RelocInfo::NEAR_BUILTIN_ENTRY);
            }
            builtin_call_jump_mode::kIndirect => {
                Self::Call(this, Self::EntryFromBuiltinAsOperand(this, builtin));
            }
            builtin_call_jump_mode::kForMksnapshot => {
                let code = Builtins::code_handle(
                    Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                    builtin,
                );
                Assembler::call_Handle_Code(this as *mut Assembler, code, RelocInfo::CODE_TARGET);
            }
            _ => {}
        }
        Self::SwitchSandboxingModeAfterCallIfNeeded(this, previous_mode);
    }

    pub unsafe fn TailCallBuiltin(this: *mut Self, builtin: Builtin) {
        // We cannot (currently) switch the sandboxing mode on tail calls.
        match (*AssemblerBase::options(this as *const AssemblerBase)).builtin_call_jump_mode {
            builtin_call_jump_mode::kAbsolute => {
                Self::Jump_usize_Mode(
                    this,
                    MacroAssemblerBase::BuiltinEntry(this as *mut MacroAssemblerBase, builtin),
                    RelocInfo::OFF_HEAP_TARGET,
                );
            }
            builtin_call_jump_mode::kPCRelative => {
                Assembler::near_jmp(this as *mut Assembler, builtin as isize, RelocInfo::NEAR_BUILTIN_ENTRY);
            }
            builtin_call_jump_mode::kIndirect => {
                Self::Jump(this, Self::EntryFromBuiltinAsOperand(this, builtin));
            }
            builtin_call_jump_mode::kForMksnapshot => {
                let code = Builtins::code_handle(
                    Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                    builtin,
                );
                Assembler::jmp_Handle_Code(this as *mut Assembler, code, RelocInfo::CODE_TARGET);
            }
            _ => {}
        }
    }

    pub unsafe fn TailCallBuiltin_Condition(this: *mut Self, builtin: Builtin, cc: Condition) {
        // We cannot (currently) switch the sandboxing mode on tail calls.
        match (*AssemblerBase::options(this as *const AssemblerBase)).builtin_call_jump_mode {
            builtin_call_jump_mode::kAbsolute => {
                Self::Jump_usize_Mode_Condition(
                    this,
                    MacroAssemblerBase::BuiltinEntry(this as *mut MacroAssemblerBase, builtin),
                    RelocInfo::OFF_HEAP_TARGET,
                    cc,
                );
            }
            builtin_call_jump_mode::kPCRelative => {
                Assembler::near_j(this as *mut Assembler, cc, builtin as isize, RelocInfo::NEAR_BUILTIN_ENTRY);
            }
            builtin_call_jump_mode::kIndirect => {
                Self::Jump_Condition(this, Self::EntryFromBuiltinAsOperand(this, builtin), cc);
            }
            builtin_call_jump_mode::kForMksnapshot => {
                let code = Builtins::code_handle(
                    Isolate::builtins(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                    builtin,
                );
                Assembler::j_Handle_Code(this as *mut Assembler, cc, code, RelocInfo::CODE_TARGET);
            }
            _ => {}
        }
    }

    /// Load the code entry point from the Code object.
    pub unsafe fn LoadCodeInstructionStart(
        this: *mut Self,
        destination: Register,
        code_object: Register,
        tag: CodeEntrypointTag,
    ) {
        Assembler::movq_Register_Operand(
            this as *mut Assembler,
            destination,
            FieldOperand(code_object, Code::kInstructionStartOffset as i32),
        );
        if tag != 0 {
            Assembler::movq_Register_Immediate64(
                this as *mut Assembler,
                kScratchRegister,
                Immediate64::new(tag as isize),
            );
            Assembler::xorq_Register_Register(this as *mut Assembler, destination, kScratchRegister);
        }
    }

    pub unsafe fn CallCodeObject(this: *mut Self, code_object: Register, tag: CodeEntrypointTag) {
        Self::LoadCodeInstructionStart(this, code_object, code_object, tag);
        Assembler::call_Register(this as *mut Assembler, code_object);
    }

    pub unsafe fn JumpCodeObject(this: *mut Self, code_object: Register, tag: CodeEntrypointTag, jump_mode: JumpMode) {
        // TODO(saelo): can we avoid using this for JavaScript functions
        // (kJSEntrypointTag) and instead use a variant that ensures that the caller
        // and callee agree on the signature (i.e. parameter count)?
        Self::LoadCodeInstructionStart(this, code_object, code_object, tag);
        match jump_mode {
            jump_mode::kJump => {
                Assembler::jmp_Register(this as *mut Assembler, code_object, false);
            }
            jump_mode::kPushAndReturn => {
                Assembler::pushq_Register(this as *mut Assembler, code_object);
                Self::Ret(this);
            }
            _ => {}
        }
    }

    /// Convenience functions to call/jmp to the code of a JSFunction object.
    /// TODO(42204201): These don't work properly with leaptiering as we need to
    /// validate the parameter count at runtime. Instead, we should replace them
    /// with CallJSDispatchEntry that generates a call to a given (compile-time
    /// constant) JSDispatchHandle.
    pub unsafe fn CallJSFunction(this: *mut Self, function_object: Register, expected_parameter_count: u16) {
        Assembler::movl_Register_Operand(
            this as *mut Assembler,
            r15,
            FieldOperand(function_object, offset_of!(JSFunction, dispatch_handle_) as i32),
        );
        Self::LoadEntrypointAndParameterCountFromJSDispatchTable(this, rcx, rbx, r15);
        // Force a safe crash if the parameter count doesn't match the expected count
        // assumed at the call site, which would corrupt the stack on underapplication
        // (caller pushes max(actual_argc, expected) slots; callee pops
        // max(actual_argc, parameter_count) slots).
        // TODO(412398354): to avoid this runtime check, we should switch all
        // remaining users to call the function via its dispatch handle instead. See
        // CallJSDispatchEntry below and crbug.com/412398354 for more details.
        if expected_parameter_count <= 1 {
            // Both kDontAdaptArgumentsSentinel (0) and JSParameterCount(0) (1) are
            // valid here: since actual_argc >= 1 (includes receiver), neither pads
            // arguments and both pop actual_argc slots upon return. We cannot use an
            // exact equality check because WasmToJS wrappers compute expected_arity
            // via SFI::internal_formal_parameter_count_without_receiver(), which maps
            // both cases to JSParameterCount(0) (1).
            Assembler::cmpl_Register_Immediate(this as *mut Assembler, rbx, Immediate::new(1));
            Self::SbxCheck(this, below_equal, abort_reason::kJSSignatureMismatch);
        } else {
            Assembler::cmpl_Register_Immediate(
                this as *mut Assembler,
                rbx,
                Immediate::new(expected_parameter_count as i32),
            );
            Self::SbxCheck(this, equal, abort_reason::kJSSignatureMismatch);
        }
        Assembler::call_Register(this as *mut Assembler, rcx);
    }

    pub unsafe fn CallJSDispatchEntry(
        this: *mut Self,
        mut dispatch_handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        argument_count: u16,
    ) {
        Assembler::movl_Register_Immediate(
            this as *mut Assembler,
            kJavaScriptCallDispatchHandleRegister,
            Immediate::new_Mode(
                *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut dispatch_handle) as i32,
                RelocInfo::JS_DISPATCH_HANDLE,
            ),
        );
        Self::LoadEntrypointFromJSDispatchTable(this, rcx, kJavaScriptCallDispatchHandleRegister);
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            argument_count,
            JSDispatchTable::GetParameterCount(
                Isolate::js_dispatch_table(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
                dispatch_handle,
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"argument_count == isolate()->js_dispatch_table().GetParameterCount(dispatch_handle)"
        );
        Assembler::call_Register(this as *mut Assembler, rcx);
    }

    pub unsafe fn JumpJSFunction(this: *mut Self, function_object: Register, jump_mode: JumpMode) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!V8_ENABLE_SANDBOX_BOOL".as_ptr()))
    }

    pub unsafe fn CallWasmCodePointer(
        this: *mut Self,
        target: Register,
        signature_hash: usize,
        call_jump_mode: CallJumpMode,
    ) {
        Self::Move_Register_ExternalReference(this, kScratchRegister, ExternalReference::wasm_code_pointer_table());
        // Execute a left shift followed by right shift to achieve two things:
        // - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
        // - shift by `kLeftShift` to translate from index to offset into the table.
        Assembler::shll_Register(
            this as *mut Assembler,
            target,
            Immediate::new(MacroAssembler_CallWasmCodePointer_kNumClearedHighBits),
        );
        Assembler::shrl_Register(
            this as *mut Assembler,
            target,
            Immediate::new(
                MacroAssembler_CallWasmCodePointer_kNumClearedHighBits
                    .wrapping_sub(MacroAssembler_CallWasmCodePointer_kLeftShift),
            ),
        );
        // `target_op` is overwritten for the `!is_int32(signature_hash)` case below.
        rt::local!(target_op, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(target_op, kScratchRegister, target, times_1, 0);
        if is_int32(signature_hash as isize) {
            rt::local!(signature_hash_op, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                signature_hash_op,
                kScratchRegister,
                target,
                times_1,
                WasmCodePointerTable::kOffsetOfSignatureHash,
            );
            // cmpq sign-extends the 32-bit immediate.
            Assembler::cmpq_Operand_Immediate(
                this as *mut Assembler,
                *signature_hash_op,
                Immediate::new(signature_hash as i32),
            );
            Self::SbxCheck(this, equal, abort_reason::kWasmSignatureMismatch);
        } else {
            // Add `target` and `kScratchRegister` early to free `kScratchRegister`
            // again.
            Assembler::addq_Register_Register(this as *mut Assembler, target, kScratchRegister);
            rt::local!(signature_hash_op, Operand);
            Operand::ctor_Register_i32(signature_hash_op, target, WasmCodePointerTable::kOffsetOfSignatureHash);
            Self::Move_Register_isize(this, kScratchRegister, signature_hash as isize);
            Assembler::cmpq_Register_Operand(this as *mut Assembler, kScratchRegister, *signature_hash_op);
            Self::SbxCheck(this, equal, abort_reason::kWasmSignatureMismatch);
            {
                rt::local!(t_1, Operand);
                Operand::ctor_Register_i32(t_1, target, 0);
                *target_op = *t_1;
            }
        }
        if call_jump_mode == call_jump_mode::kTailCall {
            Assembler::jmp(this as *mut Assembler, *target_op, false);
        } else {
            Assembler::call(this as *mut Assembler, *target_op);
        }
    }
}

/// Execute a left shift followed by right shift to achieve two things:
/// - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
/// - shift by `kLeftShift` to translate from index to offset into the table.
pub const MacroAssembler_CallWasmCodePointer_kLeftShift: i32 = 4;

pub const MacroAssembler_CallWasmCodePointer_kNumClearedHighBits: i32 = 9;

impl MacroAssembler {
    pub unsafe fn CallWasmCodePointerNoSignatureCheck(this: *mut Self, target: Register) {
        Self::Move_Register_ExternalReference(this, kScratchRegister, ExternalReference::wasm_code_pointer_table());
        // Execute a left shift followed by right shift to achieve two things:
        // - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
        // - shift by `kLeftShift` to translate from index to offset into the table.
        Assembler::shll_Register(
            this as *mut Assembler,
            target,
            Immediate::new(MacroAssembler_CallWasmCodePointerNoSignatureCheck_kNumClearedHighBits),
        );
        Assembler::shrl_Register(
            this as *mut Assembler,
            target,
            Immediate::new(
                MacroAssembler_CallWasmCodePointerNoSignatureCheck_kNumClearedHighBits
                    .wrapping_sub(MacroAssembler_CallWasmCodePointerNoSignatureCheck_kLeftShift),
            ),
        );
        Assembler::call(this as *mut Assembler, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, kScratchRegister, target, times_1, 0);
            *v_1
        });
    }
}

/// Execute a left shift followed by right shift to achieve two things:
/// - Only keep `kNumRelevantBits` bits (to avoid OOB access to the table),
/// - shift by `kLeftShift` to translate from index to offset into the table.
pub const MacroAssembler_CallWasmCodePointerNoSignatureCheck_kLeftShift: i32 = 4;

pub const MacroAssembler_CallWasmCodePointerNoSignatureCheck_kNumClearedHighBits: i32 = 9;

impl MacroAssembler {
    pub unsafe fn LoadWasmCodePointer(this: *mut Self, dst: Register, src: Operand) {
        const { assert!(size_of::<WasmCodePointer>() == 4) };
        Assembler::movl_Register_Operand(this as *mut Assembler, dst, src);
    }

    pub unsafe fn PextrdPreSse41(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        if imm8 == 0 {
            SharedMacroAssemblerBase::Movd_Register_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
            return;
        }
        Assembler::movq_Register_XMMRegister(this as *mut Assembler, dst, src);
        Assembler::shrq_Register(this as *mut Assembler, dst, Immediate::new(32));
    }
}

pub unsafe fn PinsrdPreSse41Helper_Operand(
    masm: *mut MacroAssembler,
    dst: XMMRegister,
    src: Operand,
    imm8: u8,
    load_pc_offset: *mut u32,
) {
    SharedMacroAssemblerBase::Movd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, kScratchDoubleReg, src);
    if !load_pc_offset.is_null() {
        *load_pc_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
    }
    if imm8 == 1 {
        Assembler::punpckldq_XMMRegister(masm as *mut Assembler, dst, kScratchDoubleReg);
    } else {
        SharedMacroAssemblerBase::Movss_XMMRegister_XMMRegister(
            masm as *mut SharedMacroAssemblerBase,
            dst,
            kScratchDoubleReg,
        );
    }
}

pub unsafe fn PinsrdPreSse41Helper_Register(
    masm: *mut MacroAssembler,
    dst: XMMRegister,
    src: Register,
    imm8: u8,
    load_pc_offset: *mut u32,
) {
    SharedMacroAssemblerBase::Movd_XMMRegister_Register(masm as *mut SharedMacroAssemblerBase, kScratchDoubleReg, src);
    if !load_pc_offset.is_null() {
        *load_pc_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
    }
    if imm8 == 1 {
        Assembler::punpckldq_XMMRegister(masm as *mut Assembler, dst, kScratchDoubleReg);
    } else {
        SharedMacroAssemblerBase::Movss_XMMRegister_XMMRegister(
            masm as *mut SharedMacroAssemblerBase,
            dst,
            kScratchDoubleReg,
        );
    }
}

impl MacroAssembler {
    pub unsafe fn PinsrdPreSse41_Register(
        this: *mut Self,
        dst: XMMRegister,
        src: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        PinsrdPreSse41Helper_Register(this, dst, src, imm8, load_pc_offset);
    }

    pub unsafe fn PinsrdPreSse41(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8, load_pc_offset: *mut u32) {
        PinsrdPreSse41Helper_Operand(this, dst, src, imm8, load_pc_offset);
    }

    pub unsafe fn Pinsrq_Register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        SharedMacroAssemblerBase::PinsrHelper_Register(
            this as *mut SharedMacroAssemblerBase,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrq_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrq_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    pub unsafe fn Pinsrq(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        SharedMacroAssemblerBase::PinsrHelper_Operand(
            this as *mut SharedMacroAssemblerBase,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrq_plain as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrq_plain as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    pub unsafe fn Lzcntl_Register(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::IsSupported(LZCNT) {
            Assembler::lzcntl_Register(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrl_Register(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        Self::Move_Register_isize(this, dst, 63); // 63^31 == 32
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(31)); // for x in [0..31], 31^x == 31 - x
    }

    pub unsafe fn Lzcntl(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(LZCNT) {
            Assembler::lzcntl(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrl(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        Self::Move_Register_isize(this, dst, 63); // 63^31 == 32
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(31)); // for x in [0..31], 31^x == 31 - x
    }

    pub unsafe fn Lzcntq_Register(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::IsSupported(LZCNT) {
            Assembler::lzcntq_Register(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrq_Register(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        Self::Move_Register_isize(this, dst, 127); // 127^63 == 64
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(63)); // for x in [0..63], 63^x == 63 - x
    }

    pub unsafe fn Lzcntq(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(LZCNT) {
            Assembler::lzcntq(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsrq(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        Self::Move_Register_isize(this, dst, 127); // 127^63 == 64
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
        Assembler::xorl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(63)); // for x in [0..63], 63^x == 63 - x
    }

    pub unsafe fn Tzcntq_Register(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::IsSupported(BMI1) {
            Assembler::tzcntq_Register(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfq_Register(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        // Define the result of tzcnt(0) separately, because bsf(0) is undefined.
        Self::Move_Register_isize(this, dst, 64);
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn Tzcntq(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(BMI1) {
            Assembler::tzcntq(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfq(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        // Define the result of tzcnt(0) separately, because bsf(0) is undefined.
        Self::Move_Register_isize(this, dst, 64);
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn Tzcntl_Register(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::IsSupported(BMI1) {
            Assembler::tzcntl_Register(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfl_Register(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        Self::Move_Register_isize(this, dst, 32); // The result of tzcnt is 32 if src = 0.
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn Tzcntl(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(BMI1) {
            Assembler::tzcntl(this as *mut Assembler, dst, src);
            return;
        }
        let mut not_zero_src = Label::new();
        Assembler::bsfl(this as *mut Assembler, dst, src);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut not_zero_src, Label::kNear);
        Self::Move_Register_isize(this, dst, 32); // The result of tzcnt is 32 if src = 0.
        Assembler::bind(this as *mut Assembler, &raw mut not_zero_src);
    }

    pub unsafe fn Popcntl_Register(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::IsSupported(POPCNT) {
            Assembler::popcntl_Register(this as *mut Assembler, dst, src);
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Popcntl(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(POPCNT) {
            Assembler::popcntl(this as *mut Assembler, dst, src);
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Popcntq_Register(this: *mut Self, dst: Register, src: Register) {
        if CpuFeatures::IsSupported(POPCNT) {
            Assembler::popcntq_Register(this as *mut Assembler, dst, src);
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Popcntq(this: *mut Self, dst: Register, src: Operand) {
        if CpuFeatures::IsSupported(POPCNT) {
            Assembler::popcntq(this as *mut Assembler, dst, src);
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // ---------------------------------------------------------------------------
    // Exception handling

    /// Push a new stack handler and link it into stack handler chain.
    pub unsafe fn PushStackHandler(this: *mut Self) {
        // Adjust this code if not the case.
        const { assert!(StackHandlerConstants::kSize == 2 * kSystemPointerSize) };
        const { assert!(StackHandlerConstants::kNextOffset == 0) };
        Self::Push_Immediate(this, Immediate::new(0)); // Padding.
        // Link the current handler as the next handler.
        Self::Push(this, Self::AsMemOperand(this, isolate_field_id::kHandler));
        // Set this new handler as the current one.
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            Self::AsMemOperand(this, isolate_field_id::kHandler),
            rsp,
        );
    }

    /// Unlink the stack handler on top of the stack from the stack handler chain.
    pub unsafe fn PopStackHandler(this: *mut Self) {
        const { assert!(StackHandlerConstants::kNextOffset == 0) };
        Self::Pop(this, Self::AsMemOperand(this, isolate_field_id::kHandler));
        Assembler::addq_Register_Immediate(
            this as *mut Assembler,
            rsp,
            Immediate::new(StackHandlerConstants::kSize - kSystemPointerSize),
        );
    }

    pub unsafe fn Ret(this: *mut Self) { Assembler::ret_(this as *mut Assembler, 0); }

    /// Return and drop arguments from stack, where the number of arguments
    /// may be bigger than 2^16 - 1.  Requires a scratch register.
    pub unsafe fn Ret_i32(this: *mut Self, bytes_dropped: i32, scratch: Register) {
        if is_uint16_i32(bytes_dropped) {
            Assembler::ret_(this as *mut Assembler, bytes_dropped);
        } else {
            Self::PopReturnAddressTo(this, scratch);
            Assembler::addq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(bytes_dropped));
            // Push and ret (instead of jmp) to keep the RSB and the CET shadow stack
            // balanced.
            Self::PushReturnAddressFrom(this, scratch);
            Assembler::ret_(this as *mut Assembler, 0);
        }
    }

    /// Call incsspq with {number_of_words} only if the cpu supports it.
    /// NOTE: This shouldn't be embedded in optimized code, since the check
    /// for CPU support would be redundant (we could check at compiler time).
    pub unsafe fn IncsspqIfSupported(this: *mut Self, number_of_words: Register, scratch: Register) {
        // Optimized code can validate at runtime whether the cpu supports the
        // incsspq instruction, so it shouldn't use this method.
        rt::check!(
            (*AssemblerBase::options(this as *const AssemblerBase)).generating_embedded_builtin,
            V8_Fatal,
            c"options().generating_embedded_builtin"
        );
        let mut not_supported = Label::new();
        let supports_cetss = ExternalReference::supports_cetss_address();
        let supports_cetss_operand = Self::ExternalReferenceAsOperand_ExternalReference(this, supports_cetss, scratch);
        Assembler::cmpb_Immediate(this as *mut Assembler, supports_cetss_operand, Immediate::new(0));
        Assembler::j_Label_ptr(this as *mut Assembler, equal, &raw mut not_supported, Label::kNear);
        Assembler::incsspq(this as *mut Assembler, number_of_words);
        Assembler::bind(this as *mut Assembler, &raw mut not_supported);
    }

    pub unsafe fn CompareInstanceTypeWithUniqueCompressedMap(this: *mut Self, map: Register, type_: InstanceType) {
        let mut expected = UniqueMapOfInstanceType(type_);
        rt::check!(expected.__Cr_to_bool_const_b2e93(), V8_Fatal, c"expected");
        let expected_ptr = MacroAssemblerBase::ReadOnlyRootPtr(
            this as *mut MacroAssemblerBase,
            *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut expected),
        );
        Assembler::cmp_tagged_Register_Immediate(this as *mut Assembler, map, Immediate::new(expected_ptr as i32));
    }

    /// Fast variant which is guaranteed to not actually load the instance type
    /// from the map.
    pub unsafe fn IsObjectTypeFast(
        this: *mut Self,
        object: Register,
        type_: InstanceType,
        compressed_map_scratch: Register,
    ) {
        rt::check!(
            UniqueMapOfInstanceType(type_).__Cr_to_bool_const_b2e93(),
            V8_Fatal,
            c"InstanceTypeChecker::UniqueMapOfInstanceType(type)"
        );
        Self::LoadCompressedMap(this, compressed_map_scratch, object);
        Self::CompareInstanceTypeWithUniqueCompressedMap(this, compressed_map_scratch, type_);
    }

    /// Variant of the above, which only guarantees to set the correct
    /// equal/not_equal flag. Map might not be loaded.
    pub unsafe fn IsObjectType(this: *mut Self, heap_object: Register, type_: InstanceType, map: Register) {
        if UniqueMapOfInstanceType(type_).__Cr_to_bool_const_b2e93() {
            Self::LoadCompressedMap(this, map, heap_object);
            Self::CompareInstanceTypeWithUniqueCompressedMap(this, map, type_);
            return;
        }
        Self::CmpObjectType(this, heap_object, type_, map);
    }

    /// Variant of the above, which compares against a type range rather than a
    /// single type (lower_limit and higher_limit are inclusive).
    ///
    /// Always use unsigned comparisons: below for a positive result.
    pub unsafe fn IsObjectTypeInRange(
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        scratch: Register,
    ) {
        let mut range = UniqueMapRangeOfInstanceTypeRange(lower_limit, higher_limit);
        if range.__Cr_to_bool_const_d0cc5() {
            Self::LoadCompressedMap(this, scratch, heap_object);
            Self::CompareRange(
                this,
                scratch,
                (*optional_pair_u32_u32::__Cr_op_arrow_ac7cb(&raw mut range)).first,
                (*optional_pair_u32_u32::__Cr_op_arrow_ac7cb(&raw mut range)).second,
            );
            return;
        }
        Self::LoadMap(this, scratch, heap_object);
        Self::CmpInstanceTypeRange(this, scratch, scratch, lower_limit, higher_limit);
    }

    /// Fast check if the object is a js receiver type. Assumes only primitive
    /// objects or js receivers are passed.
    pub unsafe fn JumpIfJSAnyIsNotPrimitive(
        this: *mut Self,
        heap_object: Register,
        scratch: Register,
        target: *mut Label,
        distance: Label_Distance,
        cc: Condition,
    ) {
        rt::check!(
            cc == kUnsignedLessThan || cc == kUnsignedGreaterThanEqual,
            V8_Fatal,
            c"cc == Condition::kUnsignedLessThan || cc == Condition::kUnsignedGreaterThanEqual"
        );
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        Self::LoadCompressedMap(this, scratch, heap_object);
        Assembler::cmp_tagged_Register_Immediate(
            this as *mut Assembler,
            scratch,
            Immediate::new(crate::static_roots::NonJsReceiverMapLimit as i32),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, cc, target, distance);
    }

    /// Compare object type for heap object.
    /// Always use unsigned comparisons: above and below, not less and greater.
    /// Incoming register is heap_object and outgoing register is map.
    /// They may be the same register, and may be kScratchRegister.
    pub unsafe fn CmpObjectType(this: *mut Self, heap_object: Register, type_: InstanceType, map: Register) {
        Self::LoadMap(this, map, heap_object);
        Self::CmpInstanceType(this, map, type_);
    }

    /// Compare instance type for map.
    /// Always use unsigned comparisons: above and below, not less and greater.
    pub unsafe fn CmpInstanceType(this: *mut Self, map: Register, type_: InstanceType) {
        Assembler::cmpw_Immediate(
            this as *mut Assembler,
            FieldOperand(map, offset_of!(Map, instance_type_) as i32),
            Immediate::new(type_ as i32),
        );
    }

    /// Compare instance type ranges for a map (low and high inclusive)
    /// Always use unsigned comparisons: below_equal for a positive result.
    pub unsafe fn CmpInstanceTypeRange(
        this: *mut Self,
        map: Register,
        instance_type_out: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) {
        Assembler::movzxwl_Register_Operand(
            this as *mut Assembler,
            instance_type_out,
            FieldOperand(map, offset_of!(Map, instance_type_) as i32),
        );
        Self::CompareRange(this, instance_type_out, lower_limit as u32, higher_limit as u32);
    }

    pub unsafe fn TestCodeIsMarkedForDeoptimization(this: *mut Self, code: Register) {
        let kByteWithDeoptBitOffset: i32 = 0 * kByteSize;
        let kByteWithDeoptBitOffsetInBits = kByteWithDeoptBitOffset.wrapping_mul(8);
        const { assert!((Code::kFlagsOffsetEnd as i32 + 1 - Code::kFlagsOffset as i32) * kBitsPerByte == 32) };
        Assembler::testb_Immediate(
            this as *mut Assembler,
            FieldOperand(code, (Code::kFlagsOffset as i32).wrapping_add(kByteWithDeoptBitOffset)),
            Immediate::new(
                1i32.wrapping_shl(Code::kMarkedForDeoptimizationBit.wrapping_sub(kByteWithDeoptBitOffsetInBits) as u32),
            ),
        );
    }

    pub unsafe fn TestCodeIsTurbofanned(this: *mut Self, code: Register) {
        Assembler::testl_Operand_Immediate(
            this as *mut Assembler,
            FieldOperand(code, Code::kFlagsOffset as i32),
            Immediate::new(1 << Code::kIsTurbofannedBit),
        );
    }

    pub unsafe fn ClearedValue(this: *const Self) -> Immediate { Immediate::new(kClearedWeakValue.base.ptr() as i32) }

    pub unsafe fn CanonicalizeNaN_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        // Subtracting 0.0 preserves all inputs except for signalling NaNs, which
        // become quiet NaNs. We use subsd rather than addsd because subsd preserves
        // -0.0 inputs: -0.0 + 0.0 = 0.0, but -0.0 - 0.0 = -0.0.
        SharedMacroAssemblerBase::Xorpd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Subsd_XMMRegister_bff8(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            kScratchDoubleReg,
        );
    }

    /// ---------------------------------------------------------------------------
    /// In-place weak references.
    pub unsafe fn LoadWeakValue(this: *mut Self, in_out: Register, target_if_cleared: *mut Label) {
        Assembler::cmpl_Register_Immediate(
            this as *mut Assembler,
            in_out,
            Immediate::new(kClearedWeakHeapObjectLower32 as i32),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, equal, target_if_cleared, Label::kFar);
        Assembler::andq_Register_Immediate(
            this as *mut Assembler,
            in_out,
            Immediate::new(!(kWeakHeapObjectMask as i32)),
        );
    }

    pub unsafe fn EmitIncrementCounter(this: *mut Self, counter: *mut StatsCounter, value: i32) {
        if (*v8_flags.p()).native_code_counters.to_bool() && StatsCounter::Enabled(counter) {
            let counter_operand = Self::ExternalReferenceAsOperand_ExternalReference(
                this,
                ExternalReference::Create_StatsCounter_ptr(counter),
                kScratchRegister,
            );
            // This operation has to be exactly 32-bit wide in case the external
            // reference table redirects the counter to a uint32_t dummy_stats_counter_
            // field.
            if value == 1 {
                Assembler::incl_Operand(this as *mut Assembler, counter_operand);
            } else {
                Assembler::addl_Operand_Immediate(this as *mut Assembler, counter_operand, Immediate::new(value));
            }
        }
    }

    pub unsafe fn EmitDecrementCounter(this: *mut Self, counter: *mut StatsCounter, value: i32) {
        if (*v8_flags.p()).native_code_counters.to_bool() && StatsCounter::Enabled(counter) {
            let counter_operand = Self::ExternalReferenceAsOperand_ExternalReference(
                this,
                ExternalReference::Create_StatsCounter_ptr(counter),
                kScratchRegister,
            );
            // This operation has to be exactly 32-bit wide in case the external
            // reference table redirects the counter to a uint32_t dummy_stats_counter_
            // field.
            if value == 1 {
                Assembler::decl_Operand(this as *mut Assembler, counter_operand);
            } else {
                Assembler::subl_Operand_Immediate(this as *mut Assembler, counter_operand, Immediate::new(value));
            }
        }
    }

    /// Invoke the JavaScript function in the given register. Changes the
    /// current context to the context in the function before invoking.
    pub unsafe fn InvokeFunction(
        this: *mut Self,
        function: Register,
        new_target: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
        argument_adaption_mode: ArgumentAdaptionMode,
    ) {
        Self::LoadTaggedField(this, rsi, FieldOperand(function, offset_of!(JSFunction, context_) as i32));
        Self::InvokeFunctionCode(this, rdi, new_target, actual_parameter_count, type_, argument_adaption_mode);
    }

    // ---------------------------------------------------------------------------
    // JavaScript invokes

    // The way we invoke JSFunctions differs depending on whether leaptiering is
    // enabled. As such, these functions exist in two variants. In the future,
    // leaptiering will be used on all platforms. At that point, the
    // non-leaptiering variants will disappear.

    /// Invoke the JavaScript function code by either calling or jumping.
    pub unsafe fn InvokeFunctionCode(
        this: *mut Self,
        function: Register,
        new_target: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
        argument_adaption_mode: ArgumentAdaptionMode,
    ) {
        // You can't call a function without a valid frame.
        let dispatch_handle = kJavaScriptCallDispatchHandleRegister;
        Assembler::movl_Register_Operand(
            this as *mut Assembler,
            dispatch_handle,
            FieldOperand(function, offset_of!(JSFunction, dispatch_handle_) as i32),
        );
        // On function call, call into the debugger if necessary.
        let mut debug_hook = Label::new();
        let mut continue_after_hook = Label::new();
        let debug_hook_active = ExternalReference::debug_hook_on_function_call_address(MacroAssemblerBase::isolate(
            this as *const MacroAssemblerBase,
        ));
        let debug_hook_active_operand =
            Self::ExternalReferenceAsOperand_ExternalReference(this, debug_hook_active, kScratchRegister);
        Assembler::cmpb_Immediate(this as *mut Assembler, debug_hook_active_operand, Immediate::new(0));
        Assembler::j_Label_ptr(this as *mut Assembler, not_equal, &raw mut debug_hook, Label::kFar);
        Assembler::bind(this as *mut Assembler, &raw mut continue_after_hook);
        // Clear the new.target register if not given.
        if !new_target.base.is_valid() {
            Self::LoadRoot(this, rdx, root_index::kUndefinedValue);
        }
        if argument_adaption_mode == argument_adaption_mode::kAdapt {
            let expected_parameter_count = rbx;
            Self::LoadParameterCountFromJSDispatchTable(this, expected_parameter_count, dispatch_handle);
            Self::InvokePrologue(this, expected_parameter_count, actual_parameter_count, type_);
        }
        // We call indirectly through the code field in the function to
        // allow recompilation to take effect without changing any of the
        // call sites.
        Self::LoadEntrypointFromJSDispatchTable(this, rcx, dispatch_handle);
        let mut done = Label::new();
        match type_ {
            invoke_type::kCall => {
                Assembler::call_Register(this as *mut Assembler, rcx);
                Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut done, Label::kNear);
            }
            invoke_type::kJump => {
                // The tail jump does not return, so jumping to `done` here would be
                // unreachable dead code.
                Assembler::jmp_Register(this as *mut Assembler, rcx, false);
            }
            _ => {}
        }
        // Deferred debug hook.
        Assembler::bind(this as *mut Assembler, &raw mut debug_hook);
        Self::CallDebugOnFunctionCall(this, function, new_target, dispatch_handle, actual_parameter_count);
        Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut continue_after_hook, Label::kFar);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    /// ---------------------------------------------------------------------------
    /// Stack limit utilities
    pub unsafe fn StackLimitAsOperand(this: *mut Self, kind: StackLimitKind) -> Operand {
        let offset = if kind == stack_limit_kind::kRealStackLimit {
            IsolateData::real_jslimit_offset()
        } else {
            IsolateData::jslimit_offset()
        } as isize;
        rt::check!(is_int32(offset), V8_Fatal, c"is_int32(offset)");
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, kRootRegister, offset as i32);
            *v_1
        }
    }

    pub unsafe fn StackOverflowCheck(
        this: *mut Self,
        num_args: Register,
        stack_overflow: *mut Label,
        stack_overflow_distance: Label_Distance,
    ) {
        // Check the stack for overflow. We are not trying to catch
        // interruptions (e.g. debug break and preemption) here, so the "real stack
        // limit" is checked.
        Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, rsp);
        // Make kScratchRegister the space we have left. The stack might already be
        // overflowed here which will cause kScratchRegister to become negative.
        Assembler::subq_Register_Operand(
            this as *mut Assembler,
            kScratchRegister,
            Self::StackLimitAsOperand(this, stack_limit_kind::kRealStackLimit),
        );
        // TODO(victorgomes): Use ia32 approach with leaq, since it requires less
        // instructions.
        Assembler::sarq_Register(this as *mut Assembler, kScratchRegister, Immediate::new(kSystemPointerSizeLog2));
        // Check if the arguments will overflow the stack.
        Assembler::cmpq_Register_Register(this as *mut Assembler, kScratchRegister, num_args);
        // Signed comparison.
        // TODO(victorgomes):  Save some bytes in the builtins that use stack checks
        // by jumping to a builtin that throws the exception.
        Assembler::j_Label_ptr(this as *mut Assembler, less_equal, stack_overflow, stack_overflow_distance);
    }

    /// Helper functions for generating invokes.
    pub unsafe fn InvokePrologue(
        this: *mut Self,
        expected_parameter_count: Register,
        actual_parameter_count: Register,
        type_: InvokeType,
    ) {
        if expected_parameter_count.base.op_eq(actual_parameter_count.base) {
            Self::Move_Register_Register(this, rax, actual_parameter_count);
            return;
        }
        let mut regular_invoke = Label::new();
        // If overapplication or if the actual argument count is equal to the
        // formal parameter count, no need to push extra undefined values.
        Assembler::subq_Register_Register(this as *mut Assembler, expected_parameter_count, actual_parameter_count);
        Assembler::j_Label_ptr(this as *mut Assembler, less_equal, &raw mut regular_invoke, Label::kFar);
        let mut stack_overflow = Label::new();
        Self::StackOverflowCheck(this, expected_parameter_count, &raw mut stack_overflow, Label::kFar);
        // Underapplication. Move the arguments already in the stack, including the
        // receiver and the return address.
        let mut copy = Label::new();
        let mut check = Label::new();
        let src = r8;
        let dest = rsp;
        let num = r9;
        let current = r11;
        Assembler::movq_Register_Register(this as *mut Assembler, src, rsp);
        Assembler::leaq_Register_Operand(this as *mut Assembler, kScratchRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_ScaleFactor_i32(v_1, expected_parameter_count, times_system_pointer_size, 0);
            *v_1
        });
        Self::AllocateStackSpace_Register(this, kScratchRegister);
        // Extra words are for the return address (if a jump).
        let extra_words: i32 = if type_ == invoke_type::kCall { 0 } else { kReturnAddressStackSlotCount };
        Assembler::leaq_Register_Operand(this as *mut Assembler, num, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rax, extra_words);
            *v_2
        }); // Number of words to copy.
        Self::Move_Register_isize(this, current, 0);
        // Fall-through to the loop body because there are non-zero words to copy.
        Assembler::bind(this as *mut Assembler, &raw mut copy);
        Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, src, current, times_system_pointer_size, 0);
            *v_3
        });
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_4, dest, current, times_system_pointer_size, 0);
                *v_4
            },
            kScratchRegister,
        );
        Assembler::incq_Register(this as *mut Assembler, current);
        Assembler::bind(this as *mut Assembler, &raw mut check);
        Assembler::cmpq_Register_Register(this as *mut Assembler, current, num);
        Assembler::j_Label_ptr(this as *mut Assembler, less, &raw mut copy, Label::kFar);
        Assembler::leaq_Register_Operand(this as *mut Assembler, r8, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_5, rsp, num, times_system_pointer_size, 0);
            *v_5
        });
        // Fill remaining expected arguments with undefined values.
        Self::LoadRoot(this, kScratchRegister, root_index::kUndefinedValue);
        let mut loop_ = Label::new();
        Assembler::bind(this as *mut Assembler, &raw mut loop_);
        Assembler::decq_Register(this as *mut Assembler, expected_parameter_count);
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_6, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_6,
                    r8,
                    expected_parameter_count,
                    times_system_pointer_size,
                    0,
                );
                *v_6
            },
            kScratchRegister,
        );
        Assembler::j_Label_ptr(this as *mut Assembler, greater, &raw mut loop_, Label::kNear);
        Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut regular_invoke, Label::kFar);
        Assembler::bind(this as *mut Assembler, &raw mut stack_overflow);
        {
            let _frame = rt::scoped(FrameScope::new(
                this,
                if MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase) {
                    StackFrame::NO_FRAME_TYPE
                } else {
                    StackFrame::INTERNAL
                },
                SourceLocation::new(),
            ));
            Self::CallRuntime(this, Runtime::kThrowStackOverflow);
            Assembler::int3(this as *mut Assembler); // This should be unreachable.
        }
        Assembler::bind(this as *mut Assembler, &raw mut regular_invoke);
    }

    /// On function call, call into the debugger.
    pub unsafe fn CallDebugOnFunctionCall(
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
        Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(
                v_1,
                rsp,
                if MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase) { 0 } else { kSystemPointerSize },
            );
            *v_1
        });
        let _frame = rt::scoped(FrameScope::new(
            this,
            if MacroAssemblerBase::has_frame(this as *const MacroAssemblerBase) {
                StackFrame::NO_FRAME_TYPE
            } else {
                StackFrame::INTERNAL
            },
            SourceLocation::new(),
        ));
        // We must not Smi-tag the dispatch handle, because its top bits are
        // meaningful; and we also don't need to, because its low bits are zero.
        const { assert!(kJSDispatchHandleShift >= 1) };
        Self::Push_Register(this, dispatch_handle);
        Self::SmiTag(this, actual_parameter_count);
        Self::Push_Register(this, actual_parameter_count);
        Self::SmiUntag(this, actual_parameter_count);
        if new_target.base.is_valid() {
            Self::Push_Register(this, new_target);
        }
        Self::Push_Register(this, fun);
        Self::Push_Register(this, fun);
        Self::Push_Register(this, kScratchRegister);
        Self::CallRuntime(this, Runtime::kDebugOnFunctionCall);
        Self::Pop_Register(this, fun);
        if new_target.base.is_valid() {
            Self::Pop_Register(this, new_target);
        }
        Self::Pop_Register(this, actual_parameter_count);
        Self::SmiUntag(this, actual_parameter_count);
        Self::Pop_Register(this, dispatch_handle);
    }

    /// Generates function and stub prologue code.
    pub unsafe fn StubPrologue(this: *mut Self, type_: StackFrame_Type) {
        Assembler::pushq_Register(this as *mut Assembler, rbp); // Caller's frame pointer.
        Assembler::movq_Register_Register(this as *mut Assembler, rbp, rsp);
        Self::Push_Immediate(this, Immediate::new(StackFrame::TypeToMarker(type_)));
    }

    pub unsafe fn Prologue(this: *mut Self) {
        Assembler::pushq_Register(this as *mut Assembler, rbp); // Caller's frame pointer.
        Assembler::movq_Register_Register(this as *mut Assembler, rbp, rsp);
        Self::Push_Register(this, kContextRegister); // Callee's context.
        Self::Push_Register(this, kJSFunctionRegister); // Callee's JS function.
        Self::Push_Register(this, kJavaScriptCallArgCountRegister); // Actual argument count.
    }

    /// Activation support.
    pub unsafe fn EnterFrame(this: *mut Self, type_: StackFrame_Type) {
        Assembler::pushq_Register(this as *mut Assembler, rbp);
        Assembler::movq_Register_Register(this as *mut Assembler, rbp, rsp);
        if !StackFrame::IsJavaScript(type_) {
            const { assert!(CommonFrameConstants::kContextOrFrameTypeOffset == -kSystemPointerSize) };
            Self::Push_Immediate(this, Immediate::new(StackFrame::TypeToMarker(type_)));
        }
        if type_ == StackFrame::WASM {
            Self::Push_Register(this, kWasmImplicitArgRegister);
        }
    }

    pub unsafe fn LeaveFrame(this: *mut Self, type_: StackFrame_Type) {
        // TODO(v8:11429): Consider passing BASELINE instead, and checking for
        // IsJSFrame or similar. Could then unify with manual frame leaves in the
        // interpreter too.
        if FlagValues::debug_code.to_bool() && !StackFrame::IsJavaScript(type_) {
            let mut ok = Label::new();
            Assembler::cmpq_Operand_Immediate(
                this as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rbp, CommonFrameConstants::kContextOrFrameTypeOffset);
                    *v_1
                },
                Immediate::new(StackFrame::TypeToMarker(type_)),
            );
            Assembler::j_Label_ptr(this as *mut Assembler, equal, &raw mut ok, Label::kNear);
            Self::Abort(this, abort_reason::kStackFrameTypesMustMatch);
            Assembler::bind(this as *mut Assembler, &raw mut ok);
        }
        Assembler::movq_Register_Register(this as *mut Assembler, rsp, rbp);
        Assembler::popq_Register(this as *mut Assembler, rbp);
    }

    /// Allocates an EXIT/BUILTIN_EXIT/API_CALLBACK_EXIT frame with given number
    /// of slots in non-GCed area.
    pub unsafe fn EnterExitFrame(this: *mut Self, extra_slots: i32, frame_type: StackFrame_Type) {
        // Set up the frame structure on the stack.
        // All constants are relative to the frame pointer of the exit frame.
        Assembler::pushq_Register(this as *mut Assembler, rbp);
        Assembler::movq_Register_Register(this as *mut Assembler, rbp, rsp);
        Self::Push_Immediate(this, Immediate::new(StackFrame::TypeToMarker(frame_type)));
        Self::Push_Immediate(this, Immediate::new(0)); // Saved entry sp, patched below.
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            Self::AsMemOperand(this, isolate_field_id::kCEntryFP),
            rbp,
        );
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            Self::AsMemOperand(this, isolate_field_id::kContext),
            kContextRegister,
        );
        Self::AllocateStackSpace(this, extra_slots.wrapping_mul(kSystemPointerSize));
        Self::AlignStackPointer(this);
        // Patch the saved entry sp.
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, ExitFrameConstants::kSPOffset);
                *v_1
            },
            rsp,
        );
    }

    pub unsafe fn LeaveExitFrame(this: *mut Self) {
        Assembler::leave(this as *mut Assembler);
        // Restore the current context from top and clear it in debug mode.
        Assembler::movq_Register_Operand(
            this as *mut Assembler,
            rsi,
            Self::AsMemOperand(this, isolate_field_id::kContext),
        );
        // Clear the top frame.
        Self::Move(this, Self::AsMemOperand(this, isolate_field_id::kCEntryFP), 0);
    }

    /// Load the native context slot with the current index.
    pub unsafe fn LoadNativeContextSlot(this: *mut Self, dst: Register, index: i32) {
        // Load native context.
        Self::LoadMap(this, dst, rsi);
        Self::LoadTaggedField(
            this,
            dst,
            FieldOperand(dst, offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32),
        );
        // Load value from native context.
        Self::LoadTaggedField(this, dst, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, dst, Context::SlotOffset(index));
            *v_1
        });
    }

    /// Falls through and sets scratch_and_result to 0 on failure, jumps to
    /// on_result on success.
    pub unsafe fn TryLoadOptimizedOsrCode(
        this: *mut Self,
        scratch_and_result: Register,
        min_opt_level: CodeKind,
        feedback_vector: Register,
        slot: FeedbackSlot,
        on_result: *mut Label,
        distance: Label_Distance,
    ) {
        let mut fallthrough = Label::new();
        let mut on_mark_deopt = Label::new();
        Self::LoadTaggedField(
            this,
            scratch_and_result,
            FieldOperand(feedback_vector, FeedbackVector::OffsetOfElementAt(slot.ToInt())),
        );
        Self::LoadWeakValue(this, scratch_and_result, &raw mut fallthrough);
        // Is it marked_for_deoptimization? If yes, clear the slot.
        // The entry references a CodeWrapper object. Unwrap it now.
        Self::LoadCodePointerField(
            this,
            scratch_and_result,
            FieldOperand(scratch_and_result, offset_of!(CodeWrapper, code_) as i32),
            kScratchRegister,
        );
        Self::TestCodeIsMarkedForDeoptimization(this, scratch_and_result);
        if min_opt_level == code_kind::TURBOFAN_JS {
            Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut on_mark_deopt, Label::kNear);
            Self::TestCodeIsTurbofanned(this, scratch_and_result);
            Assembler::j_Label_ptr(this as *mut Assembler, not_zero, on_result, distance);
            Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut fallthrough, Label::kFar);
        } else {
            Assembler::j_Label_ptr(this as *mut Assembler, equal, on_result, distance);
        }
        Assembler::bind(this as *mut Assembler, &raw mut on_mark_deopt);
        Self::StoreTaggedField_Immediate(
            this,
            FieldOperand(feedback_vector, FeedbackVector::OffsetOfElementAt(slot.ToInt())),
            Self::ClearedValue(this),
        );
        Assembler::bind(this as *mut Assembler, &raw mut fallthrough);
        Self::Move_Register_isize(this, scratch_and_result, 0);
    }

    /// Calculate the number of stack slots to reserve for arguments when calling a
    /// C function.
    pub unsafe fn ArgumentStackSlotsForCFunctionCall(num_arguments: i32) -> i32 {
        num_arguments.wrapping_sub(kRegisterPassedArguments).max(0)
    }

    /// Before calling a C-function from generated code, align arguments on stack.
    /// After aligning the frame, arguments must be stored in rsp[0], rsp[8],
    /// etc., not pushed. The argument count assumes all arguments are word sized.
    /// The number of slots reserved for arguments depends on platform. On Windows
    /// stack slots are reserved for the arguments passed in registers. On other
    /// platforms stack slots are only reserved for the arguments actually passed
    /// on the stack.
    pub unsafe fn PrepareCallCFunction(this: *mut Self, num_arguments: i32) {
        let frame_alignment = OS::ActivationFrameAlignment();
        // Make stack end at alignment and allocate space for arguments and old rsp.
        Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, rsp);
        let argument_slots_on_stack = Self::ArgumentStackSlotsForCFunctionCall(num_arguments);
        Self::AllocateStackSpace(this, argument_slots_on_stack.wrapping_add(1).wrapping_mul(kSystemPointerSize));
        Assembler::andq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(frame_alignment.wrapping_neg()));
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, argument_slots_on_stack.wrapping_mul(kSystemPointerSize));
                *v_1
            },
            kScratchRegister,
        );
    }

    /// Calls a C function and cleans up the space for arguments allocated
    /// by PrepareCallCFunction. The called function is not allowed to trigger a
    /// garbage collection, since that might move the code and invalidate the
    /// return address (unless this is somehow accounted for by the called
    /// function).
    pub unsafe fn CallCFunction(
        this: *mut Self,
        function: ExternalReference,
        num_arguments: i32,
        set_isolate_data_slots: SetIsolateDataSlots,
        return_location: *mut Label,
    ) -> i32 {
        // Note: The "CallCFunction" code comment will be generated by the other
        // CallCFunction method called below.
        Self::LoadAddress(this, rax, function);
        Self::CallCFunction_Register(
            this,
            rax,
            num_arguments,
            set_isolate_data_slots,
            return_location,
            code_sandboxing_mode::kUnsandboxed,
        )
    }

    pub unsafe fn CallCFunction_Register(
        this: *mut Self,
        function: Register,
        num_arguments: i32,
        set_isolate_data_slots: SetIsolateDataSlots,
        return_location: *mut Label,
        target_sandboxing_mode: CodeSandboxingMode,
    ) -> i32 {
        // Check stack alignment.
        if FlagValues::debug_code.to_bool() {
            Self::CheckStackAlignment(this);
        }
        let previous_mode = Self::SwitchSandboxingModeBeforeCallIfNeeded(this, target_sandboxing_mode);
        // Save the frame pointer and PC so that the stack layout remains iterable,
        // even without an ExitFrame which normally exists between JS and C frames.
        let mut get_pc = Label::new();
        if set_isolate_data_slots == set_isolate_data_slots::kYes {
            Assembler::leaq_Register_Operand(
                this as *mut Assembler,
                kScratchRegister,
                Operand::new(&raw mut get_pc, 0),
            );
            rt::check!(
                MacroAssemblerBase::root_array_available(this as *const MacroAssemblerBase),
                V8_Fatal,
                c"root_array_available()"
            );
            Assembler::movq_Operand_Register(
                this as *mut Assembler,
                Self::ExternalReferenceAsOperand(this, isolate_field_id::kFastCCallCallerPC),
                kScratchRegister,
            );
            Assembler::movq_Operand_Register(
                this as *mut Assembler,
                Self::ExternalReferenceAsOperand(this, isolate_field_id::kFastCCallCallerFP),
                rbp,
            );
        }
        Assembler::call_Register(this as *mut Assembler, function);
        let call_pc_offset = AssemblerBase::pc_offset(this as *const AssemblerBase);
        Assembler::bind(this as *mut Assembler, &raw mut get_pc);
        if !return_location.is_null() {
            Assembler::bind(this as *mut Assembler, return_location);
        }
        let argument_slots_on_stack = Self::ArgumentStackSlotsForCFunctionCall(num_arguments);
        // Restoring the stack pointer has to happen right after the call. The
        // deoptimizer may overwrite everything after restoring the SP.
        Assembler::movq_Register_Operand(this as *mut Assembler, rsp, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, argument_slots_on_stack.wrapping_mul(kSystemPointerSize));
            *v_1
        });
        if set_isolate_data_slots == set_isolate_data_slots::kYes {
            // We don't unset the PC; the FP is the source of truth.
            Assembler::movq_Operand_Immediate(
                this as *mut Assembler,
                Self::ExternalReferenceAsOperand(this, isolate_field_id::kFastCCallCallerFP),
                Immediate::new(0),
            );
        }
        Self::SwitchSandboxingModeAfterCallIfNeeded(this, previous_mode);
        call_pc_offset
    }

    pub unsafe fn MemoryChunkHeaderFromObject(this: *mut Self, object: Register, header: Register) {
        let alignment_mask: isize = 262143;
        if header.base.op_eq(object.base) {
            Assembler::andq_Register_Immediate(this as *mut Assembler, header, Immediate::new(!alignment_mask as i32));
        } else {
            Assembler::movq_Register_Immediate(this as *mut Assembler, header, Immediate::new(!alignment_mask as i32));
            Assembler::andq_Register_Register(this as *mut Assembler, header, object);
        }
    }

    pub unsafe fn CheckPageFlag(
        this: *mut Self,
        object: Register,
        scratch: Register,
        mask: i32,
        cc: Condition,
        condition_met: *mut Label,
        condition_met_distance: Label_Distance,
    ) {
        Self::MemoryChunkHeaderFromObject(this, object, scratch);
        if mask < 1 << kBitsPerByte {
            Assembler::testb_Immediate(
                this as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, scratch, MemoryChunk::FlagsOffset() as i32);
                    *v_1
                },
                Immediate::new(mask as u8 as i32),
            );
        } else {
            Assembler::testl_Operand_Immediate(
                this as *mut Assembler,
                {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, scratch, MemoryChunk::FlagsOffset() as i32);
                    *v_2
                },
                Immediate::new(mask),
            );
        }
        Assembler::j_Label_ptr(this as *mut Assembler, cc, condition_met, condition_met_distance);
    }

    pub unsafe fn JumpIfMarking(this: *mut Self, is_marking: *mut Label, condition_met_distance: Label_Distance) {
        Assembler::cmpb_Immediate(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, kRootRegister, IsolateData::is_marking_flag_offset());
                *v_1
            },
            Immediate::new(0),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, not_equal, is_marking, condition_met_distance);
    }

    pub unsafe fn JumpIfNotMarking(this: *mut Self, not_marking: *mut Label, condition_met_distance: Label_Distance) {
        Assembler::cmpb_Immediate(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, kRootRegister, IsolateData::is_marking_flag_offset());
                *v_1
            },
            Immediate::new(0),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, equal, not_marking, condition_met_distance);
    }

    pub unsafe fn PreCheckSkippedWriteBarrier(
        this: *mut Self,
        object: Register,
        value: Register,
        scratch: Register,
        ok: *mut Label,
    ) {
        // The most common case: Static write barrier elimination is allowed on the
        // last young allocation.
        Assembler::leaq_Register_Operand(this as *mut Assembler, scratch, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, object, -kHeapObjectTag);
            *v_1
        });
        Assembler::cmpq_Register_Operand(this as *mut Assembler, scratch, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, kRootRegister, IsolateData::last_young_allocation_offset());
            *v_2
        });
        Assembler::j_Label_ptr(this as *mut Assembler, equal, ok, Label::kFar);
        Self::JumpIfUnsignedLessThan(this, value, kContiguousReadOnlyReservationSize as i32, ok);
        let mut not_ok = Label::new();
        // Handle allocation folding, allow WB removal if:
        //   LAB start <= last_young_allocation_ < (object address+1) < LAB top
        // Note that object has tag bit set, so object == object address+1.

        // Check LAB start <= last_young_allocation_.
        Assembler::movq_Register_Operand(this as *mut Assembler, scratch, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, kRootRegister, IsolateData::last_young_allocation_offset());
            *v_3
        });
        Assembler::cmpq_Register_Operand(this as *mut Assembler, scratch, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, kRootRegister, IsolateData::new_allocation_info_start_offset());
            *v_4
        });
        Assembler::j_Label_ptr(this as *mut Assembler, kUnsignedLessThan, &raw mut not_ok, Label::kFar);
        // Check last_young_allocation_ < (object address+1).
        Assembler::cmpq_Register_Register(this as *mut Assembler, scratch, object);
        Assembler::j_Label_ptr(this as *mut Assembler, kUnsignedGreaterThanEqual, &raw mut not_ok, Label::kFar);
        // Check (object address+1) < LAB top.
        Assembler::cmpq_Register_Operand(this as *mut Assembler, object, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, kRootRegister, IsolateData::new_allocation_info_top_offset());
            *v_5
        });
        Assembler::j_Label_ptr(this as *mut Assembler, kUnsignedLessThan, ok, Label::kFar);
        // Slow path: Potentially check more cases in C++.
        Assembler::bind(this as *mut Assembler, &raw mut not_ok);
    }

    pub unsafe fn CheckMarkBit(
        this: *mut Self,
        object: Register,
        scratch0: Register,
        scratch1: Register,
        cc: Condition,
        condition_met: *mut Label,
        condition_met_distance: Label_Distance,
    ) {
        // Computing cell.
        Self::MemoryChunkHeaderFromObject(this, object, scratch0);
        Assembler::movl_Register_Operand(this as *mut Assembler, scratch0, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, scratch0, MemoryChunk::MetadataIndexOffset() as i32);
            *v_1
        });
        Assembler::andl_Register_Immediate(
            this as *mut Assembler,
            scratch0,
            Immediate::new(MemoryChunkConstants::kMetadataPointerTableSizeMask as i32),
        );
        Assembler::shll_Register(this as *mut Assembler, scratch0, Immediate::new(kSystemPointerSizeLog2));
        Self::LoadAddress(this, scratch1, ExternalReference::memory_chunk_metadata_table_address());
        Assembler::movq_Register_Operand(this as *mut Assembler, scratch0, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, scratch1, scratch0, times_1, 0);
            *v_2
        });
        if FlagValues::slow_debug_code.to_bool() {
            Self::Push_Register(this, object);
            Assembler::movq_Register_Operand(this as *mut Assembler, scratch1, {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, scratch0, BasePage::AreaStartOffset() as i32);
                *v_3
            });
            Self::MemoryChunkHeaderFromObject(this, scratch1, scratch1);
            Self::MemoryChunkHeaderFromObject(this, object, object);
            Assembler::cmpq_Register_Register(this as *mut Assembler, object, scratch1);
            Self::Check(this, equal, abort_reason::kMetadataAreaStartDoesNotMatch);
            Self::Pop_Register(this, object);
        }
        Assembler::addq_Register_Immediate(
            this as *mut Assembler,
            scratch0,
            Immediate::new(MutablePage::MarkingBitmapOffset() as i32),
        );
        Assembler::movq_Register_Register(this as *mut Assembler, scratch1, object);
        Assembler::andq_Register_Immediate(
            this as *mut Assembler,
            scratch1,
            Immediate::new(MemoryChunk::GetAlignmentMaskForAssembler() as i32),
        );
        // It's important not to fold the next two shifts.
        Assembler::shrq_Register(
            this as *mut Assembler,
            scratch1,
            Immediate::new((kTaggedSizeLog2 as u32 + MarkingBitmap::kBitsPerCellLog2) as i32),
        );
        Assembler::shlq_Register(this as *mut Assembler, scratch1, Immediate::new(kBitsPerByteLog2));
        Assembler::addq_Register_Register(this as *mut Assembler, scratch0, scratch1);
        // Computing mask.
        Assembler::movq_Register_Register(this as *mut Assembler, scratch1, object);
        Assembler::andq_Register_Immediate(
            this as *mut Assembler,
            scratch1,
            Immediate::new(MemoryChunk::GetAlignmentMaskForAssembler() as i32),
        );
        Assembler::shrq_Register(this as *mut Assembler, scratch1, Immediate::new(kTaggedSizeLog2));
        Assembler::andq_Register_Immediate(
            this as *mut Assembler,
            scratch1,
            Immediate::new(MarkingBitmap::kBitIndexMask as i32),
        );
        Assembler::btq(
            this as *mut Assembler,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, scratch0, 0);
                *v_4
            },
            scratch1,
        );
        Assembler::j_Label_ptr(this as *mut Assembler, cc, condition_met, condition_met_distance);
    }

    /// Compute the start of the generated instruction stream from the current PC.
    /// This is an alternative to embedding the {CodeObject} handle as a reference.
    pub unsafe fn ComputeCodeStartAddress(this: *mut Self, dst: Register) {
        let mut current = Label::new();
        Assembler::bind(this as *mut Assembler, &raw mut current);
        let pc = AssemblerBase::pc_offset(this as *const AssemblerBase);
        // Load effective address to get the address of the current instruction.
        Assembler::leaq_Register_Operand(
            this as *mut Assembler,
            dst,
            Operand::new(&raw mut current, pc.wrapping_neg()),
        );
    }

    pub unsafe fn AssertNotDeoptimized(this: *mut Self, scratch: Register) {
        let offset = InstructionStream::kCodeOffset as i32 - InstructionStream::kHeaderSize as i32;
        Self::LoadProtectedPointerField(this, scratch, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, kJavaScriptCallCodeStartRegister, offset);
            *v_1
        });
        Self::TestCodeIsMarkedForDeoptimization(this, scratch);
    }

    pub unsafe fn CallForDeoptimization(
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
        Assembler::call(this as *mut Assembler, Self::EntryFromBuiltinAsOperand(this, target));
    }

    pub unsafe fn Trap(this: *mut Self) { Assembler::int3(this as *mut Assembler); }

    pub unsafe fn DebugBreak(this: *mut Self) { Assembler::int3(this as *mut Assembler); }
}

/// Calls an API function. Allocates HandleScope, extracts returned value
/// from handle and propagates exceptions. Clobbers C argument registers
/// and C caller-saved registers. Restores context. On return removes
///   (*argc_operand + slots_to_drop_on_return) * kSystemPointerSize
/// (GCed, includes the call JS arguments space and the additional space
/// allocated for the fast call).
pub unsafe fn CallApiFunctionAndReturn(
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
    let next_mem_op = MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
        masm,
        ExternalReference::handle_scope_next_address(isolate),
        no_reg,
    );
    let limit_mem_op = MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
        masm,
        ExternalReference::handle_scope_limit_address(isolate),
        no_reg,
    );
    let level_mem_op = MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
        masm,
        ExternalReference::handle_scope_level_address(isolate),
        no_reg,
    );
    let return_value = rax;
    let scratch = (*kCArgRegs.p())[3];
    // Allocate HandleScope in callee-saved registers.
    // We will need to restore the HandleScope after the call to the API function,
    // by allocating it in callee-saved registers it'll be preserved by C code.
    let prev_next_address_reg = r12;
    let prev_limit_reg = r15;
    // C arguments (kCArgRegs[0/1/2]) are expected to be initialized outside, so
    // this function must not corrupt them. kScratchRegister might be used
    // implicitly by the macro assembler.
    // function_address and thunk_arg might overlap but this function must not
    // corrupt them until the call is made (i.e. overlap with return_value is
    // fine).
    Assembler::movq_Register_Operand(masm as *mut Assembler, prev_next_address_reg, next_mem_op);
    Assembler::movq_Register_Operand(masm as *mut Assembler, prev_limit_reg, limit_mem_op);
    Assembler::addl_Operand_Immediate(masm as *mut Assembler, level_mem_op, Immediate::new(1));
    MacroAssembler::ExitSandbox(masm);
    let mut profiler_or_side_effects_check_enabled = Label::new();
    let mut done_api_call = Label::new();
    let mut done_reading_result = Label::new();
    if with_profiling {
        AssemblerBase::RecordComment(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Check if profiler or side effects check is enabled".as_ptr(),
                __size_: 50,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4038d.p() }),
        );
        Assembler::cmpb_Immediate(
            masm as *mut Assembler,
            MacroAssembler::ExternalReferenceAsOperand(masm, isolate_field_id::kExecutionMode),
            Immediate::new(0),
        );
        Assembler::j_Label_ptr(
            masm as *mut Assembler,
            not_zero,
            &raw mut profiler_or_side_effects_check_enabled,
            Label::kFar,
        );
    }
    AssemblerBase::RecordComment(
        masm as *mut AssemblerBase,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Call the api function directly.".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_36083.p() }),
    );
    Assembler::call_Register(masm as *mut Assembler, function_address);
    Assembler::bind(masm as *mut Assembler, &raw mut done_api_call);
    if handle_interceptor_result {
        // Skip reading return value if the callback returned kInterceptedNo,
        // this would make the builtin return kNotInterceptedSentinel value.
        // Size is important here, otherwise the C++ function could have returned
        // one- or two-byte value with junk in the upper part.
        Assembler::testb_Register_Register(masm as *mut Assembler, return_value, return_value);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut done_reading_result, Label::kFar);
    }
    AssemblerBase::RecordComment(
        masm as *mut AssemblerBase,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Load the value from ReturnValue".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7d985.p() }),
    );
    Assembler::movq_Register_Operand(masm as *mut Assembler, return_value, return_value_operand);
    Assembler::bind(masm as *mut Assembler, &raw mut done_reading_result);
    Assembler::subl_Operand_Immediate(masm as *mut Assembler, level_mem_op, Immediate::new(1));
    Assembler::movq_Operand_Register(masm as *mut Assembler, next_mem_op, prev_next_address_reg);
    Assembler::cmpq_Register_Operand(masm as *mut Assembler, prev_limit_reg, limit_mem_op);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut delete_allocated_handles, Label::kFar);
    AssemblerBase::RecordComment(
        masm as *mut AssemblerBase,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Leave the API exit frame.".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d5cbf.p() }),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut leave_exit_frame);
    let argc_reg = prev_limit_reg;
    if !argc_operand.is_null() {
        Assembler::movq_Register_Operand(masm as *mut Assembler, argc_reg, *argc_operand);
    }
    MacroAssembler::LeaveExitFrame(masm);
    MacroAssembler::EnterSandbox(masm);
    MacroAssembler::CompareRoot(
        masm,
        MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
            masm,
            ExternalReference::exception_address(isolate),
            no_reg,
        ),
        root_index::kTheHoleValue,
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut propagate_exception, Label::kFar);
    // This check doesn't make sense for sandbox testing since
    // Sandbox.getObjectAt(..) might legitimately return non-JSAny values
    // and this check just hinders debugging.
    if FlagValues::debug_code.to_bool() {
        let mut ok = Label::new();
        if handle_interceptor_result {
            MacroAssembler::Cmp(masm, return_value, kNotInterceptedSentinel as i32);
            Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut ok, Label::kFar);
        }
        Assembler::bind(masm as *mut Assembler, &raw mut ok);
    }
    if argc_operand.is_null() {
        // {slots_to_drop_on_return} is expected to account for argument padding.
        MacroAssembler::Ret_i32(masm, slots_to_drop_on_return.wrapping_mul(kSystemPointerSize), scratch);
    } else {
        MacroAssembler::PopReturnAddressTo(masm, scratch);
        // {argc_operand} was loaded into {argc_reg} above.
        Assembler::leaq_Register_Operand(masm as *mut Assembler, rsp, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_1,
                rsp,
                argc_reg,
                times_system_pointer_size,
                slots_to_drop_on_return.wrapping_mul(kSystemPointerSize),
            );
            *v_1
        });
        // Push and ret (instead of jmp) to keep the RSB and the CET shadow stack
        // balanced.
        MacroAssembler::PushReturnAddressFrom(masm, scratch);
        Assembler::ret_(masm as *mut Assembler, 0);
    }
    if with_profiling {
        // Call the api function via thunk wrapper.
        Assembler::bind(masm as *mut Assembler, &raw mut profiler_or_side_effects_check_enabled);
        // Additional parameter if provided.
        if thunk_arg.base.is_valid() {
            let thunk_arg_mem_op =
                MacroAssembler::ExternalReferenceAsOperand(masm, isolate_field_id::kApiCallbackThunkArgument);
            Assembler::movq_Operand_Register(masm as *mut Assembler, thunk_arg_mem_op, thunk_arg);
        }
        MacroAssembler::Call_ExternalReference(masm, thunk_ref);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done_api_call, Label::kFar);
    }
    AssemblerBase::RecordComment(
        masm as *mut AssemblerBase,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"An exception was thrown. Propagate it.".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c1a8.p() }),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut propagate_exception);
    MacroAssembler::TailCallRuntime(masm, Runtime::kPropagateException);
    Assembler::bind(masm as *mut Assembler, &raw mut delete_allocated_handles);
    Assembler::movq_Operand_Register(masm as *mut Assembler, limit_mem_op, prev_limit_reg);
    // Save the return value in a callee-save register.
    let saved_result = prev_limit_reg;
    Assembler::movq_Register_Register(masm as *mut Assembler, saved_result, return_value);
    MacroAssembler::LoadAddress(masm, (*kCArgRegs.p())[0], ExternalReference::isolate_address());
    MacroAssembler::Call_ExternalReference(masm, ExternalReference::delete_handle_scope_extensions());
    Assembler::movq_Register_Register(masm as *mut Assembler, return_value, saved_result);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut leave_exit_frame, Label::kFar);
}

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
pub type StackLimitKind = i32;
pub mod stack_limit_kind {
    pub const kInterruptStackLimit: i32 = 0;
    pub const kRealStackLimit: i32 = 1;
}

/// Convenient class to access arguments below the stack pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackArgumentsAccessor {
    pub argc_: Register,
}

impl StackArgumentsAccessor {
    /// argc = the number of arguments not including the receiver.
    #[inline]
    pub unsafe fn new(argc: Register) -> Self { Self { argc_: argc } }

    /// Argument 0 is the receiver (despite argc not including the receiver).
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: i32) -> Operand { Self::GetArgumentOperand(this, index) }

    #[inline]
    pub unsafe fn GetReceiverOperand(this: *const Self) -> Operand { Self::GetArgumentOperand(this, 0) }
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
    pub base: SharedMacroAssembler_MacroAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssembler_vtable {
    pub destroy: unsafe fn(*mut MacroAssembler),
    pub delete: unsafe fn(*mut MacroAssembler),
    pub AbortedCodeGeneration: unsafe fn(*mut MacroAssembler),
    pub PatchInHeapNumberRequest: unsafe fn(*mut MacroAssembler, usize, usize),
    pub LoadFromConstantsTable: unsafe fn(*mut MacroAssembler, u8, i32),
    pub LoadRootRegisterOffset: unsafe fn(*mut MacroAssembler, u8, isize),
    pub LoadRootRelative: unsafe fn(*mut MacroAssembler, u8, i32),
    pub StoreRootRelative: unsafe fn(*mut MacroAssembler, i32, u8),
    pub LoadRoot: unsafe fn(*mut MacroAssembler, u8, RootIndex),
}

impl rt::Destroy for MacroAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MacroAssembler) { MacroAssembler::dtor(this) }
}

pub static MacroAssembler_VTABLE: rt::Const<(rt::VTable<MacroAssembler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssembler_vtable {
        destroy: MacroAssembler::dtor,
        delete: |p0| unsafe {
            MacroAssembler::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        AbortedCodeGeneration: |p0| unsafe { AssemblerBase::AbortedCodeGeneration(p0 as *mut AssemblerBase) },
        PatchInHeapNumberRequest: |p0, p1, p2| unsafe {
            Assembler::PatchInHeapNumberRequest(p0 as *mut Assembler, p1, rt::same_bytes(p2))
        },
        LoadFromConstantsTable: |p0, p1, p2| unsafe {
            MacroAssembler::LoadFromConstantsTable(p0, rt::same_bytes(p1), p2)
        },
        LoadRootRegisterOffset: |p0, p1, p2| unsafe {
            MacroAssembler::LoadRootRegisterOffset(p0, rt::same_bytes(p1), p2)
        },
        LoadRootRelative: |p0, p1, p2| unsafe { MacroAssembler::LoadRootRelative(p0, rt::same_bytes(p1), p2) },
        StoreRootRelative: |p0, p1, p2| unsafe { MacroAssembler::StoreRootRelative(p0, p1, rt::same_bytes(p2)) },
        LoadRoot: |p0, p1, p2| unsafe { MacroAssembler::LoadRoot(p0, rt::same_bytes(p1), p2) },
    },
},));

impl MacroAssembler {
    #[inline]
    pub unsafe fn ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
        this: *mut Self,
        p1: variant_Zone_ptr_AccountingAllocator_ptr,
        p2: AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssembler_MacroAssembler::ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
            this as *mut SharedMacroAssembler_MacroAssembler,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: *mut Isolate,
        p2: StrongAlias<CodeObjectRequiredTag, bool>,
        p3: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssembler_MacroAssembler::ctor(this as *mut SharedMacroAssembler_MacroAssembler, p1, p2, p3);
        *(this as *mut *const rt::Table) = &raw const MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_8af1f(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_Zone_ptr_AccountingAllocator_ptr,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssembler_MacroAssembler::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_cdd7d(
            this as *mut SharedMacroAssembler_MacroAssembler,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_79d6d(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_Zone_ptr_AccountingAllocator_ptr,
        p3: AssemblerOptions,
        p4: StrongAlias<CodeObjectRequiredTag, bool>,
        p5: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssembler_MacroAssembler::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_ecf01(
            this as *mut SharedMacroAssembler_MacroAssembler,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
        *(this as *mut *const rt::Table) = &raw const MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor_AssemblerOptions_ref(
        this: *mut Self,
        p1: *mut Isolate,
        p2: *const AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssembler_MacroAssembler::ctor_AssemblerOptions_ref(
            this as *mut SharedMacroAssembler_MacroAssembler,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedMacroAssembler_MacroAssembler::dtor(this as *mut SharedMacroAssembler_MacroAssembler);
    }

    #[inline]
    pub unsafe fn PushReturnAddressFrom(this: *mut Self, src: Register) {
        Assembler::pushq_Register(this as *mut Assembler, src);
    }

    #[inline]
    pub unsafe fn PopReturnAddressTo(this: *mut Self, dst: Register) {
        Assembler::popq_Register(this as *mut Assembler, dst);
    }

    #[inline]
    pub unsafe fn Push_Tagged_TaggedIndex(this: *mut Self, index: Tagged_TaggedIndex) {
        Self::Push_Immediate(this, Immediate::new(index.base.ptr() as i32));
    }
}

pub type MacroAssembler_PushArrayOrder = i32;
pub mod macro_assembler_push_array_order {
    pub const kNormal: i32 = 0;
    pub const kReverse: i32 = 1;
}

impl MacroAssembler {
    #[inline]
    pub unsafe fn CmpTagged(this: *mut Self, src1: Register, src2: Register) {
        Assembler::cmp_tagged_Register_Register(this as *mut Assembler, src1, src2);
    }

    #[inline]
    pub unsafe fn JumpIf(this: *mut Self, cond: Condition, a: Register, b: i32, dest: *mut Label) {
        Assembler::cmpl_Register_Immediate(this as *mut Assembler, a, Immediate::new(b));
        Assembler::j_Label_ptr(this as *mut Assembler, cond, dest, Label::kFar);
    }

    #[inline]
    pub unsafe fn JumpIfEqual(this: *mut Self, a: Register, b: i32, dest: *mut Label) {
        Self::JumpIf(this, equal, a, b, dest);
    }

    #[inline]
    pub unsafe fn JumpIfLessThan(this: *mut Self, a: Register, b: i32, dest: *mut Label) {
        Self::JumpIf(this, less, a, b, dest);
    }

    #[inline]
    pub unsafe fn JumpIfUnsignedLessThan(this: *mut Self, a: Register, b: i32, dest: *mut Label) {
        Self::JumpIf(this, below, a, b, dest);
    }

    #[inline]
    pub unsafe fn Move_Register_isize(this: *mut Self, dst: Register, x: isize) {
        if x == 0 {
            Assembler::xorl_Register_Register(this as *mut Assembler, dst, dst);
            // The following shorter sequence for uint8 causes performance
            // regressions:
            // xorl(dst, dst); movb(dst, Immediate(static_cast<uint32_t>(x)));
        } else if is_uint32_isize(x) {
            Assembler::movl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(x as i32));
        } else if is_int32(x) {
            // "movq reg64, imm32" is sign extending.
            Assembler::movq_Register_Immediate(this as *mut Assembler, dst, Immediate::new(x as i32));
        } else {
            Assembler::movq_Register_Immediate64(this as *mut Assembler, dst, Immediate64::new(x));
        }
    }

    #[inline]
    pub unsafe fn Move_Tagged_Smi(this: *mut Self, dst: Operand, source: Tagged_Smi) {
        let constant = Self::GetSmiConstant(this, source);
        Assembler::movq_Operand_Register(this as *mut Assembler, dst, constant);
    }

    #[inline]
    pub unsafe fn Move_Register_Tagged_TaggedIndex(this: *mut Self, dst: Register, source: Tagged_TaggedIndex) {
        Self::Move_Register_isize(this, dst, source.base.ptr() as isize);
    }

    #[inline]
    pub unsafe fn Move_XMMRegister_f32(this: *mut Self, dst: XMMRegister, src: f32) {
        Self::Move_XMMRegister_u32(this, dst, base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const src));
    }

    #[inline]
    pub unsafe fn Move_XMMRegister_f64(this: *mut Self, dst: XMMRegister, src: f64) {
        Self::Move_XMMRegister_usize(this, dst, base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const src));
    }

    /// Loads a pointer into a register with a relocation mode.
    #[inline]
    pub unsafe fn Move_Register_usize_Mode(this: *mut Self, dst: Register, ptr: usize, rmode: RelocInfo_Mode) {
        // This method must not be used with heap object references. The stored
        // address is not GC safe. Use the handle version instead.
        Assembler::movq_Register_Immediate64(this as *mut Assembler, dst, Immediate64::new_usize(ptr, rmode));
    }

    #[inline]
    pub unsafe fn AsMemOperand(this: *mut Self, id: IsolateFieldId) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, kRootRegister, IsolateData::GetOffset(id));
        *v_1
    }

    #[inline]
    pub unsafe fn ExternalReferenceAsOperand(this: *mut Self, id: IsolateFieldId) -> Operand {
        Self::ExternalReferenceAsOperand_ExternalReference(this, ExternalReference::Create_IsolateFieldId(id), no_reg)
    }

    #[inline]
    pub unsafe fn Call_Register(this: *mut Self, reg: Register) {
        Assembler::call_Register(this as *mut Assembler, reg);
    }

    #[inline]
    pub unsafe fn Call_Label_ptr(this: *mut Self, target: *mut Label) {
        Assembler::call_Label_ptr(this as *mut Assembler, target);
    }

    /// Calls Abort(msg) if the condition cc is not satisfied.
    /// Use --debug_code to enable.
    #[inline]
    pub unsafe fn Assert(this: *mut Self, cc: Condition, reason: AbortReason) {}

    /// Abort execution if a 64 bit register containing a 32 bit payload does not
    /// have zeros in the top 32 bits, enabled via --debug-code.
    #[inline]
    pub unsafe fn AssertZeroExtended(this: *mut Self, reg: Register) {}

    #[inline]
    pub unsafe fn CanonicalizeNaN(this: *mut Self, reg: XMMRegister) {
        Self::CanonicalizeNaN_XMMRegister(this, reg, reg);
    }

    #[inline]
    pub unsafe fn AllocateStackSpace_Register(this: *mut Self, bytes: Register) {
        Assembler::subq_Register_Register(this as *mut Assembler, rsp, bytes);
    }

    #[inline]
    pub unsafe fn AllocateStackSpace(this: *mut Self, bytes: i32) {
        if bytes == 0 {
            return;
        }
        Assembler::subq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(bytes));
    }

    #[inline]
    pub unsafe fn InitializeRootRegister(this: *mut Self) {
        let isolate_root =
            ExternalReference::isolate_root(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase));
        Self::Move_Register_ExternalReference(this, kRootRegister, isolate_root);
        Self::LoadRootRelative(this, kPtrComprCageBaseRegister, IsolateData::cage_base_offset());
    }

    /// Define an exception handler and bind a label.
    #[inline]
    pub unsafe fn BindExceptionHandler(this: *mut Self, label: *mut Label) { Self::BindJumpTarget(this, label); }

    /// Bind a jump target and mark it as a valid code entry.
    #[inline]
    pub unsafe fn BindJumpTarget(this: *mut Self, label: *mut Label) {
        Assembler::bind(this as *mut Assembler, label);
        Self::CodeEntry(this);
    }
}

pub type MacroAssembler_IsolateRootLocation = i32;
pub mod macro_assembler_isolate_root_location {
    pub const kInScratchRegister: i32 = 0;
    pub const kInRootRegister: i32 = 1;
}

impl MacroAssembler {
    /// Load a code pointer field.
    /// These are special versions of trusted pointers that, when the sandbox is
    /// enabled, reference code objects through the trusted pointer table.
    #[inline]
    pub unsafe fn LoadCodePointerField(
        this: *mut Self,
        destination: Register,
        field_operand: Operand,
        scratch: Register,
    ) {
        Self::LoadTrustedPointerField(this, destination, field_operand, TagRange::new(kCodeTrustedPointerTag), scratch);
    }

    /// Compare the object in a register to a value and jump if they are equal.
    #[inline]
    pub unsafe fn JumpIfRoot(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_equal: *mut Label,
        if_equal_distance: Label_Distance,
    ) {
        Self::CompareRoot_Register(this, with, index, comparison_mode::kDefault);
        Assembler::j_Label_ptr(this as *mut Assembler, equal, if_equal, if_equal_distance);
    }

    /// Compare the object in a register to a value and jump if they are not equal.
    #[inline]
    pub unsafe fn JumpIfNotRoot(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_not_equal: *mut Label,
        if_not_equal_distance: Label_Distance,
    ) {
        Self::CompareRoot_Register(this, with, index, comparison_mode::kDefault);
        Assembler::j_Label_ptr(this as *mut Assembler, not_equal, if_not_equal, if_not_equal_distance);
    }

    #[inline]
    pub unsafe fn JumpIfJSAnyIsPrimitive(
        this: *mut Self,
        heap_object: Register,
        scratch: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Self::JumpIfJSAnyIsNotPrimitive(this, heap_object, scratch, target, distance, kUnsignedLessThan);
    }

    #[inline]
    pub unsafe fn DecodeField<const N: i32, const M: i32>(this: *mut Self, reg: Register) {
        if N != 0 {
            Assembler::shrq_Register(this as *mut Assembler, reg, Immediate::new(N));
        }
        Assembler::andq_Register_Immediate(this as *mut Assembler, reg, Immediate::new(M));
    }
}

pub const MacroAssembler_DecodeField_BitField_u32_0_3_u8_shift: i32 = base_kShift_185f4;

pub const MacroAssembler_DecodeField_BitField_i32_0_10_shift: i32 = base_kShift_185f4;

pub const MacroAssembler_DecodeField_da9e_shift: i32 = BitFieldUnion_9d51::kShift;

pub const MacroAssembler_DecodeField_BitField_ElementsKind_2_6_u8_shift: i32 = base_kShift_e82a8;

pub const MacroAssembler_DecodeField_da9e_mask: i32 = BitFieldUnion_9d51::kMask >> BitFieldUnion_9d51::kShift;

pub const MacroAssembler_DecodeField_BitField_ElementsKind_2_6_u8_mask: i32 =
    BitField_ElementsKind_2_6_u8::base_kMask_02778 as i32 >> base_kShift_e82a8;

pub const MacroAssembler_DecodeField_BitField_u32_0_3_u8_mask: i32 =
    BitField_u32_0_3_u8::base_kMask_94db8 as i32 >> base_kShift_185f4;

pub const MacroAssembler_DecodeField_BitField_i32_0_10_mask: i32 =
    (BitField_i32_0_10::base_kMask_8d526 >> base_kShift_185f4) as i32;

impl MacroAssembler {
    // ---------------------------------------------------------------------------
    // Support functions.

    /// Load the global proxy from the current context.
    #[inline]
    pub unsafe fn LoadGlobalProxy(this: *mut Self, dst: Register) {
        Self::LoadNativeContextSlot(this, dst, Context::GLOBAL_PROXY_INDEX as i32);
    }

    /// Convenience function: Same as above, but takes the fid instead.
    #[inline]
    pub unsafe fn CallRuntime(this: *mut Self, fid: Runtime_FunctionId) {
        let function = Runtime::FunctionForId(fid);
        Self::CallRuntime_Function_ptr(this, function, (*function).nargs as i32);
    }

    /// Convenience function: Same as above, but takes the fid instead.
    #[inline]
    pub unsafe fn CallRuntime_i32(this: *mut Self, fid: Runtime_FunctionId, num_arguments: i32) {
        Self::CallRuntime_Function_ptr(this, Runtime::FunctionForId(fid), num_arguments);
    }

    pub const kSmiShift: i32 = kSmiTagSize + kSmiShiftSize;
}

// -----------------------------------------------------------------------------
// Static helper functions.

/// Generate an Operand for loading a field from an object.
#[inline]
pub unsafe fn FieldOperand(object: Register, offset: i32) -> Operand {
    rt::local!(v_1, Operand);
    Operand::ctor_Register_i32(v_1, object, offset.wrapping_sub(kHeapObjectTag));
    *v_1
}

/// For compatibility with platform-independent code.
#[inline]
pub unsafe fn FieldMemOperand(object: Register, offset: i32) -> Operand {
    rt::local!(v_1, Operand);
    Operand::ctor_Register_i32(v_1, object, offset.wrapping_sub(kHeapObjectTag));
    *v_1
}

/// Generate an Operand for loading a field from an object. Object pointer is a
/// compressed pointer when pointer compression is enabled.
#[inline]
pub unsafe fn FieldOperand_TaggedRegister(mut object: TaggedRegister, offset: i32) -> Operand {
    rt::local!(v_1, Operand);
    Operand::ctor_Register_Register_ScaleFactor_i32(
        v_1,
        kPtrComprCageBaseRegister,
        TaggedRegister::reg(&raw mut object),
        times_1,
        offset.wrapping_sub(kHeapObjectTag),
    );
    *v_1
}

/// Generate an Operand for loading an indexed field from an object.
#[inline]
pub unsafe fn FieldOperand_Register(object: Register, index: Register, scale: ScaleFactor, offset: i32) -> Operand {
    rt::local!(v_1, Operand);
    Operand::ctor_Register_Register_ScaleFactor_i32(v_1, object, index, scale, offset.wrapping_sub(kHeapObjectTag));
    *v_1
}

/// Provides access to exit frame stack space (not GC-ed).
#[inline]
pub unsafe fn ExitFrameStackSlotOperand(offset: i32) -> Operand {
    rt::local!(v_1, Operand);
    Operand::ctor_Register_i32(v_1, rsp, offset);
    *v_1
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
