// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/code-inl.h, src/objects/code.cc, src/objects/code.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{kHeapObjectTag, kNullAddress, kNullTrustedPointerHandle};
use crate::include::v8_source_location::SourceLocation;
use crate::opaque::{HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::atomicops::{Relaxed_Load_i32, Relaxed_Store_i16, Relaxed_Store_i32};
use crate::src::base::bit_field::{
    BitField_CodeKind_0_4, BitField_bool_4_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1,
    BitField_bool_8_1, BitField_bool_9_1, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4, base_kShift_1b599,
    base_kShift_20d63, base_kShift_2d3a5, base_kShift_aba77,
};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_f7a63, base_CmpNEImpl_T_T_425_e82cf};
use crate::src::base::memory::Memory;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::builtins::builtins::{
    Builtin, Builtins, IsBaselineTrampolineBuiltin, IsInterpreterTrampolineBuiltin, tiering_builtin,
};
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::codegen::reloc_info::{
    FLUSH_ICACHE_IF_NEEDED, RelocInfo, RelocIterator, RelocIteratorBase, WritableRelocInfo, WritableRelocIterator,
    kAllModesMask,
};
use crate::src::codegen::safepoint_table_base::kSafepointTableStackSlotsOffset;
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, thread_isolation_jit_allocation_type};
use crate::src::common::globals::{
    AcquireLoadTag, RelaxedLoadTag, RelaxedStoreTag, kAcquireLoad, kFunctionExitBytecodeOffset, kInt16Size, kInt32Size,
    kIntSize, kJSDispatchHandleSize, kNullJSDispatchHandle, kObjectAlignmentMask, kRelaxedLoad, kRelaxedStore,
    kSystemPointerSize, kTaggedSize, kUInt16Size, kUInt32Size,
};
use crate::src::copies::base::logging::CmpEQImpl_CodeKind_CodeKind;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_u8_ptr_i32_i32;
use crate::src::deoptimizer::deoptimize_reason::{LazyDeoptimizeReason, lazy_deoptimize_reason};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, SbxCast_InterpreterData_4e13, TryCast_Tagged_BytecodeArray_ptr,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_T_SourceLocation_390_46caf, internal_TrustedCast_T_SourceLocation_390_8b37f,
    internal_UncheckedCast_T_244_a746d, internal_UncheckedCast_Tagged_Object_244_56155,
};
use crate::src::objects::code_kind::{
    CodeKind, CodeKindIsOptimizedJSFunction, CodeKindUsesBytecodeOffsetTable, CodeKindUsesDeoptimizationData, code_kind,
};
use crate::src::objects::deoptimization_data::{DeoptimizationData, DeoptimizationLiteralArray};
use crate::src::objects::fixed_array::ProtectedFixedArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::instance_type::{IsContext, IsJSReceiver, IsMap, IsPropertyCell};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_5761, Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedField, TaggedField_Object_20_25a8, TaggedField_e74b};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::code_entrypoint_tag::{
    CodeEntrypointTag, kBytecodeHandlerEntrypointTag, kCodeEntrypointTagForTesting, kDisabledBuiltinEntrypointTag,
    kInvalidEntrypointTag, kJSEntrypointTag, kRegExpEntrypointTag, kWasmEntrypointTag,
};
use crate::src::sandbox::code_sandboxing_mode::{CodeSandboxingMode, code_sandboxing_mode};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::utils::utils::BytecodeOffset;
use rt::offset_of;

impl GcSafeCode {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Use with care, this casts away knowledge that we're dealing with a
    /// special-semantics object.
    #[inline]
    pub unsafe fn UnsafeCastToCode(this: *const Self) -> *const Code { this as *const Code }

