// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/code-inl.h, src/objects/code.cc, src/objects/code.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, NULL_ADDRESS, NULL_TRUSTED_POINTER_HANDLE};
use crate::src::base::atomicops::{relaxed_load_i32, relaxed_store_i16, relaxed_store_i32};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9,
    BitField,
};
use crate::src::base::logging::{check, cmp_eq_impl_5, unreachable, v8_fatal};
use crate::src::base::memory::memory;
use crate::src::base::strong_alias::{JSDispatchHandle, eq_2};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::builtins::builtins::{
    Builtin, Builtins, is_baseline_trampoline_builtin, is_interpreter_trampoline_builtin, tiering_builtin,
};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::reloc_info::{ALL_MODES_MASK, ICacheFlushMode, RelocInfo, RelocIterator, WritableRelocIterator};
use crate::src::codegen::safepoint_table_base::SAFEPOINT_TABLE_STACK_SLOTS_OFFSET;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, FUNCTION_EXIT_BYTECODE_OFFSET, INT16_SIZE, INT32_SIZE, INT_SIZE,
    JS_DISPATCH_HANDLE_SIZE, NULL_JS_DISPATCH_HANDLE, OBJECT_ALIGNMENT_MASK, RELAXED_LOAD, RELAXED_STORE,
    RelaxedLoadTag, RelaxedStoreTag, SYSTEM_POINTER_SIZE, TAGGED_SIZE, UINT16_SIZE, UINT32_SIZE,
};
use crate::src::common::ptr_compr::ExternalCodeCompressionScheme;
use crate::src::copies::lib::algorithm::fill_n_u8;
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    cast, sbx_cast_union, trusted_cast, try_cast_tagged_union, unchecked_cast, unchecked_cast_2,
};
use crate::src::objects::code_kind::{
    CodeKind, code_kind_is_optimized_js_function, code_kind_uses_bytecode_offset_table,
    code_kind_uses_deoptimization_data,
};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::fixed_array::ProtectedFixedArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_map};
use crate::src::objects::instance_type::{is_context_map_, is_js_receiver_map_, is_map_map, is_property_cell_map};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsInterpreterData, Object, WriteBarrierMode};
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::Union;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_eq};
use crate::src::sandbox::code_entrypoint_tag::{
    BYTECODE_HANDLER_ENTRYPOINT_TAG, CODE_ENTRYPOINT_TAG_FOR_TESTING, CodeEntrypointTag,
    DISABLED_BUILTIN_ENTRYPOINT_TAG, INVALID_ENTRYPOINT_TAG, JS_ENTRYPOINT_TAG, REGEXP_ENTRYPOINT_TAG,
    WASM_ENTRYPOINT_TAG,
};
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::CodePointerMember;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::utils::utils::BytecodeOffset;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::assert_scope::AllowDeoptimization, src::heap::heap_layout::HeapLayout,
    src::objects::code_kind::code_kind_may_lack_source_position_table,
    src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_SHIFT,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Code {
    pub base: ExposedTrustedObject,
}

rt::derives!(Code, base: ExposedTrustedObject);

pub type CodeEnum = u32;
impl Code {
    pub const CODE_DATA_FIELDS_START_OFFSET: CodeEnum = (size_of::<ExposedTrustedObject>() - 1) as u32;
    pub const DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET: CodeEnum = Self::CODE_DATA_FIELDS_START_OFFSET + 1;
    pub const DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET_END: CodeEnum =
        Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const POSITION_TABLE_OFFSET: CodeEnum = Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET_END + 1;
    pub const POSITION_TABLE_OFFSET_END: CodeEnum =
        Self::POSITION_TABLE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const START_OF_STRONG_FIELDS_OFFSET: CodeEnum = Self::POSITION_TABLE_OFFSET_END + 1;
    pub const START_OF_STRONG_FIELDS_OFFSET_END: CodeEnum =
        Self::START_OF_STRONG_FIELDS_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const WRAPPER_OFFSET: CodeEnum = Self::START_OF_STRONG_FIELDS_OFFSET_END + 1;
    pub const WRAPPER_OFFSET_END: CodeEnum = Self::WRAPPER_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET: CodeEnum = Self::WRAPPER_OFFSET_END + 1;
    pub const END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET_END: CodeEnum =
        Self::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const INSTRUCTION_STREAM_OFFSET: CodeEnum = Self::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET_END + 1;
    pub const INSTRUCTION_STREAM_OFFSET_END: CodeEnum =
        Self::INSTRUCTION_STREAM_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const END_OF_STRONG_FIELDS_OFFSET: CodeEnum = Self::INSTRUCTION_STREAM_OFFSET_END + 1;
    pub const END_OF_STRONG_FIELDS_OFFSET_END: CodeEnum =
        Self::END_OF_STRONG_FIELDS_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const INSTRUCTION_START_OFFSET: CodeEnum = Self::END_OF_STRONG_FIELDS_OFFSET_END + 1;
    pub const INSTRUCTION_START_OFFSET_END: CodeEnum =
        Self::INSTRUCTION_START_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE as u32).wrapping_sub(1);
    pub const DISPATCH_HANDLE_OFFSET: CodeEnum = Self::INSTRUCTION_START_OFFSET_END + 1;
    pub const DISPATCH_HANDLE_OFFSET_END: CodeEnum =
        Self::DISPATCH_HANDLE_OFFSET.wrapping_add(JS_DISPATCH_HANDLE_SIZE as u32).wrapping_sub(1);
    pub const FLAGS_OFFSET: CodeEnum = Self::DISPATCH_HANDLE_OFFSET_END + 1;
    pub const FLAGS_OFFSET_END: CodeEnum = Self::FLAGS_OFFSET.wrapping_add(UINT32_SIZE as u32).wrapping_sub(1);
    pub const INSTRUCTION_SIZE_OFFSET: CodeEnum = Self::FLAGS_OFFSET_END + 1;
    pub const INSTRUCTION_SIZE_OFFSET_END: CodeEnum =
        Self::INSTRUCTION_SIZE_OFFSET.wrapping_add(INT_SIZE as u32).wrapping_sub(1);
    pub const METADATA_SIZE_OFFSET: CodeEnum = Self::INSTRUCTION_SIZE_OFFSET_END + 1;
    pub const METADATA_SIZE_OFFSET_END: CodeEnum =
        Self::METADATA_SIZE_OFFSET.wrapping_add(INT_SIZE as u32).wrapping_sub(1);
    pub const INLINED_BYTECODE_SIZE_OFFSET: CodeEnum = Self::METADATA_SIZE_OFFSET_END + 1;
    pub const INLINED_BYTECODE_SIZE_OFFSET_END: CodeEnum =
        Self::INLINED_BYTECODE_SIZE_OFFSET.wrapping_add(INT_SIZE as u32).wrapping_sub(1);
    pub const OSR_OFFSET_OFFSET: CodeEnum = Self::INLINED_BYTECODE_SIZE_OFFSET_END + 1;
    pub const OSR_OFFSET_OFFSET_END: CodeEnum = Self::OSR_OFFSET_OFFSET.wrapping_add(INT32_SIZE as u32).wrapping_sub(1);
    pub const HANDLER_TABLE_OFFSET_OFFSET: CodeEnum = Self::OSR_OFFSET_OFFSET_END + 1;
    pub const HANDLER_TABLE_OFFSET_OFFSET_END: CodeEnum =
        Self::HANDLER_TABLE_OFFSET_OFFSET.wrapping_add(INT_SIZE as u32).wrapping_sub(1);
    pub const UNWINDING_INFO_OFFSET_OFFSET: CodeEnum = Self::HANDLER_TABLE_OFFSET_OFFSET_END + 1;
    pub const UNWINDING_INFO_OFFSET_OFFSET_END: CodeEnum =
        Self::UNWINDING_INFO_OFFSET_OFFSET.wrapping_add(INT32_SIZE as u32).wrapping_sub(1);
    pub const CONSTANT_POOL_OFFSET_OFFSET: CodeEnum = Self::UNWINDING_INFO_OFFSET_OFFSET_END + 1;
    pub const CONSTANT_POOL_OFFSET_OFFSET_END: CodeEnum =
        Self::CONSTANT_POOL_OFFSET_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const CODE_COMMENTS_OFFSET_OFFSET: CodeEnum = Self::CONSTANT_POOL_OFFSET_OFFSET_END + 1;
    pub const CODE_COMMENTS_OFFSET_OFFSET_END: CodeEnum =
        Self::CODE_COMMENTS_OFFSET_OFFSET.wrapping_add(INT_SIZE as u32).wrapping_sub(1);
    pub const JUMP_TABLE_INFO_OFFSET_OFFSET: CodeEnum = Self::CODE_COMMENTS_OFFSET_OFFSET_END + 1;
    pub const JUMP_TABLE_INFO_OFFSET_OFFSET_END: CodeEnum =
        Self::JUMP_TABLE_INFO_OFFSET_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const PARAMETER_COUNT_OFFSET: CodeEnum = Self::JUMP_TABLE_INFO_OFFSET_OFFSET_END + 1;
    pub const PARAMETER_COUNT_OFFSET_END: CodeEnum =
        Self::PARAMETER_COUNT_OFFSET.wrapping_add(UINT16_SIZE as u32).wrapping_sub(1);
    pub const BUILTIN_ID_OFFSET: CodeEnum = Self::PARAMETER_COUNT_OFFSET_END + 1;
    pub const BUILTIN_ID_OFFSET_END: CodeEnum = Self::BUILTIN_ID_OFFSET.wrapping_add(INT16_SIZE as u32).wrapping_sub(1);
    pub const UNALIGNED_SIZE: CodeEnum = Self::BUILTIN_ID_OFFSET_END + 1;
    pub const UNALIGNED_SIZE_END: CodeEnum = Self::UNALIGNED_SIZE
        .wrapping_add(
            (Self::UNALIGNED_SIZE.wrapping_add(OBJECT_ALIGNMENT_MASK as u32) & !OBJECT_ALIGNMENT_MASK as u32)
                .wrapping_sub(Self::UNALIGNED_SIZE),
        )
        .wrapping_sub(1);
    pub const SIZE: CodeEnum = Self::UNALIGNED_SIZE_END + 1;
    pub const SIZE_END: CodeEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeToPCPosition {
    PcAtStartOfBytecode,
    /// End of bytecode equals the start of the next bytecode.
    /// We need it when we deoptimize to the next bytecode (lazy deopt or deopt
    /// of non-topmost frame).
    PcAtEndOfBytecode,
}

