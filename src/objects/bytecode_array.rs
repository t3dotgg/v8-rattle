// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bytecode-array-inl.h, src/objects/bytecode-array.cc, src/objects/bytecode-array.h

use crate::include::v8_internal::MB;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use crate::src::base::string_format::{JSONEscaped, print_json_escaped};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, ReleaseStoreTag, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, object_pointer_align,
};
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory_base::Construct;
use crate::src::heap::heap::Heap;
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsetsIterator,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, trusted_cast, try_cast_tagged_union};
use crate::src::objects::fixed_array::{TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_byte_array, is_trusted_byte_array};
use crate::src::objects::objects::{CastTraitsTrustedByteArray, CastTraitsTrustedFixedArray, Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::Union;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_tag::BYTECODE_ARRAY_TRUSTED_POINTER_TAG;
use crate::src::utils::memcopy::copy_bytes;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArray {
    pub base: ExposedTrustedObject,
    pub length: TaggedMember<Smi>,
    pub wrapper: TaggedMember<BytecodeWrapper>,
    pub source_position_table: TaggedMember<Union<Smi, TrustedByteArray>, TrustedSpaceCompressionScheme>,
    pub handler_table: TaggedMember<TrustedByteArray, TrustedSpaceCompressionScheme>,
    pub constant_pool: TaggedMember<TrustedFixedArray, TrustedSpaceCompressionScheme>,
    pub frame_size: i32,
    pub parameter_size: u16,
    pub max_arguments: u16,
    pub incoming_new_target_or_generator_register: i32,
    pub flexible_array_member_data: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFlags {
    pub base: BitFieldGroup<CoverageFlags, u32>,
}

impl CoverageFlags {
    #[inline]
    pub unsafe fn coverage_enabled(self) -> bool {
        self.base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_coverage_enabled(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn block_coverage_enabled(self) -> bool {
        self.base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_block_coverage_enabled(self, value: bool) -> Self {
        self.base.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl BytecodeArray {
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::HEADER_SIZE.wrapping_add(length)) }

    /// Maximal memory consumption for a single BytecodeArray.
    pub const MAX_SIZE: i32 = 512 * MB;

    #[inline]
    pub unsafe fn bytes(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data }

    #[inline]
    pub unsafe fn bytes_mut(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data }
}

rt::forward!(CoverageFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl BytecodeArray {
    pub const HEADER_SIZE: i32 = offset_of!(Self, flexible_array_member_data) as i32;

    pub const MAX_LENGTH: i32 = Self::MAX_SIZE - Self::HEADER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWrapper {
    pub base: Struct,
    pub bytecode: TrustedPointerMember<BytecodeArray>,
}

impl BytecodeArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// The length of this bytecode array, in bytes.
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length.load_smi().value() }

    #[inline]
    pub unsafe fn length_with_tag(this: *const Self, tag: AcquireLoadTag) -> i32 {
        <TaggedMember<Smi>>::acquire_load_smi(&raw const (*this).length).value()
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(&raw mut (*this).length, Smi::from_int(value));
    }

    /// The handler table contains offsets of exception handlers.
    #[inline]
    pub unsafe fn handler_table(this: *const Self) -> Tagged<TrustedByteArray> { (*this).handler_table.load() }

    /// The handler table contains offsets of exception handlers.
    #[inline]
    pub unsafe fn set_handler_table(this: *mut Self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        TaggedMember::<TrustedByteArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).handler_table,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn constant_pool(this: *const Self) -> Tagged<TrustedFixedArray> { (*this).constant_pool.load() }

    #[inline]
    pub unsafe fn set_constant_pool(this: *mut Self, value: Tagged<TrustedFixedArray>, mode: WriteBarrierMode) {
        TaggedMember::<TrustedFixedArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).constant_pool,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    /// The BytecodeWrapper for this BytecodeArray. When the sandbox is enabled,
    /// the BytecodeArray lives in trusted space outside of the sandbox, but the
    /// wrapper object lives inside the main heap and therefore inside the
    /// sandbox. As such, the wrapper object can be used in cases where a
    /// BytecodeArray needs to be referenced alongside other tagged pointer
    /// references (so for example inside a FixedArray).
    #[inline]
    pub unsafe fn wrapper(this: *const Self) -> Tagged<BytecodeWrapper> { (*this).wrapper.load() }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, value: Tagged<BytecodeWrapper>, mode: WriteBarrierMode) {
        <TaggedMember<BytecodeWrapper>>::store(&raw mut (*this).wrapper, &raw mut (*this).base.base.base, value, mode);
    }

    /// Source position table. Can contain:
    /// * A Smi encoding the UnoptimizedCompileFlags coverage state (initial value
    /// before source positions are collected, or if an error occurred while
    /// explicitly collecting source positions for pre-existing bytecode).
    /// * empty_trusted_byte_array (for bytecode generated for functions that will
    /// never have source positions, e.g. native functions).
    /// * TrustedByteArray (if source positions were collected for the bytecode)
    #[inline]
    pub unsafe fn source_position_table_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged<TrustedByteArray> {
        trusted_cast::<
            TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>,
            Tagged<TrustedByteArray>,
            TrustedByteArray,
            Union<Smi, TrustedByteArray>,
        >(TaggedMember::<Union<Smi, TrustedByteArray>, TrustedSpaceCompressionScheme>::acquire_load::<
            TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>,
        >(&raw const (*this).source_position_table))
    }

    /// Source position table. Can contain:
    /// * A Smi encoding the UnoptimizedCompileFlags coverage state (initial value
    /// before source positions are collected, or if an error occurred while
    /// explicitly collecting source positions for pre-existing bytecode).
    /// * empty_trusted_byte_array (for bytecode generated for functions that will
    /// never have source positions, e.g. native functions).
    /// * TrustedByteArray (if source positions were collected for the bytecode)
    #[inline]
    pub unsafe fn set_source_position_table(
        this: *mut Self,
        value: Tagged<TrustedByteArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::<Union<Smi, TrustedByteArray>, TrustedSpaceCompressionScheme>::release_store::<
            TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>,
        >(
            &raw mut (*this).source_position_table,
            &raw mut (*this).base.base.base,
            TaggedUnion::<Union<Smi, TrustedByteArray>, TaggedObject>::from_tagged::<TrustedByteArray>(value),
            mode,
        );
    }

    /// Source position table. Can contain:
    /// * A Smi encoding the UnoptimizedCompileFlags coverage state (initial value
    /// before source positions are collected, or if an error occurred while
    /// explicitly collecting source positions for pre-existing bytecode).
    /// * empty_trusted_byte_array (for bytecode generated for functions that will
    /// never have source positions, e.g. native functions).
    /// * TrustedByteArray (if source positions were collected for the bytecode)
    #[inline]
    pub unsafe fn has_source_position_table_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> bool {
        is_trusted_byte_array(Self::raw_source_position_table(this, ACQUIRE_LOAD).base)
    }

    /// Source position table. Can contain:
    /// * A Smi encoding the UnoptimizedCompileFlags coverage state (initial value
    /// before source positions are collected, or if an error occurred while
    /// explicitly collecting source positions for pre-existing bytecode).
    /// * empty_trusted_byte_array (for bytecode generated for functions that will
    /// never have source positions, e.g. native functions).
    /// * TrustedByteArray (if source positions were collected for the bytecode)
    #[inline]
    pub unsafe fn clear_source_position_table(this: *mut Self, p1: ReleaseStoreTag) {
        TaggedMember::<Union<Smi, TrustedByteArray>, TrustedSpaceCompressionScheme>::release_store_no_write_barrier(
            &raw mut (*this).source_position_table,
            TaggedUnion::<Union<Smi, TrustedByteArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
        );
    }

    #[inline]
    pub unsafe fn set_source_positions_coverage_flags(
        this: *mut Self,
        coverage_enabled: bool,
        block_coverage_enabled: bool,
    ) {
        let flags = CoverageFlags::new()
            .with_coverage_enabled(coverage_enabled)
            .with_block_coverage_enabled(block_coverage_enabled);
        TaggedMember::<Union<Smi, TrustedByteArray>, TrustedSpaceCompressionScheme>::release_store_no_write_barrier(
            &raw mut (*this).source_position_table,
            TaggedUnion::<Union<Smi, TrustedByteArray>, TaggedObject>::from_tagged_smi(Smi::from31_bit_pattern(
                flags.base.value() as i32,
            )),
        );
    }

    #[inline]
    pub unsafe fn coverage_enabled_for_source_positions(this: *const Self) -> bool {
        let flags =
            CoverageFlags::from_u32(Smi::to31_bit_pattern(Self::raw_source_position_table(this, ACQUIRE_LOAD).base));
        flags.coverage_enabled()
    }

    #[inline]
    pub unsafe fn block_coverage_enabled_for_source_positions(this: *const Self) -> bool {
        let flags =
            CoverageFlags::from_u32(Smi::to31_bit_pattern(Self::raw_source_position_table(this, ACQUIRE_LOAD).base));
        flags.block_coverage_enabled()
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> u8 { *(Self::bytes(this) as *const u8).offset(index as isize) }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: u8) {
        *(Self::bytes_mut(this) as *mut u8).offset(index as isize) = value;
    }

    #[inline]
    pub unsafe fn set_frame_size(this: *mut Self, frame_size: i32) { (*this).frame_size = frame_size; }

    #[inline]
    pub unsafe fn frame_size(this: *const Self) -> i32 { (*this).frame_size }

    /// Note: The register count is derived from frame_size.
    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 { Self::frame_size(this) / SYSTEM_POINTER_SIZE }

    /// Note: the parameter count includes the implicit 'this' receiver.
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_size }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        Self::parameter_count(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, number_of_parameters: u16) {
        (*this).parameter_size = number_of_parameters;
    }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments }

    #[inline]
    pub unsafe fn set_max_arguments(this: *mut Self, max_arguments: u16) { (*this).max_arguments = max_arguments; }

    #[inline]
    pub unsafe fn max_frame_size(this: *const Self) -> i32 {
        Self::frame_size(this).wrapping_add((Self::max_arguments(this) as i32) << SYSTEM_POINTER_SIZE_LOG2)
    }

    #[inline]
    pub unsafe fn incoming_new_target_or_generator_register(this: *const Self) -> Register {
        let register_operand = (*this).incoming_new_target_or_generator_register;
        if register_operand == 0 { Register::invalid_value() } else { Register::from_operand(register_operand) }
    }

    #[inline]
    pub unsafe fn set_incoming_new_target_or_generator_register(
        this: *mut Self,
        incoming_new_target_or_generator_register: Register,
    ) {
        if !incoming_new_target_or_generator_register.is_valid() {
            (*this).incoming_new_target_or_generator_register = 0;
        } else {
            (*this).incoming_new_target_or_generator_register = incoming_new_target_or_generator_register.to_operand();
        }
    }

    /// Clear uninitialized padding space. This ensures that the snapshot content
    /// is deterministic.
    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        let data_size = Self::HEADER_SIZE.wrapping_add(Self::length(this));
        rt::memset(
            HeapObject::address(&raw const (*this).base.base.base).wrapping_add(data_size as usize) as *mut rt::c_void,
            0i32,
            Self::size_for(Self::length(this)).wrapping_sub(data_size) as usize,
        );
    }

    #[inline]
    pub unsafe fn get_first_bytecode_address(this: *mut Self) -> usize { Self::bytes_mut(this) as *mut u8 as usize }

    #[inline]
    pub unsafe fn has_source_position_table(this: *const Self) -> bool {
        Self::has_source_position_table_with_acquire_load_tag(this, ACQUIRE_LOAD)
    }

    /// If source positions have not been collected or an exception has been thrown
    /// this will return the empty_trusted_byte_array.
    #[inline]
    pub unsafe fn source_position_table(this: *const Self) -> Tagged<TrustedByteArray> {
        // WARNING: This function may be called from a background thread, hence
        // changes to how it accesses the heap can easily lead to bugs.
        let maybe_table = Self::raw_source_position_table(this, ACQUIRE_LOAD);
        let mut table = <Tagged<TrustedByteArray>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedByteArray>,
            TaggedObject,
            Tagged<TrustedByteArray>,
            TrustedByteArray,
            CastTraitsTrustedByteArray,
            (),
        >(maybe_table, &raw mut table)
        {
            return table;
        }
        Heap::empty_trusted_byte_array(Isolate::heap_mut(Isolate::Current()))
    }

    /// Raw accessors to access these fields during code cache deserialization.
    #[inline]
    pub unsafe fn raw_constant_pool(this: *const Self) -> TaggedUnion<Union<Smi, TrustedFixedArray>, TaggedObject> {
        let value = TaggedObject::from_tagged_impl((*this).constant_pool.load().base.base);
        // This field might be 0 during deserialization.
        trusted_cast::<
            TaggedObject,
            TaggedUnion<Union<Smi, TrustedFixedArray>, TaggedObject>,
            Union<Smi, TrustedFixedArray>,
            Object,
        >(value)
    }

    #[inline]
    pub unsafe fn raw_handler_table(this: *const Self) -> TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject> {
        let value = TaggedObject::from_tagged_impl((*this).handler_table.load().base.base);
        // This field might be 0 during deserialization.
        trusted_cast::<
            TaggedObject,
            TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>,
            Union<Smi, TrustedByteArray>,
            Object,
        >(value)
    }

    /// This accessor can also be used when it's not guaranteed that a source
    /// position table exists, for example because it hasn't been collected. In
    /// that case, a Smi encoding the coverage flags will be returned.
    #[inline]
    pub unsafe fn raw_source_position_table(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject> {
        let value = TaggedMember::<Union<Smi, TrustedByteArray>, TrustedSpaceCompressionScheme>::acquire_load::<
            TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>,
        >(&raw const (*this).source_position_table);
        // This field holds a Smi (0 during deserialization, or encoded coverage flags
        // if source positions have not been collected) or a TrustedByteArray.
        value
    }

    #[inline]
    pub unsafe fn bytecode_array_size(this: *const Self) -> i32 { Self::size_for(Self::length(this)) }

    /// Returns the size of bytecode and its metadata. This includes the size of
    /// bytecode, constant pool, source position table, and handler table.
    #[inline]
    pub unsafe fn size_including_metadata(this: *const Self) -> i32 {
        let mut size = Self::bytecode_array_size(this);
        let maybe_constant_pool = Self::raw_constant_pool(this);
        let mut array = <Tagged<TrustedFixedArray>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedFixedArray>,
            TaggedObject,
            Tagged<TrustedFixedArray>,
            TrustedFixedArray,
            CastTraitsTrustedFixedArray,
            (),
        >(maybe_constant_pool, &raw mut array)
        {
            size = size.wrapping_add(HeapObject::size(array.arrow() as *const HeapObject));
        }
        let maybe_handler_table = Self::raw_handler_table(this);
        let mut bytes = <Tagged<TrustedByteArray>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedByteArray>,
            TaggedObject,
            Tagged<TrustedByteArray>,
            TrustedByteArray,
            CastTraitsTrustedByteArray,
            (),
        >(maybe_handler_table, &raw mut bytes)
        {
            size =
                size.wrapping_add(PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::allocated_size(
                    bytes.arrow() as *const PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
                ));
        }
        let maybe_table = Self::raw_source_position_table(this, ACQUIRE_LOAD).base;
        if is_byte_array(maybe_table) {
            size = size.wrapping_add(<PrimitiveArrayBase<ByteArray, u8>>::allocated_size(
                cast::<TaggedObject, Tagged<ByteArray>, ByteArray, Object>(maybe_table).arrow()
                    as *const PrimitiveArrayBase<ByteArray, u8>,
            ));
        }
        size
    }

    /// Mark this BytecodeArray as successfully verified. Must only be called by
    /// the BytecodeVerifier after successful verification.
    /// Under the hood, this will "publish" the BytecodeArray, making it
    /// accessible to the sandbox. As such, (only) after this step the
    /// BytecodeArray can be executed in the interpreter.
    #[inline]
    pub unsafe fn mark_verified(this: *mut Self, isolate: IsolateForSandbox) {
        // Only once bytecode has been verified do we "publish" it, thereby making it
        // accessible from within the sandbox via the trusted pointer table.
        ExposedTrustedObject::publish_isolate_for_sandbox(this as *mut ExposedTrustedObject, isolate);
        // Now we also register the BytecodeArray with its in-sandbox wrapper. It
        // would also be possible to this earlier, when allocating the BytecodeArray,
        // but then we're in a slightly inconsistent state as many routines don't
        // expect to see in-sandbox references to unpublished objects.
        BytecodeWrapper::set_bytecode(
            Self::wrapper(this).arrow(),
            <Tagged<Self>>::from_ptr(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl BytecodeWrapper {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).bytecode_wrapper_map());
        (*this).bytecode = TrustedPointerMember::<BytecodeArray>::new();
    }
}

rt::forward!(BytecodeWrapper as Construct: construct(this: *mut Self, witness: *const AllocationWitness) = Self::construct);

impl BytecodeWrapper {
    #[inline]
    pub unsafe fn bytecode(this: *const Self, isolate: IsolateForSandbox) -> Tagged<BytecodeArray> {
        TrustedPointerMember::<BytecodeArray>::load::<{ BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>(
            &raw const (*this).bytecode,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_bytecode(this: *mut Self, value: Tagged<BytecodeArray>, mode: WriteBarrierMode) {
        TrustedPointerMember::<BytecodeArray>::store::<Tagged<BytecodeArray>, { BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>(
            &raw mut (*this).bytecode,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl BytecodeArray {
    pub unsafe fn source_position(this: *const Self, offset: i32) -> i32 {
        let mut position: i32 = 0;
        if !Self::has_source_position_table(this) {
            return position;
        }
        {
            rt::local!(
                it = SourcePositionTableIterator::construct(
                    Self::source_position_table_with_acquire_load_tag(this, ACQUIRE_LOAD),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::DontSkipFunctionEntry
                )
            );
            while !SourcePositionTableIterator::done(it) && SourcePositionTableIterator::code_offset(it) <= offset {
                position = SourcePositionTableIterator::source_position(it).script_offset();
                SourcePositionTableIterator::advance(it);
            }
        }
        position
    }

    pub unsafe fn source_statement_position(this: *const Self, offset: i32) -> i32 {
        let mut position: i32 = 0;
        if !Self::has_source_position_table(this) {
            return position;
        }
        {
            rt::local!(
                it = SourcePositionTableIterator::construct(
                    Self::source_position_table_with_acquire_load_tag(this, ACQUIRE_LOAD),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !SourcePositionTableIterator::done(it) && SourcePositionTableIterator::code_offset(it) <= offset {
                if SourcePositionTableIterator::is_statement(it) {
                    position = SourcePositionTableIterator::source_position(it).script_offset();
                }
                SourcePositionTableIterator::advance(it);
            }
        }
        position
    }

    pub unsafe fn print_json(this: *mut Self, os: *mut ostream) {
        let mut handle_storage = <Tagged<Self>>::from_ptr(this);
        let handle = Handle::<Self>::with_location(&raw mut handle_storage as *mut usize);
        rt::object!(iterator = BytecodeArrayIterator::construct(handle, 0));
        let mut first_data = true;
        print_str(os, c"{\"data\": [".as_ptr());
        while !BytecodeArrayIterator::done(iterator) {
            if !first_data {
                print_str(os, c", ".as_ptr());
            }
            first_data = false;
            print_str(
                ostream::shl_i32(
                    print_str(os, c"{\"offset\":".as_ptr()),
                    BytecodeArrayIterator::current_offset(iterator),
                ),
                c", \"disassembly\":\"".as_ptr(),
            );
            rt::object!(disassembly_stream = stringstream::construct());
            BytecodeArrayIterator::print_current_bytecode_to(
                iterator,
                (disassembly_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            if Bytecodes::is_jump(BytecodeArrayIterator::current_bytecode(iterator)) {
                print_str(
                    ostream::shl_i32(
                        print_str(
                            (disassembly_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" (".as_ptr(),
                        ),
                        BytecodeArrayIterator::get_jump_target_offset(iterator),
                    ),
                    c")".as_ptr(),
                );
            }
            if Bytecodes::is_switch(BytecodeArrayIterator::current_bytecode(iterator)) {
                print_str(
                    (disassembly_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c" {".as_ptr(),
                );
                let mut first_entry = true;
                {
                    let range = BytecodeArrayIterator::get_jump_table_target_offsets(iterator);
                    let mut begin = JumpTableTargetOffsets::begin(&raw const range);
                    let end = JumpTableTargetOffsets::end(&raw const range);
                    while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
                        let entry = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
                        if !first_entry {
                            print_str(
                                (disassembly_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                c", ".as_ptr(),
                            );
                        }
                        first_entry = false;
                        ostream::shl_i32(
                            (disassembly_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            entry.target_offset,
                        );
                        JumpTableTargetOffsetsIterator::inc(&raw mut begin);
                    }
                }
                print_str(
                    (disassembly_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"}".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, JSONEscaped);
                stringstream::str(t.p(), disassembly_stream);
                *t_2.p() = JSONEscaped::from_string(t.live());
                print_str(print_json_escaped(os, t_2.live()), c"\"}".as_ptr());
            }
            BytecodeArrayIterator::advance(iterator);
        }
        print_str(os, c"]".as_ptr());
        let constant_pool_length = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            Self::constant_pool(this).arrow() as *const TrustedFixedArrayBase,
        ));
        if constant_pool_length > 0 {
            print_str(os, c", \"constantPool\": [".as_ptr());
            for i in 0..constant_pool_length {
                let object = TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::get(
                    Self::constant_pool(this).arrow()
                        as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                    i,
                );
                if i > 0 {
                    print_str(os, c", ".as_ptr());
                }
                print_str(
                    print_json_escaped(
                        print_str(os, c"\"".as_ptr()),
                        &rt::scoped(JSONEscaped::from_object(&raw const object)).0,
                    ),
                    c"\"".as_ptr(),
                );
            }
            print_str(os, c"]".as_ptr());
        }
        print_str(os, c"}".as_ptr());
    }

    pub unsafe fn disassemble(this: *mut Self, os: *mut ostream) {
        // Storage for backing the handle passed to the iterator. This handle won't be
        // updated by the gc, but that's ok because we've disallowed GCs anyway.
        let mut handle_storage = <Tagged<Self>>::from_ptr(this);
        let handle = Handle::<Self>::with_location(&raw mut handle_storage as *mut usize);
        Self::disassemble_bytecode_array(handle, os);
    }

    pub unsafe fn disassemble_bytecode_array(handle: Handle<Self>, os: *mut ostream) {
        print_str(
            ostream::shl_u16(
                print_str(os, c"Parameter count ".as_ptr()),
                Self::parameter_count(handle.arrow().arrow()),
            ),
            c"\n".as_ptr(),
        );
        print_str(
            ostream::shl_i32(print_str(os, c"Register count ".as_ptr()), Self::register_count(handle.arrow().arrow())),
            c"\n".as_ptr(),
        );
        print_str(
            ostream::shl_i32(print_str(os, c"Frame size ".as_ptr()), Self::frame_size(handle.arrow().arrow())),
            c"\n".as_ptr(),
        );
        let base_address = Self::get_first_bytecode_address(handle.arrow().arrow());
        rt::local!(
            source_positions = SourcePositionTableIterator::construct(
                Self::source_position_table(handle.arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        rt::object!(iterator = BytecodeArrayIterator::construct(handle, 0));
        while !BytecodeArrayIterator::done(iterator) {
            if !SourcePositionTableIterator::done(source_positions)
                && BytecodeArrayIterator::current_offset(iterator)
                    == SourcePositionTableIterator::code_offset(source_positions)
            {
                ostream::shl_i32(
                    print___iom_t6(os, setw(5)),
                    SourcePositionTableIterator::source_position(source_positions).script_offset(),
                );
                if SourcePositionTableIterator::is_breakable(source_positions) {
                    print_str(
                        os,
                        if SourcePositionTableIterator::is_statement(source_positions) {
                            rt::literal(b" S> \0")
                        } else {
                            rt::literal(b" E> \0")
                        } as *const i8,
                    );
                } else {
                    print_str(
                        os,
                        if SourcePositionTableIterator::is_statement(source_positions) {
                            rt::literal(b" s> \0")
                        } else {
                            rt::literal(b" e> \0")
                        } as *const i8,
                    );
                }
                SourcePositionTableIterator::advance(source_positions);
            } else {
                print_str(os, c"         ".as_ptr());
            }
            print_str(
                ostream::shl_i32(
                    print___iom_t6(
                        print_str(
                            ostream::shl_void(
                                os,
                                base_address.wrapping_add(BytecodeArrayIterator::current_offset(iterator) as usize)
                                    as *const rt::c_void,
                            ),
                            c" @ ".as_ptr(),
                        ),
                        setw(4),
                    ),
                    BytecodeArrayIterator::current_offset(iterator),
                ),
                c" : ".as_ptr(),
            );
            BytecodeArrayIterator::print_current_bytecode_to(iterator, os);
            if Bytecodes::is_jump(BytecodeArrayIterator::current_bytecode(iterator)) {
                let jump_target =
                    base_address.wrapping_add(BytecodeArrayIterator::get_jump_target_offset(iterator) as usize);
                print_str(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_void(print_str(os, c" (".as_ptr()), jump_target as *mut rt::c_void),
                            c" @ ".as_ptr(),
                        ),
                        BytecodeArrayIterator::get_jump_target_offset(iterator),
                    ),
                    c")".as_ptr(),
                );
            }
            if Bytecodes::is_switch(BytecodeArrayIterator::current_bytecode(iterator)) {
                print_str(os, c" {".as_ptr());
                let mut first_entry = true;
                let range = BytecodeArrayIterator::get_jump_table_target_offsets(iterator);
                let mut begin = JumpTableTargetOffsets::begin(&raw const range);
                let end = JumpTableTargetOffsets::end(&raw const range);
                while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
                    let entry = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
                    if first_entry {
                        first_entry = false;
                    } else {
                        print_str(os, c",".as_ptr());
                    }
                    ostream::shl_i32(
                        print_str(ostream::shl_i32(print_str(os, c" ".as_ptr()), entry.case_value), c": @".as_ptr()),
                        entry.target_offset,
                    );
                    JumpTableTargetOffsetsIterator::inc(&raw mut begin);
                }
                print_str(os, c" }".as_ptr());
            }
            ostream::shl(os, Some(endl));
            BytecodeArrayIterator::advance(iterator);
        }
        print_str(
            ostream::shl_u32(
                print_str(os, c"Constant pool (size = ".as_ptr()),
                *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    Self::constant_pool(handle.arrow().arrow()).arrow() as *const TrustedFixedArrayBase,
                )),
            ),
            c")\n".as_ptr(),
        );
        print_str(
            ostream::shl_u32(
                print_str(os, c"Handler Table (size = ".as_ptr()),
                *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    Self::handler_table(handle.arrow().arrow()).arrow() as *const TrustedFixedArrayBase,
                )),
            ),
            c")\n".as_ptr(),
        );
        let source_position_table = Self::source_position_table(handle.arrow().arrow());
        print_str(
            ostream::shl_u32(
                print_str(os, c"Source Position Table (size = ".as_ptr()),
                *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    source_position_table.arrow() as *const TrustedFixedArrayBase
                )),
            ),
            c")\n".as_ptr(),
        );
    }

    pub unsafe fn copy_bytecodes_to(this: *mut Self, to: Tagged<Self>) {
        copy_bytes::<u8>(
            Self::get_first_bytecode_address(to.arrow()) as *mut u8,
            Self::get_first_bytecode_address(this) as *mut u8,
            Self::length(this) as usize,
        );
    }
}