    /// Safe accessors (these just forward to Code methods).
    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize {
        Code::instruction_start(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn is_builtin(this: *const Self) -> bool { Code::is_builtin(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn builtin_id(this: *const Self) -> Builtin { Code::builtin_id(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> CodeKind { Code::kind(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn is_interpreter_trampoline_builtin(this: *const Self) -> bool {
        Code::is_interpreter_trampoline_builtin(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn is_baseline_trampoline_builtin(this: *const Self) -> bool {
        Code::is_baseline_trampoline_builtin(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn is_baseline_leave_frame_builtin(this: *const Self) -> bool {
        Code::is_baseline_leave_frame_builtin(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn has_instruction_stream(this: *const Self) -> bool {
        Code::has_instruction_stream(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn is_maglevved(this: *const Self) -> bool { Code::is_maglevved(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn is_turbofanned(this: *const Self) -> bool { Code::is_turbofanned(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn has_tagged_outgoing_params(this: *const Self) -> bool {
        Code::has_tagged_outgoing_params(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn marked_for_deoptimization(this: *const Self) -> bool {
        Code::marked_for_deoptimization(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn raw_instruction_stream(this: *const Self) -> Tagged_Object {
        Code::raw_instruction_stream(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> u32 { Code::stack_slots(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { Code::parameter_count(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        Code::parameter_count_without_receiver(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn constant_pool(this: *const Self) -> usize { Code::constant_pool(Self::UnsafeCastToCode(this)) }

    #[inline]
    pub unsafe fn safepoint_table_address(this: *const Self) -> usize {
        Code::safepoint_table_address(Self::UnsafeCastToCode(this))
    }

    #[inline]
    pub unsafe fn GetOffsetFromInstructionStart(this: *const Self, isolate: *mut Isolate, pc: usize) -> i32 {
        Code::GetOffsetFromInstructionStart(Self::UnsafeCastToCode(this), isolate, pc)
    }

    #[inline]
    pub unsafe fn InstructionStart(this: *const Self, isolate: *mut Isolate, pc: usize) -> usize {
        Code::InstructionStart(Self::UnsafeCastToCode(this), isolate, pc)
    }

    #[inline]
    pub unsafe fn CanDeoptAt(this: *const Self, isolate: *mut Isolate, pc: usize) -> bool {
        if !Code::uses_deoptimization_data(Self::UnsafeCastToCode(this)) {
            return false;
        }
        let deopt_data = internal_UncheckedCast_T_244_a746d::<ProtectedFixedArray, DeoptimizationData>(
            Code::unchecked_deoptimization_data(Self::UnsafeCastToCode(this)),
        );
        let code_start_address = Self::instruction_start(this);
        let mut i: u32 = 0;
        while i < DeoptimizationData::DeoptCount(deopt_data.op_arrow()) {
            'next: {
                if DeoptimizationData::Pc(deopt_data.op_arrow(), i as i32).value() == -1 {
                    break 'next;
                }
                let address = code_start_address
                    .wrapping_add(DeoptimizationData::Pc(deopt_data.op_arrow(), i as i32).value() as usize);
                if address == pc
                    && DeoptimizationData::GetBytecodeOffsetOrBuiltinContinuationId(deopt_data.op_arrow(), i as i32)
                        .op_ne(BytecodeOffset::None_())
                {
                    return true;
                }
            }
            i += 1;
        }
        false
    }
}

impl Code {
    #[inline]
    pub unsafe fn instruction_size(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base.base, Self::kInstructionSizeOffset as usize)
    }

    #[inline]
    pub unsafe fn set_instruction_size(this: *mut Self, value: i32) {
        HeapObject::WriteField::<i32>(&raw const (*this).base.base.base, Self::kInstructionSizeOffset as usize, value);
    }

    #[inline]
    pub unsafe fn metadata_size(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base.base, Self::kMetadataSizeOffset as usize)
    }

    #[inline]
    pub unsafe fn set_metadata_size(this: *mut Self, value: i32) {
        HeapObject::WriteField::<i32>(&raw const (*this).base.base.base, Self::kMetadataSizeOffset as usize, value);
    }

    /// [handler_table_offset]: The offset where the exception handler table
    /// starts.
    #[inline]
    pub unsafe fn handler_table_offset(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base.base, Self::kHandlerTableOffsetOffset as usize)
    }

    #[inline]
    pub unsafe fn set_handler_table_offset(this: *mut Self, value: i32) {
        HeapObject::WriteField::<i32>(
            &raw const (*this).base.base.base,
            Self::kHandlerTableOffsetOffset as usize,
            value,
        );
    }

    /// [code_comments_offset]: Offset of the code comment section.
    #[inline]
    pub unsafe fn code_comments_offset(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base.base, Self::kCodeCommentsOffsetOffset as usize)
    }

    #[inline]
    pub unsafe fn set_code_comments_offset(this: *mut Self, value: i32) {
        HeapObject::WriteField::<i32>(
            &raw const (*this).base.base.base,
            Self::kCodeCommentsOffsetOffset as usize,
            value,
        );
    }

    /// [unwinding_info_offset]: Offset of the unwinding info section.
    #[inline]
    pub unsafe fn set_unwinding_info_offset(this: *mut Self, value: i32) {
        HeapObject::WriteField::<i32>(
            &raw const (*this).base.base.base,
            Self::kUnwindingInfoOffsetOffset as usize,
            value,
        );
    }

    #[inline]
    pub unsafe fn unwinding_info_offset(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base.base, Self::kUnwindingInfoOffsetOffset as usize)
    }

    /// [parameter_count]: The number of formal parameters, including the
    /// receiver. Currently only available for optimized functions.
    /// TODO(saelo): make this always available. This is just a matter of figuring
    /// out how to obtain the parameter count during code generation when no
    /// BytecodeArray is available from which it can be copied.
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 {
        HeapObject::ReadField::<u16>(&raw const (*this).base.base.base, Self::kParameterCountOffset as usize)
    }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, value: u16) {
        HeapObject::WriteField::<u16>(&raw const (*this).base.base.base, Self::kParameterCountOffset as usize, value);
    }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        Self::parameter_count(this).wrapping_sub(1)
    }

    /// [deoptimization_data]: Array containing data for deopt for non-baseline
    /// code.
    #[inline]
    pub unsafe fn deoptimization_data(this: *const Self) -> internal_Tagged_c3d49<DeoptimizationData> {
        // It's important to CHECK that the Code object uses deoptimization data. We
        // trust optimized code to have deoptimization data here, but the reference to
        // this code might be corrupted, such that we get type confusion on this field
        // in cases where we assume that it must be optimized code.
        rt::check!(Self::uses_deoptimization_data(this), V8_Fatal, c"uses_deoptimization_data()");
        internal_TrustedCast_T_SourceLocation_390_8b37f::<TrustedObject, DeoptimizationData>(
            TrustedObject::ReadProtectedPointerField::<TrustedObject>(
                &raw const (*this).base.base,
                Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// [deoptimization_data]: Array containing data for deopt for non-baseline
    /// code.
    #[inline]
    pub unsafe fn set_deoptimization_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<DeoptimizationData>,
        mode: WriteBarrierMode,
    ) {
        rt::check!(Self::uses_deoptimization_data(this), V8_Fatal, c"uses_deoptimization_data()");
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_2b277::<DeoptimizationData>(value),
        );
        WriteBarrier::ForProtectedPointer(
            <internal_Tagged_c3d49<TrustedObject>>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
            ),
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_2b277::<DeoptimizationData>(value),
            mode,
        );
    }

    /// Whether this type of Code uses deoptimization data, in which case the
    /// deoptimization_data field will be populated.
    #[inline]
    pub unsafe fn uses_deoptimization_data(this: *const Self) -> bool {
        CodeKindUsesDeoptimizationData(Self::kind(this))
    }

    /// If neither deoptimization data nor bytecode/interpreter data are used
    /// (e.g. for builtin code), the respective field will contain Smi::zero().
    #[inline]
    pub unsafe fn clear_deoptimization_data_and_interpreter_data(this: *mut Self) {
        TrustedObject::ClearProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
        );
    }

    #[inline]
    pub unsafe fn has_deoptimization_data_or_interpreter_data(this: *const Self) -> bool {
        !TrustedObject::IsProtectedPointerFieldEmpty(
            &raw const (*this).base.base,
            Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
        )
    }

    /// [bytecode_or_interpreter_data]: BytecodeArray or InterpreterData for
    /// baseline code.
    #[inline]
    pub unsafe fn bytecode_or_interpreter_data(this: *const Self) -> Tagged_5761 {
        // It's important to CHECK that the Code object is baseline code. We trust
        // baseline code to have bytecode/interpreter data here, but the reference to
        // this code might be corrupted, such that we get type confusion on this field
        // in cases where we assume that it must be baseline code.
        let _cmp = CmpEQImpl_CodeKind_CodeKind(Self::kind(this), code_kind::BASELINE);
        rt::check!(_cmp, V8_Fatal, c"kind() == CodeKind::BASELINE");
        internal_TrustedCast_T_SourceLocation_390_46caf::<TrustedObject, BytecodeArray, InterpreterData>(
            TrustedObject::ReadProtectedPointerField::<TrustedObject>(
                &raw const (*this).base.base,
                Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_bytecode_or_interpreter_data(this: *mut Self, value: Tagged_5761, mode: WriteBarrierMode) {
        let _cmp = CmpEQImpl_CodeKind_CodeKind(Self::kind(this), code_kind::BASELINE);
        rt::check!(_cmp, V8_Fatal, c"kind() == CodeKind::BASELINE");
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_847ed::<
                internal_Union_e13b5<BytecodeArray, InterpreterData>,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            <internal_Tagged_c3d49<TrustedObject>>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
            ),
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_847ed::<
                internal_Union_e13b5<BytecodeArray, InterpreterData>,
            >(value),
            mode,
        );
    }

    /// Returns the bytecode array for baseline code. It's allowed to be called
    /// only for baseline code.
    #[inline]
    pub unsafe fn GetBaselineBytecodeArray(this: *const Self) -> internal_Tagged_c3d49<BytecodeArray> {
        let data = Self::bytecode_or_interpreter_data(this);
        let mut bytecode_array = <internal_Tagged_c3d49<BytecodeArray>>::new();
        if TryCast_Tagged_BytecodeArray_ptr::<BytecodeArray, InterpreterData>(data, &raw mut bytecode_array) {
            return bytecode_array;
        }
        InterpreterData::bytecode_array(SbxCast_InterpreterData_4e13(data, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    /// [source_position_table]: ByteArray for the source positions table for
    /// non-baseline code.
    #[inline]
    pub unsafe fn source_position_table(this: *const Self) -> internal_Tagged_c3d49<TrustedByteArray> {
        TrustedObject::ReadProtectedPointerField::<TrustedByteArray>(
            &raw const (*this).base.base,
            Self::kPositionTableOffset as i32,
        )
    }

    /// [source_position_table]: ByteArray for the source positions table for
    /// non-baseline code.
    #[inline]
    pub unsafe fn set_source_position_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedByteArray>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kPositionTableOffset as i32,
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_2b277::<TrustedByteArray>(value),
        );
        WriteBarrier::ForProtectedPointer(
            <internal_Tagged_c3d49<TrustedObject>>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(&raw const (*this).base.base, Self::kPositionTableOffset as i32),
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_2b277::<TrustedByteArray>(value),
            mode,
        );
    }

    /// [bytecode_offset_table]: ByteArray for the bytecode offset for baseline
    /// code.
    #[inline]
    pub unsafe fn bytecode_offset_table(this: *const Self) -> internal_Tagged_c3d49<TrustedByteArray> {
        TrustedObject::ReadProtectedPointerField::<TrustedByteArray>(
            &raw const (*this).base.base,
            Self::kPositionTableOffset as i32,
        )
    }

    /// [bytecode_offset_table]: ByteArray for the bytecode offset for baseline
    /// code.
    #[inline]
    pub unsafe fn set_bytecode_offset_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedByteArray>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kPositionTableOffset as i32,
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_2b277::<TrustedByteArray>(value),
        );
        WriteBarrier::ForProtectedPointer(
            <internal_Tagged_c3d49<TrustedObject>>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(&raw const (*this).base.base, Self::kPositionTableOffset as i32),
            <internal_Tagged_c3d49<TrustedObject>>::internal_new_T_768_2b277::<TrustedByteArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_source_position_table_or_bytecode_offset_table(this: *const Self) -> bool {
        <TaggedField<Object, 12>>::internal_load_Tagged_HeapObject_i32_bd42d::<12>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
        .base
        .op_ne::<1>(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn has_source_position_table(this: *const Self) -> bool {
        let has_table = Self::has_source_position_table_or_bytecode_offset_table(this)
            && !CodeKindUsesBytecodeOffsetTable(Self::kind(this));
        has_table
    }

    #[inline]
    pub unsafe fn clear_source_position_table_and_bytecode_offset_table(this: *mut Self) {
        <TaggedField<Object, 12>>::store_Tagged_Object::<12>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
    }

    /// [wrapper] The CodeWrapper for this Code. When the sandbox is enabled, the
    /// Code object lives in trusted space outside of the sandbox, but the wrapper
    /// object lives inside the main heap and therefore inside the sandbox. As
    /// such, the wrapper object can be used in cases where a Code object needs to
    /// be referenced alongside other tagged pointer references (so for example
    /// inside a FixedArray).
    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, value: internal_Tagged_c3d49<CodeWrapper>, mode: WriteBarrierMode) {
        <TaggedField<CodeWrapper, 16>>::store::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_CompressedMaybeObjectSlot::<CodeWrapper>(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kWrapperOffset as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn wrapper(this: *const Self) -> internal_Tagged_c3d49<CodeWrapper> {
        let value = <TaggedField<CodeWrapper, 16>>::internal_load_Tagged_HeapObject_i32_bc127::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn SourcePositionTable(
        this: *const Self,
        isolate: *mut Isolate,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo>,
    ) -> internal_Tagged_c3d49<TrustedByteArray> {
        if Self::kind(this) == code_kind::BASELINE {
            return BytecodeArray::SourcePositionTable(
                SharedFunctionInfo::GetBytecodeArray_Isolate(sfi.op_arrow(), isolate).op_arrow(),
            );
        }
        if !Self::has_source_position_table(this) {
            return Factory::empty_trusted_byte_array(Isolate::factory(isolate)).internal_op_deref_const_a21ff();
        }
        Self::source_position_table(this)
    }

    #[inline]
    pub unsafe fn body_size(this: *const Self) -> i32 {
        Self::instruction_size(this).wrapping_add(Self::metadata_size(this))
    }

    #[inline]
    pub unsafe fn instruction_end(this: *const Self) -> usize {
        Self::instruction_start(this).wrapping_add(Self::instruction_size(this) as usize)
    }

    #[inline]
    pub unsafe fn metadata_start(this: *const Self) -> usize {
        if Self::has_instruction_stream(this) {
            return Self::instruction_start(this).wrapping_add(Self::instruction_size(this) as usize);
        }
        // An embedded builtin. Remapping is irrelevant wrt the metadata section so
        // we can simply use the global blob.
        // TODO(jgruber): Consider adding this as a physical Code field to avoid the
        // lookup. Alternatively, rename this (and callers) to camel-case to clarify
        // it's more than a simple accessor.
        EmbeddedData::MetadataStartOf(&EmbeddedData::FromBlob(), Self::builtin_id(this))
    }

    /// The following functions include support for short builtin calls:
    ///
    /// When builtins un-embedding is enabled for the Isolate
    /// (see Isolate::is_short_builtin_calls_enabled()) then both embedded and
    /// un-embedded builtins might be exeuted and thus two kinds of |pc|s might
    /// appear on the stack.
    /// Unlike the paremeterless versions of the functions above the below variants
    /// ensure that the instruction start correspond to the given |pc| value.
    /// Thus for off-heap trampoline InstructionStream objects the result might be
    /// the instruction start/end of the embedded code stream or of un-embedded
    /// one. For normal InstructionStream objects these functions just return the
    /// instruction_start/end() values.
    /// TODO(11527): remove these versions once the full solution is ready.
    #[inline]
    pub unsafe fn InstructionStart(this: *const Self, isolate: *mut Isolate, pc: usize) -> usize {
        if Self::has_instruction_stream(this) {
            return Self::instruction_start(this);
        }
        // Note we intentionally don't bounds-check that `pc` is within the returned
        // instruction area.
        EmbeddedData::InstructionStartOf(&EmbeddedData::FromBlobForPc(isolate, pc), Self::builtin_id(this))
    }

    #[inline]
    pub unsafe fn GetOffsetFromInstructionStart(this: *const Self, isolate: *mut Isolate, pc: usize) -> i32 {
        let offset = pc.wrapping_sub(Self::InstructionStart(this, isolate, pc));
        offset as i32
    }

    #[inline]
    pub unsafe fn metadata_end(this: *const Self) -> usize {
        Self::metadata_start(this).wrapping_add(Self::metadata_size(this) as usize)
    }

    #[inline]
    pub unsafe fn safepoint_table_address(this: *const Self) -> usize {
        Self::metadata_start(this).wrapping_add(Self::safepoint_table_offset(this) as usize)
    }

    #[inline]
    pub unsafe fn safepoint_table_size(this: *const Self) -> i32 {
        Self::handler_table_offset(this).wrapping_sub(Self::safepoint_table_offset(this))
    }

    #[inline]
    pub unsafe fn handler_table_address(this: *const Self) -> usize {
        Self::metadata_start(this).wrapping_add(Self::handler_table_offset(this) as usize)
    }

    #[inline]
    pub unsafe fn handler_table_size(this: *const Self) -> i32 {
        Self::constant_pool_offset(this).wrapping_sub(Self::handler_table_offset(this))
    }

    #[inline]
    pub unsafe fn has_handler_table(this: *const Self) -> bool { Self::handler_table_size(this) > 0 }

    #[inline]
    pub unsafe fn constant_pool_size(this: *const Self) -> i32 {
        Self::code_comments_offset(this).wrapping_sub(Self::constant_pool_offset(this));
        0
    }

    #[inline]
    pub unsafe fn has_constant_pool(this: *const Self) -> bool { Self::constant_pool_size(this) > 0 }

    /// Unchecked accessors to be used during GC.
    #[inline]
    pub unsafe fn unchecked_deoptimization_data(this: *const Self) -> internal_Tagged_c3d49<ProtectedFixedArray> {
        internal_UncheckedCast_T_244_a746d::<TrustedObject, ProtectedFixedArray>(
            TrustedObject::ReadProtectedPointerField::<TrustedObject>(
                &raw const (*this).base.base,
                Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn relocation_start(this: *const Self) -> *mut u8 {
        if Self::has_instruction_stream(this) {
            InstructionStream::relocation_start(Self::instruction_stream(this).op_arrow())
        } else {
            std::ptr::null_mut::<u8>()
        }
    }

    #[inline]
    pub unsafe fn relocation_end(this: *const Self) -> *mut u8 {
        if Self::has_instruction_stream(this) {
            InstructionStream::relocation_end(Self::instruction_stream(this).op_arrow())
        } else {
            std::ptr::null_mut::<u8>()
        }
    }

    #[inline]
    pub unsafe fn relocation_size(this: *const Self) -> i32 {
        if Self::has_instruction_stream(this) {
            InstructionStream::relocation_size(Self::instruction_stream(this).op_arrow())
        } else {
            0
        }
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, isolate: *mut Isolate, inner_pointer: usize) -> bool {
        let start = Self::InstructionStart(this, isolate, inner_pointer);
        if inner_pointer < start {
            return false;
        }
        inner_pointer < start.wrapping_add(Self::instruction_size(this) as usize)
    }

    /// The size of the associated InstructionStream object, if it exists.
    #[inline]
    pub unsafe fn InstructionStreamObjectSize(this: *const Self) -> i32 {
        InstructionStream::SizeFor(Self::body_size(this))
    }

    /// TODO(jgruber): This function tries to account for various parts of the
    /// object graph, but is incomplete. Take it as a lower bound for the memory
    /// associated with this Code object.
    #[inline]
    pub unsafe fn SizeIncludingMetadata(this: *const Self) -> i32 {
        let mut size = Self::InstructionStreamObjectSize(this);
        size = size.wrapping_add(Self::relocation_size(this));
        if Self::uses_deoptimization_data(this) {
            size = size.wrapping_add(HeapObject::Size(Self::deoptimization_data(this).op_arrow() as *const HeapObject));
        }
        size
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> CodeKind {
        BitField_CodeKind_0_4::base_decode_u32_b9b77::<{ BitField_CodeKind_0_4::base_kMask_1c511 }, { base_kShift_185f4 }>(
            Self::flags(this, kRelaxedLoad),
        )
    }

    #[inline]
    pub unsafe fn GetBytecodeOffsetForBaselinePC(
        this: *mut Self,
        baseline_pc: usize,
        bytecodes: internal_Tagged_c3d49<BytecodeArray>,
    ) -> i32 {
        rt::check!(!Self::is_baseline_trampoline_builtin(this), V8_Fatal, c"!is_baseline_trampoline_builtin()");
        if Self::is_baseline_leave_frame_builtin(this) {
            return kFunctionExitBytecodeOffset;
        }
        // Make sure the provided bytecode array matches the bytecode offset table.
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(
            bytecodes,
            Self::GetBaselineBytecodeArray(this),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes == GetBaselineBytecodeArray()");
        rt::local!(offset_iterator, BytecodeOffsetIterator);
        BytecodeOffsetIterator::ctor_Tagged_TrustedByteArray(
            offset_iterator,
            Self::bytecode_offset_table(this),
            bytecodes,
        );
        let _offset_iterator = rt::guard(offset_iterator);
        let pc_offset = baseline_pc.wrapping_sub(Self::instruction_start(this));
        BytecodeOffsetIterator::AdvanceToPCOffset(offset_iterator, pc_offset);
        BytecodeOffsetIterator::current_bytecode_offset(offset_iterator)
    }

    #[inline]
    pub unsafe fn GetBaselinePCForBytecodeOffset(
        this: *mut Self,
        bytecode_offset: i32,
        position: Code_BytecodeToPCPosition,
        bytecodes: internal_Tagged_c3d49<BytecodeArray>,
    ) -> usize {
        // The following check ties together the bytecode being executed in
        // Generate_BaselineOrInterpreterEntry with the bytecode that was used to
        // compile this baseline code. Together, this ensures that we don't OSR into a
        // wrong code object.
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(
            bytecodes,
            Self::GetBaselineBytecodeArray(this),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes == GetBaselineBytecodeArray()");
        rt::local!(offset_iterator, BytecodeOffsetIterator);
        BytecodeOffsetIterator::ctor_Tagged_TrustedByteArray(
            offset_iterator,
            Self::bytecode_offset_table(this),
            bytecodes,
        );
        let _offset_iterator = rt::guard(offset_iterator);
        BytecodeOffsetIterator::AdvanceToBytecodeOffset(offset_iterator, bytecode_offset);
        let pc: usize = if position == Self::kPcAtStartOfBytecode {
            BytecodeOffsetIterator::current_pc_start_offset(offset_iterator)
        } else {
            BytecodeOffsetIterator::current_pc_end_offset(offset_iterator)
        };
        pc
    }

    #[inline]
    pub unsafe fn GetBaselineStartPCForBytecodeOffset(
        this: *mut Self,
        bytecode_offset: i32,
        bytecodes: internal_Tagged_c3d49<BytecodeArray>,
    ) -> usize {
        Self::GetBaselinePCForBytecodeOffset(this, bytecode_offset, Self::kPcAtStartOfBytecode, bytecodes)
    }

    #[inline]
    pub unsafe fn GetBaselineEndPCForBytecodeOffset(
        this: *mut Self,
        bytecode_offset: i32,
        bytecodes: internal_Tagged_c3d49<BytecodeArray>,
    ) -> usize {
        Self::GetBaselinePCForBytecodeOffset(this, bytecode_offset, Self::kPcAtEndOfBytecode, bytecodes)
    }

    /// Returns the PC of the next bytecode in execution order.
    /// If the bytecode at the given offset is JumpLoop, the PC of the jump target
    /// is returned. Other jumps are not allowed.
    /// For other bytecodes this is equivalent to
    /// GetBaselineEndPCForBytecodeOffset.
    #[inline]
    pub unsafe fn GetBaselinePCForNextExecutedBytecode(
        this: *mut Self,
        bytecode_offset: i32,
        mut bytecodes: internal_Tagged_c3d49<BytecodeArray>,
    ) -> usize {
        let _cmp = CmpEQImpl_CodeKind_CodeKind(Self::kind(this), code_kind::BASELINE);
        rt::check!(_cmp, V8_Fatal, c"kind() == CodeKind::BASELINE");
        rt::local!(offset_iterator, BytecodeOffsetIterator);
        BytecodeOffsetIterator::ctor_Tagged_TrustedByteArray(
            offset_iterator,
            Self::bytecode_offset_table(this),
            bytecodes,
        );
        let _offset_iterator = rt::guard(offset_iterator);
        let bytecodes_handle = Handle::<BytecodeArray>::new_usize_ptr(&raw mut bytecodes as *mut usize);
        rt::local!(bytecode_iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(bytecode_iterator, bytecodes_handle, bytecode_offset);
        let _bytecode_iterator = rt::guard(bytecode_iterator);
        let bytecode = BytecodeArrayIterator::current_bytecode(bytecode_iterator);
        if bytecode == bytecode::kJumpLoop {
            Self::GetBaselineStartPCForBytecodeOffset(
                this,
                BytecodeArrayIterator::GetJumpTargetOffset(bytecode_iterator),
                bytecodes,
            )
        } else {
            Self::GetBaselineEndPCForBytecodeOffset(this, bytecode_offset, bytecodes)
        }
    }
}

#[inline]
pub unsafe fn CodeKindHasTaggedOutgoingParams(kind: CodeKind) -> bool {
    kind != code_kind::JS_TO_WASM_FUNCTION && kind != code_kind::C_WASM_ENTRY && kind != code_kind::WASM_FUNCTION
}

impl Code {
    /// Tells whether the outgoing parameters of this code are tagged pointers.
    #[inline]
    pub unsafe fn has_tagged_outgoing_params(this: *const Self) -> bool {
        CodeKindHasTaggedOutgoingParams(Self::kind(this)) && Self::builtin_id(this) != builtin::WasmCompileLazy
    }

    #[inline]
    pub unsafe fn is_disabled_builtin(this: *const Self) -> bool {
        BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>(Self::flags(
            this,
            kRelaxedLoad,
        ))
    }

    #[inline]
    pub unsafe fn set_is_disabled_builtin(this: *mut Self, value: bool) {
        let previous = Self::flags(this, kRelaxedLoad) as i32;
        let updated = BitField_bool_4_1::update_u32_bool::<{ BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
            previous as u32,
            value,
        ) as i32;
        Self::set_flags(this, updated as u32, kRelaxedStore);
    }

    /// [is_context_specialized]: Tells whether the code object was specialized to
    /// a constant context.
    #[inline]
    pub unsafe fn is_context_specialized(this: *const Self) -> bool {
        BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(Self::flags(
            this,
            kRelaxedLoad,
        ))
    }

    /// [is_turbofanned]: Tells whether the code object was generated by the
    /// TurboFan optimizing compiler.
    #[inline]
    pub unsafe fn is_turbofanned(this: *const Self) -> bool {
        BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>(Self::flags(
            this,
            kRelaxedLoad,
        ))
    }

    /// [is_maglevved]: Tells whether the code object was generated by the
    /// Maglev optimizing compiler.
    #[inline]
    pub unsafe fn is_maglevved(this: *const Self) -> bool { Self::kind(this) == code_kind::MAGLEV }

    #[inline]
    pub unsafe fn inlined_bytecode_size(this: *const Self) -> u32 {
        let size = Relaxed_Load_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kInlinedBytecodeSizeOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *const i32,
        ) as u32;
        size
    }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(this: *mut Self, size: u32) {
        Relaxed_Store_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kInlinedBytecodeSizeOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
            size as i32,
        );
    }

    /// For optimized on-heap wasm-js wrappers, we repurpose the (otherwise unused)
    /// 32-bit InlinedBytecodeSize field to encode two 16 values needed for scanning
    /// the frame: the count and starting offset of incoming tagged parameters.
    /// TODO(wasm): Eventually the wrappers should be managed off-heap by the wasm
    /// engine. Remove these accessors when that is the case.
    #[inline]
    pub unsafe fn set_wasm_js_tagged_parameter_count(this: *mut Self, count: u16) {
        Relaxed_Store_i16(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kInlinedBytecodeSizeOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *mut i16,
            count as i16,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_js_first_tagged_parameter(this: *mut Self, count: u16) {
        Relaxed_Store_i16(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kInlinedBytecodeSizeOffset as usize)
                .wrapping_add(2)
                .wrapping_sub(kHeapObjectTag as usize) as *mut i16,
            count as i16,
        );
    }

    #[inline]
    pub unsafe fn osr_offset(this: *const Self) -> BytecodeOffset {
        BytecodeOffset::new(Relaxed_Load_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kOsrOffsetOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *const i32,
        ))
    }

    #[inline]
    pub unsafe fn set_osr_offset(this: *mut Self, offset: BytecodeOffset) {
        Relaxed_Store_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kOsrOffsetOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
            offset.ToInt(),
        );
    }

    /// [stack_slots]: If {uses_safepoint_table()}, the number of stack slots
    /// reserved in the code prologue; otherwise 0.
    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> u32 {
        if Self::safepoint_table_size(this) == 0 {
            return 0;
        }
        const { assert!(kSafepointTableStackSlotsOffset == 0) };
        *Memory::<u32>(Self::safepoint_table_address(this) + kSafepointTableStackSlotsOffset as usize)
    }

    #[inline]
    pub unsafe fn marked_for_deoptimization(this: *const Self) -> bool {
        BitField_bool_7_1::base_decode_u32_37bc9::<{ BitField_bool_7_1::base_kMask_b92b5 }>(Self::flags(
            this,
            kRelaxedLoad,
        ))
    }

    #[inline]
    pub unsafe fn set_marked_for_deoptimization(this: *mut Self, flag: bool) {
        let previous = Self::flags(this, kRelaxedLoad) as i32;
        let updated = BitField_bool_7_1::update_u32_bool::<{ BitField_bool_7_1::base_kMask_b92b5 }, { base_kShift_0b8df }>(
            previous as u32,
            flag,
        ) as i32;
        Self::set_flags(this, updated as u32, kRelaxedStore);
    }

    /// [embedded_objects_cleared]: If CodeKindIsOptimizedJSFunction(kind), tells
    /// whether the embedded objects in the code marked for deoptimization were
    /// cleared. Note that embedded_objects_cleared() implies
    /// marked_for_deoptimization().
    #[inline]
    pub unsafe fn embedded_objects_cleared(this: *const Self) -> bool {
        BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>(Self::flags(
            this,
            kRelaxedLoad,
        ))
    }

    #[inline]
    pub unsafe fn set_embedded_objects_cleared(this: *mut Self, flag: bool) {
        let previous = Self::flags(this, kRelaxedLoad) as i32;
        let updated = BitField_bool_8_1::update_u32_bool::<{ BitField_bool_8_1::base_kMask_60a10 }, { base_kShift_20d63 }>(
            previous as u32,
            flag,
        ) as i32;
        Self::set_flags(this, updated as u32, kRelaxedStore);
    }

    #[inline]
    pub unsafe fn can_have_weak_objects(this: *const Self) -> bool {
        BitField_bool_9_1::base_decode_u32_37bc9::<{ BitField_bool_9_1::base_kMask_fa0a0 }>(Self::flags(
            this,
            kRelaxedLoad,
        ))
    }

    #[inline]
    pub unsafe fn set_can_have_weak_objects(this: *mut Self, value: bool) {
        let previous = Self::flags(this, kRelaxedLoad) as i32;
        let updated = BitField_bool_9_1::update_u32_bool::<{ BitField_bool_9_1::base_kMask_fa0a0 }, { base_kShift_2d3a5 }>(
            previous as u32,
            value,
        ) as i32;
        Self::set_flags(this, updated as u32, kRelaxedStore);
    }

    /// [constant_pool offset]: Offset of the constant pool.
    #[inline]
    pub unsafe fn constant_pool_offset(this: *const Self) -> i32 {
        // Redirection needed since the field doesn't exist in this case.
        Self::code_comments_offset(this)
    }

    /// [constant_pool offset]: Offset of the constant pool.
    #[inline]
    pub unsafe fn set_constant_pool_offset(this: *mut Self, value: i32) {
        // Redirection needed since the field doesn't exist in this case.
    }

    #[inline]
    pub unsafe fn constant_pool(this: *const Self) -> usize {
        if !Self::has_constant_pool(this) {
            return kNullAddress;
        }
        Self::metadata_start(this).wrapping_add(Self::constant_pool_offset(this) as usize)
    }

    #[inline]
    pub unsafe fn code_comments(this: *const Self) -> usize {
        Self::metadata_start(this).wrapping_add(Self::code_comments_offset(this) as usize)
    }

    #[inline]
    pub unsafe fn code_comments_size(this: *const Self) -> i32 {
        Self::jump_table_info_offset(this).wrapping_sub(Self::code_comments_offset(this))
    }

    /// [jump_table_info offset]: Offset of the jump table info.
    #[inline]
    pub unsafe fn jump_table_info_offset(this: *const Self) -> i32 {
        // Redirection needed since the field doesn't exist in this case.
        Self::unwinding_info_offset(this)
    }

    /// [jump_table_info offset]: Offset of the jump table info.
    #[inline]
    pub unsafe fn set_jump_table_info_offset(this: *mut Self, value: i32) {
        // Redirection needed since the field doesn't exist in this case.
    }

    #[inline]
    pub unsafe fn jump_table_info(this: *const Self) -> usize {
        Self::metadata_start(this).wrapping_add(Self::jump_table_info_offset(this) as usize)
    }

    #[inline]
    pub unsafe fn jump_table_info_size(this: *const Self) -> i32 {
        Self::unwinding_info_offset(this).wrapping_sub(Self::jump_table_info_offset(this))
    }

    #[inline]
    pub unsafe fn unwinding_info_start(this: *const Self) -> usize {
        Self::metadata_start(this).wrapping_add(Self::unwinding_info_offset(this) as usize)
    }

    #[inline]
    pub unsafe fn unwinding_info_end(this: *const Self) -> usize { Self::metadata_end(this) }

    #[inline]
    pub unsafe fn unwinding_info_size(this: *const Self) -> i32 {
        Self::unwinding_info_end(this).wrapping_sub(Self::unwinding_info_start(this)) as i32
    }

    #[inline]
    pub unsafe fn has_unwinding_info(this: *const Self) -> bool { Self::unwinding_info_size(this) > 0 }

    #[inline]
    pub unsafe fn FromTargetAddress(address: usize) -> internal_Tagged_c3d49<Self> {
        InstructionStream::code(InstructionStream::FromTargetAddress(address).op_arrow(), kAcquireLoad)
    }

    #[inline]
    pub unsafe fn CanContainWeakObjects(this: *mut Self) -> bool {
        Self::is_optimized_code(this) && Self::can_have_weak_objects(this)
    }

    #[inline]
    pub unsafe fn IsWeakObject(this: *mut Self, object: Tagged_HeapObject) -> bool {
        Self::CanContainWeakObjects(this) && Self::IsWeakObjectInOptimizedCode_Tagged_HeapObject(object)
    }

    #[inline]
    pub unsafe fn IsWeakObjectInOptimizedCode_Tagged_HeapObject(object: Tagged_HeapObject) -> bool {
        let map_object = HeapObject::map_AcquireLoadTag(object.op_arrow(), kAcquireLoad);
        if IsMap(map_object) {
            return Map::CanTransition(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        IsPropertyCell(map_object) || IsJSReceiver(map_object) || IsContext(map_object)
    }

    #[inline]
    pub unsafe fn IsWeakObjectInOptimizedCode(this: *mut Self, p1: StrongAlias<JSDispatchHandleAliasTag, u32>) -> bool {
        // Dispatch handles are always treated weakly in optimized code.
        true
    }

    #[inline]
    pub unsafe fn IsWeakObjectInDeoptimizationLiteralArray(object: Tagged_Object) -> bool {
        // Maps must be strong because they can be used as part of the description for
        // how to materialize an object upon deoptimization, in which case it is
        // possible to reach the code that requires the Map without anything else
        // holding a strong pointer to that Map.
        HeapObject::IsHeapObject_Object(object)
            && !crate::src::objects::heap_object::IsMap(object)
            && Self::IsWeakObjectInOptimizedCode_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                object,
                SourceLocation::CurrentIfDebug(),
            ))
    }

    #[inline]
    pub unsafe fn IterateDeoptimizationLiterals(this: *mut Self, v: *mut RootVisitor) {
        if !Self::uses_deoptimization_data(this) {
            return;
        }
        let deopt_data = Self::deoptimization_data(this);
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            deopt_data.op_arrow() as *const TrustedFixedArrayBase,
        )) == 0
        {
            return;
        }
        let literals = DeoptimizationData::LiteralArray(deopt_data.op_arrow());
        let literals_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TrustedFixedArrayBase::ulength(literals.op_arrow() as *const TrustedFixedArrayBase),
        );
        for i in 0..literals_length {
            let maybe_literal = DeoptimizationLiteralArray::get_raw(literals.op_arrow(), i as i32);
            let mut heap_literal = Tagged_HeapObject::new();
            if maybe_literal
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut heap_literal,
                )
            {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                    v,
                    root::kStackRoots,
                    c"deoptimization literal".as_ptr(),
                    rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                        &raw mut heap_literal as *mut TaggedImpl<1, usize>,
                    )),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn raw_instruction_stream(this: *const Self) -> Tagged_Object {
        TaggedField_Object_20_25a8::internal_load_Tagged_HeapObject_i32_7400c(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_raw_instruction_stream(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_20_25a8::Release_Store_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kInstructionStreamOffset as i32),
            value,
            mode,
        );
    }

    /// Whether this Code object has an associated InstructionStream (embedded
    /// builtins don't).
    #[inline]
    pub unsafe fn has_instruction_stream(this: *const Self) -> bool {
        let value =
            HeapObject::ReadField::<u32>(&raw const (*this).base.base.base, Self::kInstructionStreamOffset as usize);
        value != 0
    }

    /// Back-reference to the InstructionStream object.
    ///
    /// Note the cage-less accessor versions may not be called if the current Code
    /// object is InReadOnlySpace. That may only be the case for Code objects
    /// representing builtins, or in other words, Code objects for which
    /// has_instruction_stream() is never true.
    #[inline]
    pub unsafe fn instruction_stream(this: *const Self) -> internal_Tagged_c3d49<InstructionStream> {
        TaggedField_e74b::internal_load_Tagged_HeapObject_i32_3da41(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    /// An unchecked accessor to be used during GC.
    #[inline]
    pub unsafe fn unchecked_instruction_stream(this: *const Self) -> internal_Tagged_c3d49<InstructionStream> {
        internal_UncheckedCast_Tagged_Object_244_56155::<InstructionStream>(Self::raw_instruction_stream(this))
    }

    #[inline]
    pub unsafe fn instruction_stream_RelaxedLoadTag(
        this: *const Self,
        tag: RelaxedLoadTag,
    ) -> internal_Tagged_c3d49<InstructionStream> {
        TaggedField_e74b::internal_Relaxed_Load_Tagged_HeapObject_i32_92dae(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    /// The start of the associated instruction stream. Points either into an
    /// on-heap InstructionStream object, or to the beginning of an embedded
    /// builtin.
    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize {
        let tag = Self::entrypoint_tag(this);
        HeapObject::ReadField::<usize>(&raw const (*this).base.base.base, Self::kInstructionStartOffset as usize) ^ tag
    }

    #[inline]
    pub unsafe fn set_instruction_start(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let tag = Self::entrypoint_tag(this);
        HeapObject::WriteField::<usize>(
            &raw const (*this).base.base.base,
            Self::kInstructionStartOffset as usize,
            value ^ tag,
        );
    }

    #[inline]
    pub unsafe fn entrypoint_tag(this: *const Self) -> CodeEntrypointTag {
        // TODO(40948502, sandbox): cache the unshifted entrypoint_tag value
        // in the Code object to simplify things and avoid the need to execute
        // multiple switches for builtin case.
        match Self::kind(this) {
            code_kind::BYTECODE_HANDLER => return kBytecodeHandlerEntrypointTag,
            code_kind::BUILTIN => {
                if Self::is_disabled_builtin(this) {
                    return kDisabledBuiltinEntrypointTag;
                }
                return Builtins::EntrypointTagFor(Self::builtin_id(this));
            }
            code_kind::REGEXP => return kRegExpEntrypointTag,
            code_kind::WASM_FUNCTION | code_kind::WASM_TO_CAPI_FUNCTION | code_kind::WASM_TO_JS_FUNCTION => {
                return kWasmEntrypointTag;
            }
            code_kind::JS_TO_WASM_FUNCTION => return kJSEntrypointTag,
            code_kind::FOR_TESTING => return kCodeEntrypointTagForTesting,
            code_kind::FOR_TESTING_JS => return kJSEntrypointTag,
            code_kind::C_WASM_ENTRY => return kInvalidEntrypointTag,
            code_kind::WASM_STACK_ENTRY => {
                // TODO(thibaudm): assign proper entrypoint tag.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            code_kind::BASELINE | code_kind::MAGLEV | code_kind::TURBOFAN_JS => return kJSEntrypointTag,
            code_kind::INTERPRETED_FUNCTION => {
                // This kind is never used for Code objects.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// The sandboxing mode that this code expects to run in.
    #[inline]
    pub unsafe fn sandboxing_mode(this: *const Self) -> CodeSandboxingMode {
        if Self::is_builtin(this) {
            Builtins::SandboxingModeOf(Self::builtin_id(this))
        } else {
            // All runtime-generated code should run sandboxed.
            code_sandboxing_mode::kSandboxed
        }
    }

    #[inline]
    pub unsafe fn SetInstructionStreamAndInstructionStart(
        this: *mut Self,
        isolate: IsolateForSandbox,
        code: internal_Tagged_c3d49<InstructionStream>,
        mode: WriteBarrierMode,
    ) {
        Self::set_raw_instruction_stream(this, Tagged_Object::new_TaggedImpl_1_usize(code.base.base), mode);
        Self::set_instruction_start(this, isolate, InstructionStream::instruction_start(code.op_arrow()));
    }

    #[inline]
    pub unsafe fn SetInstructionStartForOffHeapBuiltin(this: *mut Self, isolate: IsolateForSandbox, entry: usize) {
        Self::set_instruction_start(this, isolate, entry);
    }

    #[inline]
    pub unsafe fn ClearInstructionStartForSerialization(this: *mut Self, isolate: IsolateForSandbox) {
        // The instruction start is stored in this object's code pointer table.
        HeapObject::WriteField::<u32>(
            &raw const (*this).base.base.base,
            offset_of!(ExposedTrustedObject, self_trusted_pointer_),
            kNullTrustedPointerHandle,
        );
        Self::set_instruction_start(this, isolate, kNullAddress);
        TaggedField_Object_20_25a8::Release_Store_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
    }

    #[inline]
    pub unsafe fn UpdateInstructionStart(
        this: *mut Self,
        isolate: IsolateForSandbox,
        istream: internal_Tagged_c3d49<InstructionStream>,
    ) {
        Self::set_instruction_start(this, isolate, InstructionStream::instruction_start(istream.op_arrow()));
    }

    /// Clear uninitialized padding space. This ensures that the snapshot content
    /// is deterministic.
    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        if Self::kSize as i32 - Self::kUnalignedSize as i32 == 0 {
            return;
        }
        fill_n_u8_ptr_i32_i32(
            HeapObject::address(&raw const (*this).base.base.base).wrapping_add(Self::kUnalignedSize as usize)
                as *mut u8,
            Self::kSize as i32 - Self::kUnalignedSize as i32,
            &0,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> u32 {
        Relaxed_Load_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kFlagsOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *const i32,
        ) as u32
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: u32, p2: RelaxedStoreTag) {
        Relaxed_Store_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kFlagsOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
            value as i32,
        );
    }

    #[inline]
    pub unsafe fn initialize_flags(
        this: *mut Self,
        kind: CodeKind,
        is_context_specialized: bool,
        is_turbofanned: bool,
    ) {
        let value = BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(kind)
            | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(is_context_specialized)
            | BitField_bool_5_1::base_encode_bool_2f93b::<{ base_kShift_aba77 }>(is_turbofanned);
        const { assert!(Self::kFlagsOffsetEnd as i32 + 1 - Self::kFlagsOffset as i32 == kInt32Size) };
        Self::set_flags(this, value, kRelaxedStore);
    }
}

// Ensure builtin_id field fits into int16_t, so that we can rely on sign
// extension to convert int16_t{-1} to kNoBuiltinId.
// If the asserts fail, update the code that use kBuiltinIdOffset below.
const _: () = assert!(builtin::NoBuiltinId == -1);

const _: () = assert!(crate::builtin_definitions::COUNT < i16::MAX as i32);

impl Code {
    #[inline]
    pub unsafe fn set_builtin_id(this: *mut Self, builtin_id: Builtin) {
        const { assert!(Self::kBuiltinIdOffsetEnd as i32 + 1 - Self::kBuiltinIdOffset as i32 == kInt16Size) };
        HeapObject::Relaxed_WriteField_i16(
            &raw mut (*this).base.base.base,
            Self::kBuiltinIdOffset as usize,
            builtin_id as i16,
        );
    }

    #[inline]
    pub unsafe fn builtin_id(this: *const Self) -> Builtin {
        // Rely on sign-extension when converting int16_t to int to preserve
        // kNoBuiltinId value.
        const { assert!(Self::kBuiltinIdOffsetEnd as i32 + 1 - Self::kBuiltinIdOffset as i32 == kInt16Size) };
        const { assert!(builtin::NoBuiltinId as i16 as i32 == builtin::NoBuiltinId) };
        let value =
            HeapObject::ReadField::<i16>(&raw const (*this).base.base.base, Self::kBuiltinIdOffset as usize) as i32;
        value
    }

    #[inline]
    pub unsafe fn is_builtin(this: *const Self) -> bool { Self::builtin_id(this) != builtin::NoBuiltinId }

    #[inline]
    pub unsafe fn is_optimized_code(this: *const Self) -> bool { CodeKindIsOptimizedJSFunction(Self::kind(this)) }

    #[inline]
    pub unsafe fn is_interpreter_trampoline_builtin(this: *const Self) -> bool {
        IsInterpreterTrampolineBuiltin(Self::builtin_id(this))
    }

    #[inline]
    pub unsafe fn is_baseline_trampoline_builtin(this: *const Self) -> bool {
        IsBaselineTrampolineBuiltin(Self::builtin_id(this))
    }

    #[inline]
    pub unsafe fn is_baseline_leave_frame_builtin(this: *const Self) -> bool {
        Self::builtin_id(this) == builtin::BaselineLeaveFrame
    }

    #[inline]
    pub unsafe fn js_dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(HeapObject::ReadField::<u32>(
            &raw const (*this).base.base.base,
            Self::kDispatchHandleOffset as usize,
        ))
    }

    #[inline]
    pub unsafe fn set_js_dispatch_handle(this: *mut Self, mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        HeapObject::Relaxed_WriteField_u32(
            &raw mut (*this).base.base.base,
            Self::kDispatchHandleOffset as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
    }
}

impl CodeWrapper {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).code_wrapper_map());
        (*this).code_ = TrustedPointerMember::<Code>::new();
    }

    #[inline]
    pub unsafe fn code(this: *const Self, isolate: IsolateForSandbox) -> internal_Tagged_c3d49<Code> {
        TrustedPointerMember::<Code>::internal_load_IsolateForSandbox_const_69df5::<13>(
            &raw const (*this).code_,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn code_AcquireLoadTag(
        this: *const Self,
        isolate: IsolateForSandbox,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Code> {
        TrustedPointerMember::<Code>::internal_Acquire_Load_IsolateForSandbox_const_89c8d::<13>(
            &raw const (*this).code_,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, value: internal_Tagged_c3d49<Code>, mode: WriteBarrierMode) {
        TrustedPointerMember::<Code>::internal_store_HeapObject_ptr_T_WriteBarrierMode_7faff::<13>(
            &raw mut (*this).code_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl Code {
    /// TODO(jgruber): These field names are incomplete, we've squashed in more
    /// overloaded contents in the meantime. Update the field names.
    pub unsafe fn raw_deoptimization_data_or_interpreter_data(this: *const Self) -> Tagged_Object {
        TrustedObject::RawProtectedPointerField(
            &raw const (*this).base.base,
            Self::kDeoptimizationDataOrInterpreterDataOffset as i32,
        )
        .base
        .internal_load_const_7596f()
    }

    pub unsafe fn raw_position_table(this: *const Self) -> Tagged_Object {
        TrustedObject::RawProtectedPointerField(&raw const (*this).base.base, Self::kPositionTableOffset as i32)
            .base
            .internal_load_const_7596f()
    }

    /// This function should be called only from GC.
    pub unsafe fn ClearEmbeddedObjectsAndJSDispatchHandles(this: *mut Self, heap: *mut Heap) {
        let undefined = ReadOnlyRoots::new(heap).undefined_value().base.base;
        let istream = Self::unchecked_instruction_stream(this);
        let mut mode_mask = RelocInfo::EmbeddedObjectModeMask();
        mode_mask |= RelocInfo::JSDispatchHandleModeMask();
        {
            rt::local!(jit_allocation, WritableJitAllocation);
            ThreadIsolation::LookupJitAllocation(
                jit_allocation,
                HeapObject::address(istream.op_arrow() as *const HeapObject),
                InstructionStream::Size(istream.op_arrow()) as usize,
                thread_isolation_jit_allocation_type::kInstructionStream,
                true,
            );
            let _jit_allocation = rt::guard(jit_allocation);
            {
                rt::local!(it, WritableRelocIterator);
                WritableRelocIterator::ctor(it, jit_allocation, istream, Self::constant_pool(this), mode_mask);
                while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                    let mode = RelocInfo::rmode(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    ) as *const RelocInfo);
                    if RelocInfo::IsEmbeddedObjectMode(mode) {
                        WritableRelocInfo::set_target_object_Tagged_InstructionStream(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                it as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            istream,
                            undefined,
                            SKIP_WRITE_BARRIER,
                            FLUSH_ICACHE_IF_NEEDED,
                        );
                    } else {
                        WritableRelocInfo::set_js_dispatch_handle(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                it as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            istream,
                            kNullJSDispatchHandle,
                            SKIP_WRITE_BARRIER,
                            FLUSH_ICACHE_IF_NEEDED,
                        );
                    }
                    RelocIteratorBase::<WritableRelocInfo>::internal_next_5a58e(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    );
                }
            }
        }
        Self::set_embedded_objects_cleared(this, true);
    }

    /// Flushes the instruction cache for the executable instructions of this code
    /// object. Make sure to call this while the code is still writable.
    pub unsafe fn FlushICache(this: *const Self) {
        FlushInstructionCache(Self::instruction_start(this), Self::instruction_size(this) as usize);
    }

    pub unsafe fn SourcePosition(this: *const Self, mut offset: i32) -> i32 {
        let _cmp = base_CmpNEImpl_T_T_425_e82cf(Self::kind(this), code_kind::BASELINE);
        rt::check!(_cmp, V8_Fatal, c"kind() != CodeKind::BASELINE");
        // Subtract one because the current PC is one instruction after the call site.
        offset = offset.wrapping_sub(1);
        let mut position: i32 = 0;
        if !Self::has_source_position_table(this) {
            return position;
        }
        {
            rt::local!(it, SourcePositionTableIterator);
            SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
                it,
                Self::source_position_table(this),
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kDontSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(it) && SourcePositionTableIterator::code_offset(it) <= offset {
                position = SourcePositionTableIterator::source_position(it).ScriptOffset();
                SourcePositionTableIterator::Advance(it);
            }
        }
        position
    }

    pub unsafe fn SourceStatementPosition(this: *const Self, mut offset: i32) -> i32 {
        let _cmp = base_CmpNEImpl_T_T_425_e82cf(Self::kind(this), code_kind::BASELINE);
        rt::check!(_cmp, V8_Fatal, c"kind() != CodeKind::BASELINE");
        // Subtract one because the current PC is one instruction after the call site.
        offset = offset.wrapping_sub(1);
        let mut position: i32 = 0;
        if !Self::has_source_position_table(this) {
            return position;
        }
        {
            rt::local!(it, SourcePositionTableIterator);
            SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
                it,
                Self::source_position_table(this),
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(it) && SourcePositionTableIterator::code_offset(it) <= offset {
                if SourcePositionTableIterator::is_statement(it) {
                    position = SourcePositionTableIterator::source_position(it).ScriptOffset();
                }
                SourcePositionTableIterator::Advance(it);
            }
        }
        position
    }

    pub unsafe fn IsIsolateIndependent(this: *mut Self, isolate: *mut Isolate) -> bool {
        {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_Code(
                it,
                <internal_Tagged_c3d49<Self>>::new_T(this),
                Code_IsIsolateIndependent_kModeMask,
            );
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                'next: {
                    // On these platforms we emit relative builtin-to-builtin
                    // jumps for isolate independent builtins in the snapshot. They are later
                    // rewritten as pc-relative jumps to the off-heap instruction stream and are
                    // thus process-independent. See also: FinalizeEmbeddedCodeTargets.
                    if RelocInfo::IsCodeTargetMode(RelocInfo::rmode(RelocIteratorBase::<RelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<RelocInfo>,
                    ))) {
                        let target_address = RelocInfo::target_address(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        ));
                        if OffHeapInstructionStream::PcIsOffHeap(isolate, target_address) {
                            break 'next;
                        }
                        let target = Self::FromTargetAddress(target_address);
                        if Builtins::IsIsolateIndependentBuiltin(target) {
                            break 'next;
                        }
                    }
                    return false;
                }
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
        true
    }
}

pub const Code_IsIsolateIndependent_kModeMask: i32 = 47358;

impl Code {
    /// Returns true if the function is inlined in the code.
    pub unsafe fn Inlines(this: *mut Self, sfi: internal_Tagged_c3d49<SharedFunctionInfo>) -> bool {
        // We can only check for inlining for optimized code.
        let data = Self::deoptimization_data(this);
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            data.op_arrow() as *const TrustedFixedArrayBase,
        )) == 0
        {
            return false;
        }
        if DeoptimizationData::GetSharedFunctionInfo(data.op_arrow()).base.base.op_eq::<1>(sfi.base.base) {
            return true;
        }
        let literals = DeoptimizationData::LiteralArray(data.op_arrow());
        let inlined_count = DeoptimizationData::InlinedFunctionCount(data.op_arrow()).value();
        for i in 0..inlined_count {
            if internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                DeoptimizationLiteralArray::get(literals.op_arrow(), i),
                SourceLocation::CurrentIfDebug(),
            )
            .base
            .base
            .op_eq::<1>(sfi.base.base)
            {
                return true;
            }
        }
        false
    }

    // Support for short builtin calls END.

    pub unsafe fn SetMarkedForDeoptimization(this: *mut Self, isolate: *mut Isolate, reason: LazyDeoptimizeReason) {
        // We've already marked for deoptimization, return.
        if Self::marked_for_deoptimization(this) {
            return;
        }
        Self::set_marked_for_deoptimization(this, true);
        // Eager deopts are already logged by the deoptimizer.
        if reason != lazy_deoptimize_reason::kEagerDeopt
            && ((*v8_flags.p()).trace_deopt.to_bool() || (*v8_flags.p()).log_deopt.to_bool())
        {
            Self::TraceMarkForDeoptimization(this, isolate, reason);
        }
        let handle = Self::js_dispatch_handle(this);
        if !base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            let jdt = Isolate::js_dispatch_table(isolate);
            let cur = JSDispatchTable::GetCode(jdt, handle);
            if <internal_Tagged_c3d49<Self>>::new_T(this).base.base.SafeEquals_1(cur.base.base) {
                if (*v8_flags.p()).reopt_after_lazy_deopts.to_bool()
                    && Isolate::concurrent_recompilation_enabled(isolate)
                {
                    JSDispatchTable::SetCodeNoWriteBarrier(
                        jdt,
                        handle,
                        Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline)
                            .internal_op_deref_const_a21ff(),
                        isolate,
                    );
                    // Somewhat arbitrary list of lazy deopt reasons which we expect to be
                    // stable enough to warrant either immediate re-optimization, or
                    // re-optimization after one invocation (to detect potential follow-up
                    // IC changes).
                    // TODO(olivf): We should also work on reducing the number of
                    // dependencies we create in the compilers to require less of these
                    // quick re-compilations.
                    match reason {
                        lazy_deoptimize_reason::kAllocationSiteTransitionChange
                        | lazy_deoptimize_reason::kEmptyContextExtensionChange
                        | lazy_deoptimize_reason::kFrameValueMaterialized
                        | lazy_deoptimize_reason::kPropertyCellChange
                        | lazy_deoptimize_reason::kContextCellChange
                        | lazy_deoptimize_reason::kPrototypeChange
                        | lazy_deoptimize_reason::kExceptionCaught
                        | lazy_deoptimize_reason::kFieldTypeConstChange
                        | lazy_deoptimize_reason::kFieldRepresentationChange
                        | lazy_deoptimize_reason::kFieldTypeChange
                        | lazy_deoptimize_reason::kInitialMapChange
                        | lazy_deoptimize_reason::kMapDeprecated => {
                            JSDispatchTable::SetTieringRequest(
                                jdt,
                                handle,
                                tiering_builtin::kMarkReoptimizeLazyDeoptimized,
                                isolate,
                            );
                        }
                        _ => {
                            // TODO(olivf): This trampoline is just used to reset the budget. If
                            // we knew the feedback cell and the bytecode size here, we could
                            // directly reset the budget.
                            JSDispatchTable::SetTieringRequest(
                                jdt,
                                handle,
                                tiering_builtin::kMarkLazyDeoptimized,
                                isolate,
                            );
                        }
                    }
                } else {
                    JSDispatchTable::SetCodeNoWriteBarrier(
                        jdt,
                        handle,
                        Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy)
                            .internal_op_deref_const_a21ff(),
                        isolate,
                    );
                }
            }
            // Ensure we don't try to patch the entry multiple times.
            Self::set_js_dispatch_handle(this, kNullJSDispatchHandle);
        }
        // TODO(422951610): Zapping code discovered a bug in
        // --maglev-inline-api-calls. Remove the flag check here once the bug is
        // fixed.
        if !(*v8_flags.p()).maglev_inline_api_calls.to_bool() {
            // Zap the executable instructions of the code object so that execution
            // traps immediately if deoptimization fails to happen, but keep the
            // deoptimization exits (emitted at the end of the instruction stream for
            // optimized code) intact so active stack frames can still lazy-deoptimize.
            let start = Self::instruction_start(this);
            let mut end = Self::instruction_end(this);
            if Self::uses_deoptimization_data(this) {
                let data = Self::deoptimization_data(this);
                if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                    data.op_arrow() as *const TrustedFixedArrayBase,
                )) > 0
                {
                    end = start.wrapping_add(DeoptimizationData::DeoptExitStart(data.op_arrow()).value() as usize);
                }
            }
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_InstructionStream(it, Self::instruction_stream(this), kAllModesMask);
            Deoptimizer::ZapCode(start, end, it);
        }
    }

    pub unsafe fn TraceMarkForDeoptimization(this: *mut Self, isolate: *mut Isolate, reason: LazyDeoptimizeReason) {
        Deoptimizer::TraceMarkForDeoptimization(isolate, <internal_Tagged_c3d49<Self>>::new_T(this), reason);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Code {
    pub base: ExposedTrustedObject,
}

impl Code {
    #[inline]
    pub unsafe fn safepoint_table_offset(this: *const Self) -> i32 { 0 }
}

pub type Code_Enum = u32;
impl Code {
    pub const CODE_DATA_FIELDS_StartOffset: Code_Enum = (size_of::<ExposedTrustedObject>() - 1) as u32;
    pub const kDeoptimizationDataOrInterpreterDataOffset: Code_Enum = Self::CODE_DATA_FIELDS_StartOffset + 1;
    pub const kDeoptimizationDataOrInterpreterDataOffsetEnd: Code_Enum =
        Self::kDeoptimizationDataOrInterpreterDataOffset.wrapping_add(kTaggedSize as u32).wrapping_sub(1);
    pub const kPositionTableOffset: Code_Enum = Self::kDeoptimizationDataOrInterpreterDataOffsetEnd + 1;
    pub const kPositionTableOffsetEnd: Code_Enum =
        Self::kPositionTableOffset.wrapping_add(kTaggedSize as u32).wrapping_sub(1);
    pub const kStartOfStrongFieldsOffset: Code_Enum = Self::kPositionTableOffsetEnd + 1;
    pub const kStartOfStrongFieldsOffsetEnd: Code_Enum =
        Self::kStartOfStrongFieldsOffset.wrapping_add(0).wrapping_sub(1);
    pub const kWrapperOffset: Code_Enum = Self::kStartOfStrongFieldsOffsetEnd + 1;
    pub const kWrapperOffsetEnd: Code_Enum = Self::kWrapperOffset.wrapping_add(kTaggedSize as u32).wrapping_sub(1);
    pub const kEndOfStrongFieldsWithMainCageBaseOffset: Code_Enum = Self::kWrapperOffsetEnd + 1;
    pub const kEndOfStrongFieldsWithMainCageBaseOffsetEnd: Code_Enum =
        Self::kEndOfStrongFieldsWithMainCageBaseOffset.wrapping_add(0).wrapping_sub(1);
    pub const kInstructionStreamOffset: Code_Enum = Self::kEndOfStrongFieldsWithMainCageBaseOffsetEnd + 1;
    pub const kInstructionStreamOffsetEnd: Code_Enum =
        Self::kInstructionStreamOffset.wrapping_add(kTaggedSize as u32).wrapping_sub(1);
    pub const kEndOfStrongFieldsOffset: Code_Enum = Self::kInstructionStreamOffsetEnd + 1;
    pub const kEndOfStrongFieldsOffsetEnd: Code_Enum = Self::kEndOfStrongFieldsOffset.wrapping_add(0).wrapping_sub(1);
    pub const kInstructionStartOffset: Code_Enum = Self::kEndOfStrongFieldsOffsetEnd + 1;
    pub const kInstructionStartOffsetEnd: Code_Enum =
        Self::kInstructionStartOffset.wrapping_add(kSystemPointerSize as u32).wrapping_sub(1);
    pub const kDispatchHandleOffset: Code_Enum = Self::kInstructionStartOffsetEnd + 1;
    pub const kDispatchHandleOffsetEnd: Code_Enum =
        Self::kDispatchHandleOffset.wrapping_add(kJSDispatchHandleSize as u32).wrapping_sub(1);
    pub const kFlagsOffset: Code_Enum = Self::kDispatchHandleOffsetEnd + 1;
    pub const kFlagsOffsetEnd: Code_Enum = Self::kFlagsOffset.wrapping_add(kUInt32Size as u32).wrapping_sub(1);
    pub const kInstructionSizeOffset: Code_Enum = Self::kFlagsOffsetEnd + 1;
    pub const kInstructionSizeOffsetEnd: Code_Enum =
        Self::kInstructionSizeOffset.wrapping_add(kIntSize as u32).wrapping_sub(1);
    pub const kMetadataSizeOffset: Code_Enum = Self::kInstructionSizeOffsetEnd + 1;
    pub const kMetadataSizeOffsetEnd: Code_Enum =
        Self::kMetadataSizeOffset.wrapping_add(kIntSize as u32).wrapping_sub(1);
    pub const kInlinedBytecodeSizeOffset: Code_Enum = Self::kMetadataSizeOffsetEnd + 1;
    pub const kInlinedBytecodeSizeOffsetEnd: Code_Enum =
        Self::kInlinedBytecodeSizeOffset.wrapping_add(kIntSize as u32).wrapping_sub(1);
    pub const kOsrOffsetOffset: Code_Enum = Self::kInlinedBytecodeSizeOffsetEnd + 1;
    pub const kOsrOffsetOffsetEnd: Code_Enum = Self::kOsrOffsetOffset.wrapping_add(kInt32Size as u32).wrapping_sub(1);
    pub const kHandlerTableOffsetOffset: Code_Enum = Self::kOsrOffsetOffsetEnd + 1;
    pub const kHandlerTableOffsetOffsetEnd: Code_Enum =
        Self::kHandlerTableOffsetOffset.wrapping_add(kIntSize as u32).wrapping_sub(1);
    pub const kUnwindingInfoOffsetOffset: Code_Enum = Self::kHandlerTableOffsetOffsetEnd + 1;
    pub const kUnwindingInfoOffsetOffsetEnd: Code_Enum =
        Self::kUnwindingInfoOffsetOffset.wrapping_add(kInt32Size as u32).wrapping_sub(1);
    pub const kConstantPoolOffsetOffset: Code_Enum = Self::kUnwindingInfoOffsetOffsetEnd + 1;
    pub const kConstantPoolOffsetOffsetEnd: Code_Enum = Self::kConstantPoolOffsetOffset.wrapping_add(0).wrapping_sub(1);
    pub const kCodeCommentsOffsetOffset: Code_Enum = Self::kConstantPoolOffsetOffsetEnd + 1;
    pub const kCodeCommentsOffsetOffsetEnd: Code_Enum =
        Self::kCodeCommentsOffsetOffset.wrapping_add(kIntSize as u32).wrapping_sub(1);
    pub const kJumpTableInfoOffsetOffset: Code_Enum = Self::kCodeCommentsOffsetOffsetEnd + 1;
    pub const kJumpTableInfoOffsetOffsetEnd: Code_Enum =
        Self::kJumpTableInfoOffsetOffset.wrapping_add(0).wrapping_sub(1);
    pub const kParameterCountOffset: Code_Enum = Self::kJumpTableInfoOffsetOffsetEnd + 1;
    pub const kParameterCountOffsetEnd: Code_Enum =
        Self::kParameterCountOffset.wrapping_add(kUInt16Size as u32).wrapping_sub(1);
    pub const kBuiltinIdOffset: Code_Enum = Self::kParameterCountOffsetEnd + 1;
    pub const kBuiltinIdOffsetEnd: Code_Enum = Self::kBuiltinIdOffset.wrapping_add(kInt16Size as u32).wrapping_sub(1);
    pub const kUnalignedSize: Code_Enum = Self::kBuiltinIdOffsetEnd + 1;
    pub const kUnalignedSizeEnd: Code_Enum = Self::kUnalignedSize
        .wrapping_add(
            (Self::kUnalignedSize.wrapping_add(kObjectAlignmentMask as u32) & !kObjectAlignmentMask as u32)
                .wrapping_sub(Self::kUnalignedSize),
        )
        .wrapping_sub(1);
    pub const kSize: Code_Enum = Self::kUnalignedSizeEnd + 1;
    pub const kSizeEnd: Code_Enum = Self::kSize.wrapping_add(0).wrapping_sub(1);

    /// The {marked_for_deoptimization} field is accessed from generated code.
    pub const kMarkedForDeoptimizationBit: i32 = base_kShift_0b8df;

    pub const kIsTurbofannedBit: i32 = base_kShift_aba77;

    pub const kArgumentsBits: i32 = 16;

    /// Slightly less than 2^kArgumentBits-1 to allow for extra implicit arguments
    /// on the call nodes without overflowing the uint16_t input_count.
    /// TODO(375937549): Convert to use uint32_t.
    pub const kMaxArguments: i32 = (1 << Self::kArgumentsBits) - 10;
}

pub type Code_BytecodeToPCPosition = u32;
impl Code {
    pub const kPcAtStartOfBytecode: Code_BytecodeToPCPosition = 0;
    /// End of bytecode equals the start of the next bytecode.
    /// We need it when we deoptimize to the next bytecode (lazy deopt or deopt
    /// of non-topmost frame).
    pub const kPcAtEndOfBytecode: Code_BytecodeToPCPosition = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GcSafeCode {
    pub base: HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeWrapper {
    pub base: Struct,
    pub code_: TrustedPointerMember<Code>,
}