impl Code {
    #[inline]
    pub unsafe fn safepoint_table_offset(&self) -> i32 { 0 }

    /// The {marked_for_deoptimization} field is accessed from generated code.
    pub const MARKED_FOR_DEOPTIMIZATION_BIT: i32 = BIT_FIELD_SHIFT_7;

    pub const IS_TURBOFANNED_BIT: i32 = BIT_FIELD_SHIFT_5;

    pub const ARGUMENTS_BITS: i32 = 16;

    /// Slightly less than 2^kArgumentBits-1 to allow for extra implicit arguments
    /// on the call nodes without overflowing the uint16_t input_count.
    /// TODO(375937549): Convert to use uint32_t.
    pub const MAX_ARGUMENTS: i32 = (1 << Self::ARGUMENTS_BITS) - 10;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GcSafeCode {
    pub base: HeapObject,
}

rt::derives!(GcSafeCode, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeWrapper {
    pub base: Struct,
    pub code: CodePointerMember,
}

rt::derives!(CodeWrapper, base: Struct);

impl GcSafeCode {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Use with care, this casts away knowledge that we're dealing with a
    /// special-semantics object.
    #[inline]
    pub unsafe fn unsafe_cast_to_code(&self) -> Ptr<Code> { self.p().cast() }

    /// Safe accessors (these just forward to Code methods).
    #[inline]
    pub unsafe fn instruction_start(&self) -> usize { self.unsafe_cast_to_code().instruction_start() }

    #[inline]
    pub unsafe fn is_builtin(&self) -> bool { self.unsafe_cast_to_code().is_builtin() }

    #[inline]
    pub unsafe fn builtin_id(&self) -> Builtin { self.unsafe_cast_to_code().builtin_id() }

    #[inline]
    pub unsafe fn kind(&self) -> CodeKind { self.unsafe_cast_to_code().kind() }

    #[inline]
    pub unsafe fn is_interpreter_trampoline_builtin(&self) -> bool {
        self.unsafe_cast_to_code().is_interpreter_trampoline_builtin()
    }

    #[inline]
    pub unsafe fn is_baseline_trampoline_builtin(&self) -> bool {
        self.unsafe_cast_to_code().is_baseline_trampoline_builtin()
    }

    #[inline]
    pub unsafe fn is_baseline_leave_frame_builtin(&self) -> bool {
        self.unsafe_cast_to_code().is_baseline_leave_frame_builtin()
    }

    #[inline]
    pub unsafe fn has_instruction_stream(&self) -> bool { self.unsafe_cast_to_code().has_instruction_stream() }

    #[inline]
    pub unsafe fn is_maglevved(&self) -> bool { self.unsafe_cast_to_code().is_maglevved() }

    #[inline]
    pub unsafe fn is_turbofanned(&self) -> bool { self.unsafe_cast_to_code().is_turbofanned() }

    #[inline]
    pub unsafe fn has_tagged_outgoing_params(&self) -> bool { self.unsafe_cast_to_code().has_tagged_outgoing_params() }

    #[inline]
    pub unsafe fn marked_for_deoptimization(&self) -> bool { self.unsafe_cast_to_code().marked_for_deoptimization() }

    #[inline]
    pub unsafe fn raw_instruction_stream(&self) -> TaggedObject { self.unsafe_cast_to_code().raw_instruction_stream() }

    #[inline]
    pub unsafe fn stack_slots(&self) -> u32 { self.unsafe_cast_to_code().stack_slots() }

    #[inline]
    pub unsafe fn parameter_count(&self) -> u16 { self.unsafe_cast_to_code().parameter_count() }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(&self) -> u16 {
        self.unsafe_cast_to_code().parameter_count_without_receiver()
    }

    #[inline]
    pub unsafe fn constant_pool(&self) -> usize { self.unsafe_cast_to_code().constant_pool() }

    #[inline]
    pub unsafe fn safepoint_table_address(&self) -> usize { self.unsafe_cast_to_code().safepoint_table_address() }

    #[inline]
    pub unsafe fn get_offset_from_instruction_start(&self, isolate: Ptr<Isolate>, pc: usize) -> i32 {
        self.unsafe_cast_to_code().get_offset_from_instruction_start(isolate, pc)
    }

    #[inline]
    pub unsafe fn instruction_start_with_isolate(&self, isolate: Ptr<Isolate>, pc: usize) -> usize {
        self.unsafe_cast_to_code().instruction_start_with_isolate(isolate, pc)
    }

    #[inline]
    pub unsafe fn can_deopt_at(&self, isolate: Ptr<Isolate>, pc: usize) -> bool {
        if !self.unsafe_cast_to_code().uses_deoptimization_data() {
            return false;
        }
        let deopt_data = unchecked_cast_2::<_, Tagged<DeoptimizationData>>(
            self.unsafe_cast_to_code().unchecked_deoptimization_data(),
        );
        let code_start_address = self.instruction_start();
        let mut i: u32 = 0;
        while i < deopt_data.deopt_count() {
            'next: {
                if deopt_data.pc(i as i32).value() == -1 {
                    break 'next;
                }
                let address = code_start_address.wrapping_add(deopt_data.pc(i as i32).value() as usize);
                if address == pc
                    && deopt_data.get_bytecode_offset_or_builtin_continuation_id(i as i32).ne(BytecodeOffset::none())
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
    pub unsafe fn instruction_size(&self) -> i32 { self.read_field::<i32>(Self::INSTRUCTION_SIZE_OFFSET as usize) }

    #[inline]
    pub unsafe fn set_instruction_size(&self, value: i32) {
        self.write_field::<i32>(Self::INSTRUCTION_SIZE_OFFSET as usize, value);
    }

    #[inline]
    pub unsafe fn metadata_size(&self) -> i32 { self.read_field::<i32>(Self::METADATA_SIZE_OFFSET as usize) }

    #[inline]
    pub unsafe fn set_metadata_size(&self, value: i32) {
        self.write_field::<i32>(Self::METADATA_SIZE_OFFSET as usize, value);
    }

    /// [handler_table_offset]: The offset where the exception handler table
    /// starts.
    #[inline]
    pub unsafe fn handler_table_offset(&self) -> i32 {
        self.read_field::<i32>(Self::HANDLER_TABLE_OFFSET_OFFSET as usize)
    }

    #[inline]
    pub unsafe fn set_handler_table_offset(&self, value: i32) {
        self.write_field::<i32>(Self::HANDLER_TABLE_OFFSET_OFFSET as usize, value);
    }

    /// [code_comments_offset]: Offset of the code comment section.
    #[inline]
    pub unsafe fn code_comments_offset(&self) -> i32 {
        self.read_field::<i32>(Self::CODE_COMMENTS_OFFSET_OFFSET as usize)
    }

    #[inline]
    pub unsafe fn set_code_comments_offset(&self, value: i32) {
        self.write_field::<i32>(Self::CODE_COMMENTS_OFFSET_OFFSET as usize, value);
    }

    /// [unwinding_info_offset]: Offset of the unwinding info section.
    #[inline]
    pub unsafe fn set_unwinding_info_offset(&self, value: i32) {
        self.write_field::<i32>(Self::UNWINDING_INFO_OFFSET_OFFSET as usize, value);
    }

    #[inline]
    pub unsafe fn unwinding_info_offset(&self) -> i32 {
        self.read_field::<i32>(Self::UNWINDING_INFO_OFFSET_OFFSET as usize)
    }

    /// [parameter_count]: The number of formal parameters, including the
    /// receiver. Currently only available for optimized functions.
    /// TODO(saelo): make this always available. This is just a matter of figuring
    /// out how to obtain the parameter count during code generation when no
    /// BytecodeArray is available from which it can be copied.
    #[inline]
    pub unsafe fn parameter_count(&self) -> u16 { self.read_field::<u16>(Self::PARAMETER_COUNT_OFFSET as usize) }

    #[inline]
    pub unsafe fn set_parameter_count(&self, value: u16) {
        self.write_field::<u16>(Self::PARAMETER_COUNT_OFFSET as usize, value);
    }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(&self) -> u16 { self.parameter_count().wrapping_sub(1) }

    /// [deoptimization_data]: Array containing data for deopt for non-baseline
    /// code.
    #[inline]
    pub unsafe fn deoptimization_data(&self) -> Tagged<DeoptimizationData> {
        // It's important to CHECK that the Code object uses deoptimization data. We
        // trust optimized code to have deoptimization data here, but the reference to
        // this code might be corrupted, such that we get type confusion on this field
        // in cases where we assume that it must be optimized code.
        sbxcheck!(self.uses_deoptimization_data(), c"uses_deoptimization_data()");
        trusted_cast::<DeoptimizationData, TrustedObject, _, _>(
            self.read_protected_pointer_field::<TrustedObject>(
                Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            ),
        )
    }

    /// [deoptimization_data]: Array containing data for deopt for non-baseline
    /// code.
    #[inline]
    pub unsafe fn set_deoptimization_data(&self, value: Tagged<DeoptimizationData>, mode: WriteBarrierMode) {
        sbxcheck!(self.uses_deoptimization_data(), c"uses_deoptimization_data()");
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(value.base));
        self.write_protected_pointer_field(
            Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            Tagged::from_tagged(value),
        );
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(value),
            mode,
        );
    }

    /// Whether this type of Code uses deoptimization data, in which case the
    /// deoptimization_data field will be populated.
    #[inline]
    pub unsafe fn uses_deoptimization_data(&self) -> bool { code_kind_uses_deoptimization_data(self.kind()) }

    /// If neither deoptimization data nor bytecode/interpreter data are used
    /// (e.g. for builtin code), the respective field will contain Smi::zero().
    #[inline]
    pub unsafe fn clear_deoptimization_data_and_interpreter_data(&self) {
        self.clear_protected_pointer_field(Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32);
    }

    #[inline]
    pub unsafe fn has_deoptimization_data_or_interpreter_data(&self) -> bool {
        !self.is_protected_pointer_field_empty(Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32)
    }

    /// [bytecode_or_interpreter_data]: BytecodeArray or InterpreterData for
    /// baseline code.
    #[inline]
    pub unsafe fn bytecode_or_interpreter_data(&self) -> TaggedUnion<Union<BytecodeArray, InterpreterData>> {
        // It's important to CHECK that the Code object is baseline code. We trust
        // baseline code to have bytecode/interpreter data here, but the reference to
        // this code might be corrupted, such that we get type confusion on this field
        // in cases where we assume that it must be baseline code.
        sbxcheck_eq!(self.kind(), c"kind() == CodeKind::BASELINE");
        trusted_cast::<Union<BytecodeArray, InterpreterData>, TrustedObject, _, _>(
            self.read_protected_pointer_field::<TrustedObject>(
                Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_bytecode_or_interpreter_data(
        &self,
        value: TaggedUnion<Union<BytecodeArray, InterpreterData>>,
        mode: WriteBarrierMode,
    ) {
        sbxcheck_eq!(self.kind(), c"kind() == CodeKind::BASELINE");
        self.write_protected_pointer_field(
            Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            Tagged::from_tagged_union(value),
        );
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged_union(value),
            mode,
        );
    }

    /// Returns the bytecode array for baseline code. It's allowed to be called
    /// only for baseline code.
    #[inline]
    pub unsafe fn get_baseline_bytecode_array(&self) -> Tagged<BytecodeArray> {
        let data = self.bytecode_or_interpreter_data();
        let mut bytecode_array = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<BytecodeArray, _, _, _, CastTraitsBytecodeArray, _>(data, bytecode_array.p()) {
            return bytecode_array;
        }
        sbx_cast_union::<InterpreterData, _, _, _, CastTraitsInterpreterData>(data).bytecode_array()
    }

    /// [source_position_table]: ByteArray for the source positions table for
    /// non-baseline code.
    #[inline]
    // DCHECK(has_source_position_table());
    pub unsafe fn source_position_table(&self) -> Tagged<TrustedByteArray> {
        self.read_protected_pointer_field::<TrustedByteArray>(Self::POSITION_TABLE_OFFSET as i32)
    }

    /// [source_position_table]: ByteArray for the source positions table for
    /// non-baseline code.
    #[inline]
    pub unsafe fn set_source_position_table(&self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        rt::dcheck!(!code_kind_uses_bytecode_offset_table(self.kind()));
        self.write_protected_pointer_field(Self::POSITION_TABLE_OFFSET as i32, Tagged::from_tagged(value));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::POSITION_TABLE_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(value),
            mode,
        );
    }

    /// [bytecode_offset_table]: ByteArray for the bytecode offset for baseline
    /// code.
    #[inline]
    // DCHECK(has_bytecode_offset_table());
    pub unsafe fn bytecode_offset_table(&self) -> Tagged<TrustedByteArray> {
        self.read_protected_pointer_field::<TrustedByteArray>(Self::POSITION_TABLE_OFFSET as i32)
    }

    /// [bytecode_offset_table]: ByteArray for the bytecode offset for baseline
    /// code.
    #[inline]
    pub unsafe fn set_bytecode_offset_table(&self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        rt::dcheck!(code_kind_uses_bytecode_offset_table(self.kind()));
        self.write_protected_pointer_field(Self::POSITION_TABLE_OFFSET as i32, Tagged::from_tagged(value));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::POSITION_TABLE_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_source_position_table_or_bytecode_offset_table(&self) -> bool {
        <TaggedField<Object, 12>>::load::<TaggedObject, 12>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        )
        .ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn has_source_position_table(&self) -> bool {
        let has_table = self.has_source_position_table_or_bytecode_offset_table()
            && !code_kind_uses_bytecode_offset_table(self.kind());
        rt::dcheck!(!!code_kind_may_lack_source_position_table(self.kind()) || has_table);
        has_table
    }

    #[inline]
    pub unsafe fn clear_source_position_table_and_bytecode_offset_table(&self) {
        <TaggedField<Object, 12>>::store_object::<12>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            TaggedObject::from_tagged_impl(Smi::zero().base),
        );
    }

    /// [wrapper] The CodeWrapper for this Code. When the sandbox is enabled, the
    /// Code object lives in trusted space outside of the sandbox, but the wrapper
    /// object lives inside the main heap and therefore inside the sandbox. As
    /// such, the wrapper object can be used in cases where a Code object needs to
    /// be referenced alongside other tagged pointer references (so for example
    /// inside a FixedArray).
    #[inline]
    pub unsafe fn set_wrapper(&self, value: Tagged<CodeWrapper>, mode: WriteBarrierMode) {
        // DCHECK(set_condition);
        <TaggedField<CodeWrapper, 16>>::store::<16>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::WRAPPER_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn wrapper(&self) -> Tagged<CodeWrapper> {
        let value = <TaggedField<CodeWrapper, 16>>::load::<Tagged<CodeWrapper>, 16>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        );
        // DCHECK(get_condition);
        value
    }

    #[inline]
    pub unsafe fn source_position_table_with_isolate(
        &self,
        isolate: Ptr<Isolate>,
        sfi: Tagged<SharedFunctionInfo>,
    ) -> Tagged<TrustedByteArray> {
        if matches!(self.kind(), CodeKind::BASELINE) {
            return sfi.get_bytecode_array_isolate(isolate).source_position_table();
        }
        if !self.has_source_position_table() {
            return isolate.factory().empty_trusted_byte_array().deref();
        }
        self.source_position_table()
    }

    #[inline]
    pub unsafe fn body_size(&self) -> i32 { self.instruction_size().wrapping_add(self.metadata_size()) }

    #[inline]
    pub unsafe fn instruction_end(&self) -> usize {
        self.instruction_start().wrapping_add(self.instruction_size() as usize)
    }

    #[inline]
    pub unsafe fn metadata_start(&self) -> usize {
        if self.has_instruction_stream() {
            return self.instruction_start().wrapping_add(self.instruction_size() as usize);
        }
        // An embedded builtin. Remapping is irrelevant wrt the metadata section so
        // we can simply use the global blob.
        // TODO(jgruber): Consider adding this as a physical Code field to avoid the
        // lookup. Alternatively, rename this (and callers) to camel-case to clarify
        // it's more than a simple accessor.
        EmbeddedData::from_blob().metadata_start_of(self.builtin_id())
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
    pub unsafe fn instruction_start_with_isolate(&self, isolate: Ptr<Isolate>, pc: usize) -> usize {
        if self.has_instruction_stream() {
            return self.instruction_start();
        }
        // Note we intentionally don't bounds-check that `pc` is within the returned
        // instruction area.
        EmbeddedData::from_blob_for_pc(isolate, pc).instruction_start_of(self.builtin_id())
    }

    #[inline]
    pub unsafe fn get_offset_from_instruction_start(&self, isolate: Ptr<Isolate>, pc: usize) -> i32 {
        let offset = pc.wrapping_sub(self.instruction_start_with_isolate(isolate, pc));
        rt::dcheck!(offset as i128 <= self.instruction_size() as i128);
        offset as i32
    }

    #[inline]
    pub unsafe fn metadata_end(&self) -> usize { self.metadata_start().wrapping_add(self.metadata_size() as usize) }

    #[inline]
    pub unsafe fn safepoint_table_address(&self) -> usize {
        self.metadata_start().wrapping_add(self.safepoint_table_offset() as usize)
    }

    #[inline]
    pub unsafe fn safepoint_table_size(&self) -> i32 {
        self.handler_table_offset().wrapping_sub(self.safepoint_table_offset())
    }

    #[inline]
    pub unsafe fn handler_table_address(&self) -> usize {
        self.metadata_start().wrapping_add(self.handler_table_offset() as usize)
    }

    #[inline]
    pub unsafe fn handler_table_size(&self) -> i32 {
        self.constant_pool_offset().wrapping_sub(self.handler_table_offset())
    }

    #[inline]
    pub unsafe fn has_handler_table(&self) -> bool { self.handler_table_size() > 0 }

    #[inline]
    pub unsafe fn constant_pool_size(&self) -> i32 {
        let size = self.code_comments_offset().wrapping_sub(self.constant_pool_offset());
        if !false {
            rt::dcheck!(size == 0);
            return 0;
        }
        rt::dcheck!(size >= 0);
        size
    }

    #[inline]
    pub unsafe fn has_constant_pool(&self) -> bool { self.constant_pool_size() > 0 }

    /// Unchecked accessors to be used during GC.
    #[inline]
    pub unsafe fn unchecked_deoptimization_data(&self) -> Tagged<ProtectedFixedArray> {
        unchecked_cast_2(
            self.read_protected_pointer_field::<TrustedObject>(
                Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn relocation_start(&self) -> Ptr<u8> {
        if self.has_instruction_stream() { self.instruction_stream().relocation_start() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn relocation_end(&self) -> Ptr<u8> {
        if self.has_instruction_stream() { self.instruction_stream().relocation_end() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn relocation_size(&self) -> i32 {
        if self.has_instruction_stream() { self.instruction_stream().relocation_size() } else { 0 }
    }

    #[inline]
    pub unsafe fn contains(&self, isolate: Ptr<Isolate>, inner_pointer: usize) -> bool {
        let start = self.instruction_start_with_isolate(isolate, inner_pointer);
        if inner_pointer < start {
            return false;
        }
        inner_pointer < start.wrapping_add(self.instruction_size() as usize)
    }

    /// The size of the associated InstructionStream object, if it exists.
    #[inline]
    pub unsafe fn instruction_stream_object_size(&self) -> i32 { InstructionStream::size_for(self.body_size()) }

    /// TODO(jgruber): This function tries to account for various parts of the
    /// object graph, but is incomplete. Take it as a lower bound for the memory
    /// associated with this Code object.
    #[inline]
    pub unsafe fn size_including_metadata(&self) -> i32 {
        let mut size = self.instruction_stream_object_size();
        size = size.wrapping_add(self.relocation_size());
        if self.uses_deoptimization_data() {
            size = size.wrapping_add(HeapObject::size(&self.deoptimization_data()));
        }
        size
    }

    #[inline]
    pub unsafe fn kind(&self) -> CodeKind { <BitField<CodeKind, 0, 4>>::decode(self.flags(RELAXED_LOAD)) }

    #[inline]
    pub unsafe fn get_bytecode_offset_for_baseline_pc(
        &self,
        baseline_pc: usize,
        bytecodes: Tagged<BytecodeArray>,
    ) -> i32 {
        check!(!self.is_baseline_trampoline_builtin(), c"!is_baseline_trampoline_builtin()");
        if self.is_baseline_leave_frame_builtin() {
            return FUNCTION_EXIT_BYTECODE_OFFSET;
        }
        rt::dcheck!(matches!(self.kind(), CodeKind::BASELINE));
        // Make sure the provided bytecode array matches the bytecode offset table.
        let _cmp = cmp_eq_impl_5(bytecodes, self.get_baseline_bytecode_array());
        rt::check!(_cmp, v8_fatal, c"bytecodes == GetBaselineBytecodeArray()");
        rt::object!(
            offset_iterator = BytecodeOffsetIterator::construct_tagged(self.bytecode_offset_table(), bytecodes)
        );
        let pc_offset = baseline_pc.wrapping_sub(self.instruction_start());
        rt::dcheck!((pc_offset as i128) < self.instruction_size() as i128);
        offset_iterator.advance_to_pc_offset(pc_offset);
        offset_iterator.current_bytecode_offset()
    }

    #[inline]
    pub unsafe fn get_baseline_pc_for_bytecode_offset(
        &self,
        bytecode_offset: i32,
        position: BytecodeToPCPosition,
        bytecodes: Tagged<BytecodeArray>,
    ) -> usize {
        rt::dcheck!(matches!(self.kind(), CodeKind::BASELINE));
        // The following check ties together the bytecode being executed in
        // Generate_BaselineOrInterpreterEntry with the bytecode that was used to
        // compile this baseline code. Together, this ensures that we don't OSR into a
        // wrong code object.
        let _cmp = cmp_eq_impl_5(bytecodes, self.get_baseline_bytecode_array());
        rt::check!(_cmp, v8_fatal, c"bytecodes == GetBaselineBytecodeArray()");
        rt::object!(
            offset_iterator = BytecodeOffsetIterator::construct_tagged(self.bytecode_offset_table(), bytecodes)
        );
        offset_iterator.advance_to_bytecode_offset(bytecode_offset);
        let pc: usize = if matches!(position, BytecodeToPCPosition::PcAtStartOfBytecode) {
            offset_iterator.current_pc_start_offset()
        } else {
            offset_iterator.current_pc_end_offset()
        };
        pc
    }

    #[inline]
    pub unsafe fn get_baseline_start_pc_for_bytecode_offset(
        &self,
        bytecode_offset: i32,
        bytecodes: Tagged<BytecodeArray>,
    ) -> usize {
        self.get_baseline_pc_for_bytecode_offset(bytecode_offset, BytecodeToPCPosition::PcAtStartOfBytecode, bytecodes)
    }

    #[inline]
    pub unsafe fn get_baseline_end_pc_for_bytecode_offset(
        &self,
        bytecode_offset: i32,
        bytecodes: Tagged<BytecodeArray>,
    ) -> usize {
        self.get_baseline_pc_for_bytecode_offset(bytecode_offset, BytecodeToPCPosition::PcAtEndOfBytecode, bytecodes)
    }

    /// Returns the PC of the next bytecode in execution order.
    /// If the bytecode at the given offset is JumpLoop, the PC of the jump target
    /// is returned. Other jumps are not allowed.
    /// For other bytecodes this is equivalent to
    /// get_baseline_end_pc_for_bytecode_offset.
    #[inline]
    pub unsafe fn get_baseline_pc_for_next_executed_bytecode(
        &self,
        bytecode_offset: i32,
        mut bytecodes: Tagged<BytecodeArray>,
    ) -> usize {
        let _cmp = matches!(self.kind(), CodeKind::BASELINE);
        rt::check!(_cmp, v8_fatal, c"kind() == CodeKind::BASELINE");
        rt::object!(
            offset_iterator = BytecodeOffsetIterator::construct_tagged(self.bytecode_offset_table(), bytecodes)
        );
        let bytecodes_handle = Handle_2::<BytecodeArray>::with_location(bytecodes.p().cast());
        rt::object!(bytecode_iterator = BytecodeArrayIterator::construct(bytecodes_handle, bytecode_offset));
        let bytecode = bytecode_iterator.current_bytecode();
        if matches!(bytecode, Bytecode::JumpLoop) {
            self.get_baseline_start_pc_for_bytecode_offset(bytecode_iterator.get_jump_target_offset(), bytecodes)
        } else {
            self.get_baseline_end_pc_for_bytecode_offset(bytecode_offset, bytecodes)
        }
    }
}

#[inline]
pub unsafe fn code_kind_has_tagged_outgoing_params(kind: CodeKind) -> bool {
    !matches!(kind, CodeKind::JS_TO_WASM_FUNCTION | CodeKind::C_WASM_ENTRY | CodeKind::WASM_FUNCTION)
}

impl Code {
    /// Tells whether the outgoing parameters of this code are tagged pointers.
    #[inline]
    pub unsafe fn has_tagged_outgoing_params(&self) -> bool {
        code_kind_has_tagged_outgoing_params(self.kind()) && self.builtin_id() != builtin::WasmCompileLazy
    }

    #[inline]
    pub unsafe fn is_disabled_builtin(&self) -> bool {
        <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(self.flags(RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_is_disabled_builtin(&self, value: bool) {
        rt::dcheck!(self.is_builtin());
        let previous = self.flags(RELAXED_LOAD) as i32;
        let updated = <BitField<bool, 4, 1>>::update::<{ <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }>(
            previous as u32,
            value,
        ) as i32;
        self.set_flags(updated as u32, RELAXED_STORE);
    }

    /// [is_context_specialized]: Tells whether the code object was specialized to
    /// a constant context.
    #[inline]
    pub unsafe fn is_context_specialized(&self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.flags(RELAXED_LOAD))
    }

    /// [is_turbofanned]: Tells whether the code object was generated by the
    /// TurboFan optimizing compiler.
    #[inline]
    pub unsafe fn is_turbofanned(&self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.flags(RELAXED_LOAD))
    }

    /// [is_maglevved]: Tells whether the code object was generated by the
    /// Maglev optimizing compiler.
    #[inline]
    pub unsafe fn is_maglevved(&self) -> bool { matches!(self.kind(), CodeKind::MAGLEV) }

    #[inline]
    pub unsafe fn inlined_bytecode_size(&self) -> u32 {
        let size = relaxed_load_i32(
            Ptr::new(
                self.ptr()
                    .wrapping_add(Self::INLINED_BYTECODE_SIZE_OFFSET as usize)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
            )
            .raw(),
        ) as u32;
        rt::dcheck!(code_kind_is_optimized_js_function(self.kind()) || size == 0);
        size
    }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(&self, size: u32) {
        rt::dcheck!(code_kind_is_optimized_js_function(self.kind()) || size == 0);
        relaxed_store_i32(
            Ptr::new(
                self.ptr()
                    .wrapping_add(Self::INLINED_BYTECODE_SIZE_OFFSET as usize)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
            )
            .raw(),
            size as i32,
        );
    }

    /// For optimized on-heap wasm-js wrappers, we repurpose the (otherwise unused)
    /// 32-bit InlinedBytecodeSize field to encode two 16 values needed for scanning
    /// the frame: the count and starting offset of incoming tagged parameters.
    /// TODO(wasm): Eventually the wrappers should be managed off-heap by the wasm
    /// engine. Remove these accessors when that is the case.
    #[inline]
    pub unsafe fn set_wasm_js_tagged_parameter_count(&self, count: u16) {
        rt::dcheck!(matches!(self.kind(), CodeKind::WASM_TO_JS_FUNCTION));
        relaxed_store_i16(
            Ptr::new(
                self.ptr()
                    .wrapping_add(Self::INLINED_BYTECODE_SIZE_OFFSET as usize)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i16,
            )
            .raw(),
            count as i16,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_js_first_tagged_parameter(&self, count: u16) {
        rt::dcheck!(matches!(self.kind(), CodeKind::WASM_TO_JS_FUNCTION));
        relaxed_store_i16(
            Ptr::new(
                self.ptr()
                    .wrapping_add(Self::INLINED_BYTECODE_SIZE_OFFSET as usize)
                    .wrapping_add(2)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i16,
            )
            .raw(),
            count as i16,
        );
    }

    #[inline]
    pub unsafe fn osr_offset(&self) -> BytecodeOffset {
        BytecodeOffset::new(relaxed_load_i32(
            Ptr::new(self.ptr().wrapping_add(Self::OSR_OFFSET_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize)
                as *mut i32)
            .raw(),
        ))
    }

    #[inline]
    pub unsafe fn set_osr_offset(&self, offset: BytecodeOffset) {
        relaxed_store_i32(
            Ptr::new(self.ptr().wrapping_add(Self::OSR_OFFSET_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize)
                as *mut i32)
            .raw(),
            offset.to_int(),
        );
    }

    /// [stack_slots]: If {uses_safepoint_table()}, the number of stack slots
    /// reserved in the code prologue; otherwise 0.
    #[inline]
    pub unsafe fn stack_slots(&self) -> u32 {
        // DCHECK_IMPLIES(safepoint_table_size() > 0, uses_safepoint_table());
        if self.safepoint_table_size() == 0 {
            return 0;
        }
        rt::dcheck!(self.safepoint_table_size() >= size_of::<u32>() as i32);
        const { assert!(SAFEPOINT_TABLE_STACK_SLOTS_OFFSET == 0) };
        *memory::<u32>(self.safepoint_table_address() + SAFEPOINT_TABLE_STACK_SLOTS_OFFSET as usize)
    }

    #[inline]
    pub unsafe fn marked_for_deoptimization(&self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.flags(RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_marked_for_deoptimization(&self, flag: bool) {
        rt::dcheck!(!flag || AllowDeoptimization::is_allowed(Isolate::Current()));
        let previous = self.flags(RELAXED_LOAD) as i32;
        let updated = <BitField<bool, 7, 1>>::update::<{ <BitField<bool, 7, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_7 }>(
            previous as u32,
            flag,
        ) as i32;
        self.set_flags(updated as u32, RELAXED_STORE);
    }

    /// [embedded_objects_cleared]: If code_kind_is_optimized_js_function(kind), tells
    /// whether the embedded objects in the code marked for deoptimization were
    /// cleared. Note that embedded_objects_cleared() implies
    /// marked_for_deoptimization().
    #[inline]
    pub unsafe fn embedded_objects_cleared(&self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.flags(RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_embedded_objects_cleared(&self, flag: bool) {
        rt::dcheck!(!flag || self.marked_for_deoptimization());
        let previous = self.flags(RELAXED_LOAD) as i32;
        let updated = <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_8 }>(
            previous as u32,
            flag,
        ) as i32;
        self.set_flags(updated as u32, RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn can_have_weak_objects(&self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.flags(RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_can_have_weak_objects(&self, value: bool) {
        let previous = self.flags(RELAXED_LOAD) as i32;
        let updated = <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }>(
            previous as u32,
            value,
        ) as i32;
        self.set_flags(updated as u32, RELAXED_STORE);
    }

    /// [constant_pool offset]: Offset of the constant pool.
    #[inline]
    pub unsafe fn constant_pool_offset(&self) -> i32 {
        if !false {
            // Redirection needed since the field doesn't exist in this case.
            return self.code_comments_offset();
        }
        self.read_field::<i32>(Self::CONSTANT_POOL_OFFSET_OFFSET as usize)
    }

    /// [constant_pool offset]: Offset of the constant pool.
    #[inline]
    pub unsafe fn set_constant_pool_offset(&self, value: i32) {
        if !false {
            // Redirection needed since the field doesn't exist in this case.
            return;
        }
        rt::dcheck!(value <= self.metadata_size());
        self.write_field::<i32>(Self::CONSTANT_POOL_OFFSET_OFFSET as usize, value);
    }

    #[inline]
    pub unsafe fn constant_pool(&self) -> usize {
        if !self.has_constant_pool() {
            return NULL_ADDRESS;
        }
        self.metadata_start().wrapping_add(self.constant_pool_offset() as usize)
    }

    #[inline]
    pub unsafe fn code_comments(&self) -> usize {
        self.metadata_start().wrapping_add(self.code_comments_offset() as usize)
    }

    #[inline]
    pub unsafe fn code_comments_size(&self) -> i32 {
        self.jump_table_info_offset().wrapping_sub(self.code_comments_offset())
    }

    /// [jump_table_info offset]: Offset of the jump table info.
    #[inline]
    pub unsafe fn jump_table_info_offset(&self) -> i32 {
        // Redirection needed since the field doesn't exist in this case.
        self.unwinding_info_offset()
    }

    /// [jump_table_info offset]: Offset of the jump table info.
    #[inline]
    pub unsafe fn set_jump_table_info_offset(&self, value: i32) {
        // Redirection needed since the field doesn't exist in this case.
    }

    #[inline]
    pub unsafe fn jump_table_info(&self) -> usize {
        self.metadata_start().wrapping_add(self.jump_table_info_offset() as usize)
    }

    #[inline]
    pub unsafe fn jump_table_info_size(&self) -> i32 {
        self.unwinding_info_offset().wrapping_sub(self.jump_table_info_offset())
    }

    #[inline]
    pub unsafe fn unwinding_info_start(&self) -> usize {
        self.metadata_start().wrapping_add(self.unwinding_info_offset() as usize)
    }

    #[inline]
    pub unsafe fn unwinding_info_end(&self) -> usize { self.metadata_end() }

    #[inline]
    pub unsafe fn unwinding_info_size(&self) -> i32 {
        self.unwinding_info_end().wrapping_sub(self.unwinding_info_start()) as i32
    }

    #[inline]
    pub unsafe fn has_unwinding_info(&self) -> bool { self.unwinding_info_size() > 0 }

    #[inline]
    pub unsafe fn from_target_address(address: usize) -> Tagged<Self> {
        InstructionStream::from_target_address(address).code(ACQUIRE_LOAD)
    }

    #[inline]
    pub unsafe fn can_contain_weak_objects(&self) -> bool { self.is_optimized_code() && self.can_have_weak_objects() }

    #[inline]
    pub unsafe fn is_weak_object(&self, object: TaggedHeapObject) -> bool {
        self.can_contain_weak_objects() && Self::is_weak_object_in_optimized_code(object)
    }

    #[inline]
    pub unsafe fn is_weak_object_in_optimized_code(object: TaggedHeapObject) -> bool {
        let map_object = object.map_with_tag(ACQUIRE_LOAD);
        if is_map_map(map_object) {
            return cast::<Map, HeapObject, _, Tagged<Map>>(object).can_transition();
        }
        is_property_cell_map(map_object) || is_js_receiver_map_(map_object) || is_context_map_(map_object)
    }

    #[inline]
    pub unsafe fn is_weak_object_in_optimized_code_js_dispatch_handle(&self, p1: JSDispatchHandle) -> bool {
        // Dispatch handles are always treated weakly in optimized code.
        rt::dcheck!(self.is_optimized_code());
        true
    }

    #[inline]
    pub unsafe fn is_weak_object_in_deoptimization_literal_array(object: TaggedObject) -> bool {
        // Maps must be strong because they can be used as part of the description for
        // how to materialize an object upon deoptimization, in which case it is
        // possible to reach the code that requires the Map without anything else
        // holding a strong pointer to that Map.
        HeapObject::is_heap_object_object(object)
            && !is_map(object)
            && Self::is_weak_object_in_optimized_code(cast::<HeapObject, Object, _, _>(object))
    }

    #[inline]
    pub unsafe fn iterate_deoptimization_literals(&self, v: Ptr<RootVisitor>) {
        if !self.uses_deoptimization_data() {
            rt::dcheck!(
                matches!(self.kind(), CodeKind::BASELINE) || !self.has_deoptimization_data_or_interpreter_data()
            );
            return;
        }
        let deopt_data = self.deoptimization_data();
        if *Ptr::to(&mut TrustedFixedArrayBase::ulength(&deopt_data)).value_move() == 0 {
            return;
        }
        let literals = deopt_data.literal_array();
        let literals_length = *Ptr::to(&mut literals.ulength()).value_move();
        for i in 0..literals_length {
            let maybe_literal = literals.get_raw(i as i32);
            let mut heap_literal = TaggedHeapObject::new();
            if maybe_literal.get_heap_object_with_result_weak(heap_literal.p()) {
                v.dyn_visit_root_pointer(
                    Root::StackRoots,
                    c"deoptimization literal".p(),
                    FullObjectSlot::with_object(heap_literal.p().cast()),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn raw_instruction_stream(&self) -> TaggedObject {
        TaggedField::<Object, 20, ExternalCodeCompressionScheme>::load::<_, 20>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_raw_instruction_stream(&self, value: TaggedObject, mode: WriteBarrierMode) {
        TaggedField::<Object, 20, ExternalCodeCompressionScheme>::release_store(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::INSTRUCTION_STREAM_OFFSET as i32),
            value,
            mode,
        );
    }

    /// Whether this Code object has an associated InstructionStream (embedded
    /// builtins don't).
    #[inline]
    pub unsafe fn has_instruction_stream(&self) -> bool {
        let value = self.read_field::<u32>(Self::INSTRUCTION_STREAM_OFFSET as usize);
        value != 0
    }

    /// Back-reference to the InstructionStream object.
    ///
    /// Note the cage-less accessor versions may not be called if the current Code
    /// object is in_read_only_space. That may only be the case for Code objects
    /// representing builtins, or in other words, Code objects for which
    /// has_instruction_stream() is never true.
    #[inline]
    // DCHECK(has_instruction_stream());
    pub unsafe fn instruction_stream(&self) -> Tagged<InstructionStream> {
        TaggedField::<InstructionStream, 20, ExternalCodeCompressionScheme>::load::<_, 20>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        )
    }

    /// An unchecked accessor to be used during GC.
    #[inline]
    pub unsafe fn unchecked_instruction_stream(&self) -> Tagged<InstructionStream> {
        unchecked_cast(self.raw_instruction_stream())
    }

    #[inline]
    // DCHECK(has_instruction_stream());
    pub unsafe fn instruction_stream_with_tag(&self, tag: RelaxedLoadTag) -> Tagged<InstructionStream> {
        TaggedField::<InstructionStream, 20, ExternalCodeCompressionScheme>::relaxed_load(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        )
    }

    /// The start of the associated instruction stream. Points either into an
    /// on-heap InstructionStream object, or to the beginning of an embedded
    /// builtin.
    #[inline]
    pub unsafe fn instruction_start(&self) -> usize {
        let tag = self.entrypoint_tag();
        self.read_field::<usize>(Self::INSTRUCTION_START_OFFSET as usize) ^ tag
    }

    #[inline]
    pub unsafe fn set_instruction_start(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(value >> CODE_ENTRYPOINT_TAG_SHIFT == 0);
        let tag = self.entrypoint_tag();
        self.write_field::<usize>(Self::INSTRUCTION_START_OFFSET as usize, value ^ tag);
    }

    #[inline]
    pub unsafe fn entrypoint_tag(&self) -> CodeEntrypointTag {
        // TODO(40948502, sandbox): cache the unshifted entrypoint_tag value
        // in the Code object to simplify things and avoid the need to execute
        // multiple switches for builtin case.
        match self.kind() {
            CodeKind::BYTECODE_HANDLER => BYTECODE_HANDLER_ENTRYPOINT_TAG,
            CodeKind::BUILTIN => {
                if self.is_disabled_builtin() {
                    return DISABLED_BUILTIN_ENTRYPOINT_TAG;
                }
                Builtins::EntrypointTagFor(self.builtin_id())
            }
            CodeKind::REGEXP => REGEXP_ENTRYPOINT_TAG,
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_CAPI_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION => {
                WASM_ENTRYPOINT_TAG
            }
            CodeKind::JS_TO_WASM_FUNCTION => JS_ENTRYPOINT_TAG,
            CodeKind::FOR_TESTING => CODE_ENTRYPOINT_TAG_FOR_TESTING,
            CodeKind::FOR_TESTING_JS => JS_ENTRYPOINT_TAG,
            CodeKind::C_WASM_ENTRY => INVALID_ENTRYPOINT_TAG,
            CodeKind::WASM_STACK_ENTRY => {
                // TODO(thibaudm): assign proper entrypoint tag.
                unreachable!()
            }
            CodeKind::BASELINE | CodeKind::MAGLEV | CodeKind::TURBOFAN_JS => JS_ENTRYPOINT_TAG,
            CodeKind::INTERPRETED_FUNCTION => {
                // This kind is never used for Code objects.
                unreachable!()
            }
        }
    }

    /// The sandboxing mode that this code expects to run in.
    #[inline]
    pub unsafe fn sandboxing_mode(&self) -> CodeSandboxingMode {
        if self.is_builtin() {
            Builtins::SandboxingModeOf(self.builtin_id())
        } else {
            // All runtime-generated code should run sandboxed.
            CodeSandboxingMode::Sandboxed
        }
    }

    #[inline]
    pub unsafe fn set_instruction_stream_and_instruction_start(
        &self,
        isolate: IsolateForSandbox,
        code: Tagged<InstructionStream>,
        mode: WriteBarrierMode,
    ) {
        self.set_raw_instruction_stream(TaggedObject::from_tagged_impl(code.base.base), mode);
        self.set_instruction_start(isolate, code.instruction_start());
    }

    #[inline]
    pub unsafe fn set_instruction_start_for_off_heap_builtin(&self, isolate: IsolateForSandbox, entry: usize) {
        rt::dcheck!(!self.has_instruction_stream());
        self.set_instruction_start(isolate, entry);
    }

    #[inline]
    pub unsafe fn clear_instruction_start_for_serialization(&self, isolate: IsolateForSandbox) {
        // The instruction start is stored in this object's code pointer table.
        self.write_field::<u32>(offset_of!(ExposedTrustedObject, self_trusted_pointer), NULL_TRUSTED_POINTER_HANDLE);
        self.set_instruction_start(isolate, NULL_ADDRESS);
        TaggedField::<Object, 20, ExternalCodeCompressionScheme>::release_store(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            TaggedObject::from_tagged_impl(Smi::zero().base),
        );
    }

    #[inline]
    pub unsafe fn update_instruction_start(&self, isolate: IsolateForSandbox, istream: Tagged<InstructionStream>) {
        // DCHECK_EQ(raw_instruction_stream(), istream);
        self.set_instruction_start(isolate, istream.instruction_start());
    }

    /// Clear uninitialized padding space. This ensures that the snapshot content
    /// is deterministic.
    #[inline]
    pub unsafe fn clear_padding(&self) {
        if Self::SIZE as i32 - Self::UNALIGNED_SIZE as i32 == 0 {
            return;
        }
        fill_n_u8(
            Ptr::new(self.address().wrapping_add(Self::UNALIGNED_SIZE as usize) as *mut u8),
            Self::SIZE as i32 - Self::UNALIGNED_SIZE as i32,
            Ptr::to(&mut 0),
        );
    }

    #[inline]
    pub unsafe fn flags(&self, p1: RelaxedLoadTag) -> u32 {
        relaxed_load_i32(
            Ptr::new(
                self.ptr().wrapping_add(Self::FLAGS_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32
            )
            .raw(),
        ) as u32
    }

    #[inline]
    pub unsafe fn set_flags(&self, value: u32, p2: RelaxedStoreTag) {
        relaxed_store_i32(
            Ptr::new(
                self.ptr().wrapping_add(Self::FLAGS_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32
            )
            .raw(),
            value as i32,
        );
    }

    #[inline]
    pub unsafe fn initialize_flags(&self, kind: CodeKind, is_context_specialized: bool, is_turbofanned: bool) {
        // DCHECK(!CodeKindIsInterpretedJSFunction(kind));
        let value = <BitField<CodeKind, 0, 4>>::encode(kind)
            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(is_context_specialized)
            | <BitField<bool, 5, 1>>::encode::<{ BIT_FIELD_SHIFT_5 }>(is_turbofanned);
        const { assert!(Self::FLAGS_OFFSET_END as i32 + 1 - Self::FLAGS_OFFSET as i32 == INT32_SIZE) };
        self.set_flags(value, RELAXED_STORE);
    }
}

// Ensure builtin_id field fits into int16_t, so that we can rely on sign
// extension to convert int16_t{-1} to kNoBuiltinId.
// If the asserts fail, update the code that use BUILTIN_ID_OFFSET below.
const _: () = assert!(builtin::NoBuiltinId == -1);

const _: () = assert!(crate::builtin_definitions::COUNT < i16::MAX as i32);

impl Code {
    #[inline]
    pub unsafe fn set_builtin_id(&self, builtin_id: Builtin) {
        const { assert!(Self::BUILTIN_ID_OFFSET_END as i32 + 1 - Self::BUILTIN_ID_OFFSET as i32 == INT16_SIZE) };
        self.relaxed_write_field_i16(Self::BUILTIN_ID_OFFSET as usize, builtin_id as i16);
    }

    #[inline]
    pub unsafe fn builtin_id(&self) -> Builtin {
        // Rely on sign-extension when converting int16_t to int to preserve
        // kNoBuiltinId value.
        const { assert!(Self::BUILTIN_ID_OFFSET_END as i32 + 1 - Self::BUILTIN_ID_OFFSET as i32 == INT16_SIZE) };
        const { assert!(builtin::NoBuiltinId as i16 as i32 == builtin::NoBuiltinId) };
        let value = self.read_field::<i16>(Self::BUILTIN_ID_OFFSET as usize) as i32;
        value
    }

    #[inline]
    pub unsafe fn is_builtin(&self) -> bool { self.builtin_id() != builtin::NoBuiltinId }

    #[inline]
    pub unsafe fn is_optimized_code(&self) -> bool { code_kind_is_optimized_js_function(self.kind()) }

    #[inline]
    pub unsafe fn is_interpreter_trampoline_builtin(&self) -> bool {
        is_interpreter_trampoline_builtin(self.builtin_id())
    }

    #[inline]
    pub unsafe fn is_baseline_trampoline_builtin(&self) -> bool { is_baseline_trampoline_builtin(self.builtin_id()) }

    #[inline]
    pub unsafe fn is_baseline_leave_frame_builtin(&self) -> bool { self.builtin_id() == builtin::BaselineLeaveFrame }

    #[inline]
    pub unsafe fn js_dispatch_handle(&self) -> JSDispatchHandle {
        JSDispatchHandle::new(self.read_field::<u32>(Self::DISPATCH_HANDLE_OFFSET as usize))
    }

    #[inline]
    pub unsafe fn set_js_dispatch_handle(&self, handle: JSDispatchHandle) {
        self.relaxed_write_field_u32(Self::DISPATCH_HANDLE_OFFSET as usize, *handle.value_mut());
    }
}

impl CodeWrapper {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().code_wrapper_map());
        self.m().code = CodePointerMember::new();
    }

    #[inline]
    pub unsafe fn code(&self, isolate: IsolateForSandbox) -> Tagged<Code> { self.code.load::<13>(isolate) }

    #[inline]
    pub unsafe fn code_with_tag(&self, isolate: IsolateForSandbox, tag: AcquireLoadTag) -> Tagged<Code> {
        self.code.acquire_load::<13>(isolate)
    }

    #[inline]
    pub unsafe fn set_code(&self, value: Tagged<Code>, mode: WriteBarrierMode) {
        self.code.store_2::<13>(self.base.base.p(), value, mode);
    }
}

impl Code {
    /// TODO(jgruber): These field names are incomplete, we've squashed in more
    /// overloaded contents in the meantime. Update the field names.
    pub unsafe fn raw_deoptimization_data_or_interpreter_data(&self) -> TaggedObject {
        self.raw_protected_pointer_field(Self::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32).base.load()
    }

    pub unsafe fn raw_position_table(&self) -> TaggedObject {
        self.raw_protected_pointer_field(Self::POSITION_TABLE_OFFSET as i32).base.load()
    }

    /// This function should be called only from GC.
    pub unsafe fn clear_embedded_objects_and_js_dispatch_handles(&self, heap: Ptr<Heap>) {
        let undefined = ReadOnlyRoots::from_heap(heap).undefined_value().base.base;
        let istream = self.unchecked_instruction_stream();
        let mut mode_mask = RelocInfo::embedded_object_mode_mask();
        mode_mask |= RelocInfo::js_dispatch_handle_mode_mask();
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::lookup_jit_allocation(
                    istream.address(),
                    istream.size() as usize,
                    JitAllocationType::InstructionStream,
                    true
                )
            );
            rt::local!(it = WritableRelocIterator::construct(jit_allocation, istream, self.constant_pool(), mode_mask));
            while !it.done() {
                let mode = it.rinfo().rmode();
                if RelocInfo::is_embedded_object_mode(mode) {
                    it.rinfo().set_target_object_instruction_stream(
                        istream,
                        undefined,
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
                    );
                } else {
                    it.rinfo().set_js_dispatch_handle(
                        istream,
                        NULL_JS_DISPATCH_HANDLE,
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
                    );
                }
                it.next();
            }
        }
        self.set_embedded_objects_cleared(true);
    }

    /// Flushes the instruction cache for the executable instructions of this code
    /// object. Make sure to call this while the code is still writable.
    pub unsafe fn flush_i_cache(&self) {
        flush_instruction_cache(self.instruction_start(), self.instruction_size() as usize);
    }

    pub unsafe fn source_position(&self, mut offset: i32) -> i32 {
        let _cmp = !matches!(self.kind(), CodeKind::BASELINE);
        rt::check!(_cmp, v8_fatal, c"kind() != CodeKind::BASELINE");
        // Subtract one because the current PC is one instruction after the call site.
        offset = offset.wrapping_sub(1);
        let mut position: i32 = 0;
        if !self.has_source_position_table() {
            return position;
        }
        {
            rt::local!(
                it = SourcePositionTableIterator::construct(
                    self.source_position_table(),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::DontSkipFunctionEntry
                )
            );
            while !it.done() && it.code_offset() <= offset {
                position = it.source_position().script_offset();
                it.advance();
            }
        }
        position
    }

    pub unsafe fn source_statement_position(&self, mut offset: i32) -> i32 {
        let _cmp = !matches!(self.kind(), CodeKind::BASELINE);
        rt::check!(_cmp, v8_fatal, c"kind() != CodeKind::BASELINE");
        // Subtract one because the current PC is one instruction after the call site.
        offset = offset.wrapping_sub(1);
        let mut position: i32 = 0;
        if !self.has_source_position_table() {
            return position;
        }
        {
            rt::local!(
                it = SourcePositionTableIterator::construct(
                    self.source_position_table(),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !it.done() && it.code_offset() <= offset {
                if it.is_statement() {
                    position = it.source_position().script_offset();
                }
                it.advance();
            }
        }
        position
    }

    pub unsafe fn is_isolate_independent(&self, isolate: Ptr<Isolate>) -> bool {
        {
            rt::local!(it = RelocIterator::construct_with_code(Tagged::from_ptr(self.p()), MODE_MASK));
            while !it.done() {
                'next: {
                    // On these platforms we emit relative builtin-to-builtin
                    // jumps for isolate independent builtins in the snapshot. They are later
                    // rewritten as pc-relative jumps to the off-heap instruction stream and are
                    // thus process-independent. See also: finalize_embedded_code_targets.
                    if RelocInfo::is_code_target_mode(it.rinfo().rmode()) {
                        let target_address = it.rinfo().target_address();
                        if OffHeapInstructionStream::pc_is_off_heap(isolate, target_address) {
                            break 'next;
                        }
                        let target = Self::from_target_address(target_address);
                        if Builtins::IsIsolateIndependentBuiltin(target) {
                            break 'next;
                        }
                    }
                    return false;
                }
                it.next();
            }
        }
        true
    }
}

pub const MODE_MASK: i32 = 47358;

impl Code {
    /// Returns true if the function is inlined in the code.
    pub unsafe fn inlines(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        // We can only check for inlining for optimized code.
        rt::dcheck!(self.is_optimized_code());
        let data = self.deoptimization_data();
        if *Ptr::to(&mut TrustedFixedArrayBase::ulength(&data)).value_move() == 0 {
            return false;
        }
        if data.get_shared_function_info().base.base.eq(sfi.base.base) {
            return true;
        }
        let literals = data.literal_array();
        let inlined_count = data.inlined_function_count().value();
        for i in 0..inlined_count {
            if cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(literals.get(i))
                .base
                .base
                .eq(sfi.base.base)
            {
                return true;
            }
        }
        false
    }

    // Support for short builtin calls END.

    pub unsafe fn set_marked_for_deoptimization_isolate(&self, isolate: Ptr<Isolate>, reason: LazyDeoptimizeReason) {
        // We've already marked for deoptimization, return.
        if self.marked_for_deoptimization() {
            return;
        }
        self.set_marked_for_deoptimization(true);
        // Eager deopts are already logged by the deoptimizer.
        if !matches!(reason, LazyDeoptimizeReason::EagerDeopt)
            && (V8_FLAGS.trace_deopt.to_value() || V8_FLAGS.log_deopt.to_value())
        {
            self.trace_mark_for_deoptimization(isolate, reason);
        }
        let handle = self.js_dispatch_handle();
        if !eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            let jdt = isolate.js_dispatch_table();
            let cur = jdt.get_code(handle);
            if Tagged::from_ptr(self.p()).base.base.safe_equals(cur.base.base) {
                if V8_FLAGS.reopt_after_lazy_deopts.to_value() && isolate.concurrent_recompilation_enabled() {
                    jdt.set_code_no_write_barrier(
                        handle,
                        isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline).deref(),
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
                        LazyDeoptimizeReason::AllocationSiteTransitionChange
                        | LazyDeoptimizeReason::EmptyContextExtensionChange
                        | LazyDeoptimizeReason::FrameValueMaterialized
                        | LazyDeoptimizeReason::PropertyCellChange
                        | LazyDeoptimizeReason::ContextCellChange
                        | LazyDeoptimizeReason::PrototypeChange
                        | LazyDeoptimizeReason::ExceptionCaught
                        | LazyDeoptimizeReason::FieldTypeConstChange
                        | LazyDeoptimizeReason::FieldRepresentationChange
                        | LazyDeoptimizeReason::FieldTypeChange
                        | LazyDeoptimizeReason::InitialMapChange
                        | LazyDeoptimizeReason::MapDeprecated => {
                            jdt.set_tiering_request(handle, tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED, isolate);
                        }
                        _ => {
                            // TODO(olivf): This trampoline is just used to reset the budget. If
                            // we knew the feedback cell and the bytecode size here, we could
                            // directly reset the budget.
                            jdt.set_tiering_request(handle, tiering_builtin::MARK_LAZY_DEOPTIMIZED, isolate);
                        }
                    }
                } else {
                    jdt.set_code_no_write_barrier(
                        handle,
                        isolate.builtins().code_handle(builtin::CompileLazy).deref(),
                        isolate,
                    );
                }
            }
            // Ensure we don't try to patch the entry multiple times.
            self.set_js_dispatch_handle(NULL_JS_DISPATCH_HANDLE);
        }
        // TODO(422951610): Zapping code discovered a bug in
        // --maglev-inline-api-calls. Remove the flag check here once the bug is
        // fixed.
        if !V8_FLAGS.maglev_inline_api_calls.to_value() {
            // Zap the executable instructions of the code object so that execution
            // traps immediately if deoptimization fails to happen, but keep the
            // deoptimization exits (emitted at the end of the instruction stream for
            // optimized code) intact so active stack frames can still lazy-deoptimize.
            let start = self.instruction_start();
            let mut end = self.instruction_end();
            if self.uses_deoptimization_data() {
                let data = self.deoptimization_data();
                if *Ptr::to(&mut TrustedFixedArrayBase::ulength(&data)).value_move() > 0 {
                    end = start.wrapping_add(data.deopt_exit_start().value() as usize);
                }
            }
            rt::local!(it = RelocIterator::construct_with_istream(self.instruction_stream(), ALL_MODES_MASK));
            Deoptimizer::zap_code(start, end, it);
        }
    }

    pub unsafe fn trace_mark_for_deoptimization(&self, isolate: Ptr<Isolate>, reason: LazyDeoptimizeReason) {
        Deoptimizer::trace_mark_for_deoptimization(isolate, Tagged::from_ptr(self.p()), reason);
    }
}
