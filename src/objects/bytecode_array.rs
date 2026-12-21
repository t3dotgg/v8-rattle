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
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, ReleaseStoreTag, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, object_pointer_align,
};
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, trusted_cast, try_cast_tagged_union};
use crate::src::objects::fixed_array::TrustedFixedArray;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::heap_object::{AllocationWitness, is_byte_array, is_trusted_byte_array};
use crate::src::objects::objects::{CastTraitsTrustedByteArray, CastTraitsTrustedFixedArray, Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::Union;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_tag::BYTECODE_ARRAY_TRUSTED_POINTER_TAG;
use crate::src::utils::memcopy::copy_bytes;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::kJSArgcReceiverSlots, src::copies::base::macros::is_aligned_i32_i32};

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

rt::derives!(BytecodeArray, base: ExposedTrustedObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFlags {
    pub base: BitFieldGroup<CoverageFlags, u32>,
}

rt::derives!(CoverageFlags, base: BitFieldGroup<CoverageFlags, u32>);

impl CoverageFlags {
    #[inline]
    pub unsafe fn coverage_enabled(self) -> bool {
        self.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_coverage_enabled(self, value: bool) -> Self {
        self.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn block_coverage_enabled(self) -> bool {
        self.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_block_coverage_enabled(self, value: bool) -> Self {
        self.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl BytecodeArray {
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::HEADER_SIZE.wrapping_add(length)) }

    /// Maximal memory consumption for a single BytecodeArray.
    pub const MAX_SIZE: i32 = 512 * MB;

    #[inline]
    pub unsafe fn bytes_mut(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn bytes(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }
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

rt::derives!(BytecodeWrapper, base: Struct);

impl BytecodeArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// The length of this bytecode array, in bytes.
    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length.load_smi().value() }

    #[inline]
    pub unsafe fn length_with_tag(&self, tag: AcquireLoadTag) -> i32 { self.length.acquire_load_smi().value() }

    #[inline]
    pub unsafe fn set_length(&self, value: i32) { self.length.store_no_write_barrier(Smi::from_int(value)); }

    /// The handler table contains offsets of exception handlers.
    #[inline]
    // DCHECK(has_handler_table());
    pub unsafe fn handler_table(&self) -> Tagged<TrustedByteArray> { self.handler_table.load() }

    /// The handler table contains offsets of exception handlers.
    #[inline]
    pub unsafe fn set_handler_table(&self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        self.handler_table.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    // DCHECK(has_constant_pool());
    pub unsafe fn constant_pool(&self) -> Tagged<TrustedFixedArray> { self.constant_pool.load() }

    #[inline]
    pub unsafe fn set_constant_pool(&self, value: Tagged<TrustedFixedArray>, mode: WriteBarrierMode) {
        self.constant_pool.store(self.base.base.base.p(), value, mode);
    }

    /// The BytecodeWrapper for this BytecodeArray. When the sandbox is enabled,
    /// the BytecodeArray lives in trusted space outside of the sandbox, but the
    /// wrapper object lives inside the main heap and therefore inside the
    /// sandbox. As such, the wrapper object can be used in cases where a
    /// BytecodeArray needs to be referenced alongside other tagged pointer
    /// references (so for example inside a FixedArray).
    #[inline]
    pub unsafe fn wrapper(&self) -> Tagged<BytecodeWrapper> { self.wrapper.load() }

    #[inline]
    pub unsafe fn set_wrapper(&self, value: Tagged<BytecodeWrapper>, mode: WriteBarrierMode) {
        self.wrapper.store(self.base.base.base.p(), value, mode);
    }

    /// Source position table. Can contain:
    /// * A Smi encoding the UnoptimizedCompileFlags coverage state (initial value
    /// before source positions are collected, or if an error occurred while
    /// explicitly collecting source positions for pre-existing bytecode).
    /// * empty_trusted_byte_array (for bytecode generated for functions that will
    /// never have source positions, e.g. native functions).
    /// * TrustedByteArray (if source positions were collected for the bytecode)
    #[inline]
    // DCHECK(has_source_position_table(ACQUIRE_LOAD));
    pub unsafe fn source_position_table_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> Tagged<TrustedByteArray> {
        trusted_cast::<TrustedByteArray, Union<Smi, TrustedByteArray>, _, _>(
            self.source_position_table.acquire_load::<TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>>(),
        )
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
        &self,
        value: Tagged<TrustedByteArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.source_position_table.release_store(
            self.base.base.base.p(),
            TaggedUnion::<Union<Smi, TrustedByteArray>, TaggedObject>::from_tagged(value),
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
    pub unsafe fn has_source_position_table_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> bool {
        is_trusted_byte_array(self.raw_source_position_table(ACQUIRE_LOAD).base)
    }

    /// Source position table. Can contain:
    /// * A Smi encoding the UnoptimizedCompileFlags coverage state (initial value
    /// before source positions are collected, or if an error occurred while
    /// explicitly collecting source positions for pre-existing bytecode).
    /// * empty_trusted_byte_array (for bytecode generated for functions that will
    /// never have source positions, e.g. native functions).
    /// * TrustedByteArray (if source positions were collected for the bytecode)
    #[inline]
    pub unsafe fn clear_source_position_table(&self, p1: ReleaseStoreTag) {
        self.source_position_table
            .release_store_no_write_barrier(
                TaggedUnion::<Union<Smi, TrustedByteArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
            );
    }

    #[inline]
    pub unsafe fn set_source_positions_coverage_flags(&self, coverage_enabled: bool, block_coverage_enabled: bool) {
        rt::dcheck!(!self.has_source_position_table_with_acquire_load_tag(ACQUIRE_LOAD));
        let flags = CoverageFlags::new()
            .with_coverage_enabled(coverage_enabled)
            .with_block_coverage_enabled(block_coverage_enabled);
        self.source_position_table.release_store_no_write_barrier(TaggedUnion::<
            Union<Smi, TrustedByteArray>,
            TaggedObject,
        >::from_tagged_smi(Smi::from31_bit_pattern(
            flags.value() as i32,
        )));
    }

    #[inline]
    pub unsafe fn coverage_enabled_for_source_positions(&self) -> bool {
        rt::dcheck!(!self.has_source_position_table_with_acquire_load_tag(ACQUIRE_LOAD));
        let flags = CoverageFlags::from_u32(Smi::to31_bit_pattern(self.raw_source_position_table(ACQUIRE_LOAD).base));
        flags.coverage_enabled()
    }

    #[inline]
    pub unsafe fn block_coverage_enabled_for_source_positions(&self) -> bool {
        rt::dcheck!(!self.has_source_position_table_with_acquire_load_tag(ACQUIRE_LOAD));
        let flags = CoverageFlags::from_u32(Smi::to31_bit_pattern(self.raw_source_position_table(ACQUIRE_LOAD).base));
        flags.block_coverage_enabled()
    }

    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(&self, index: i32) -> u8 { *self.bytes().cast::<u8>().offset(index as isize) }

    #[inline]
    pub unsafe fn set(&self, index: i32, value: u8) {
        rt::dcheck!(index >= 0 && index < self.length());
        *self.bytes_mut().cast::<u8>().offset(index as isize).m() = value;
    }

    #[inline]
    pub unsafe fn set_frame_size(&self, frame_size: i32) {
        rt::dcheck!(frame_size >= 0);
        rt::dcheck!(is_aligned_i32_i32(frame_size, SYSTEM_POINTER_SIZE));
        self.m().frame_size = frame_size;
    }

    #[inline]
    pub unsafe fn frame_size(&self) -> i32 { self.frame_size }

    /// Note: The register count is derived from frame_size.
    #[inline]
    pub unsafe fn register_count(&self) -> i32 { self.frame_size() / SYSTEM_POINTER_SIZE }

    /// Note: the parameter count includes the implicit 'this' receiver.
    #[inline]
    pub unsafe fn parameter_count(&self) -> u16 { self.parameter_size }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(&self) -> u16 { self.parameter_count().wrapping_sub(1) }

    #[inline]
    pub unsafe fn set_parameter_count(&self, number_of_parameters: u16) {
        rt::dcheck!(number_of_parameters as i32 >= kJSArgcReceiverSlots);
        self.m().parameter_size = number_of_parameters;
    }

    #[inline]
    pub unsafe fn max_arguments(&self) -> u16 { self.max_arguments }

    #[inline]
    pub unsafe fn set_max_arguments(&self, max_arguments: u16) { self.m().max_arguments = max_arguments; }

    #[inline]
    pub unsafe fn max_frame_size(&self) -> i32 {
        self.frame_size().wrapping_add((self.max_arguments() as i32) << SYSTEM_POINTER_SIZE_LOG2)
    }

    #[inline]
    pub unsafe fn incoming_new_target_or_generator_register(&self) -> Register {
        let register_operand = self.incoming_new_target_or_generator_register;
        if register_operand == 0 { Register::invalid_value() } else { Register::from_operand(register_operand) }
    }

    #[inline]
    pub unsafe fn set_incoming_new_target_or_generator_register(
        &self,
        incoming_new_target_or_generator_register: Register,
    ) {
        if !incoming_new_target_or_generator_register.is_valid() {
            self.m().incoming_new_target_or_generator_register = 0;
        } else {
            rt::dcheck!(incoming_new_target_or_generator_register.index() < self.register_count());
            rt::dcheck!(0 != incoming_new_target_or_generator_register.to_operand());
            self.m().incoming_new_target_or_generator_register = incoming_new_target_or_generator_register.to_operand();
        }
    }

    /// Clear uninitialized padding space. This ensures that the snapshot content
    /// is deterministic.
    #[inline]
    pub unsafe fn clear_padding(&self) {
        let data_size = Self::HEADER_SIZE.wrapping_add(self.length());
        rt::memset(
            Ptr::new(self.address().wrapping_add(data_size as usize) as *mut rt::c_void),
            0i32,
            Self::size_for(self.length()).wrapping_sub(data_size) as usize,
        );
    }

    #[inline]
    pub unsafe fn get_first_bytecode_address(&self) -> usize { self.bytes_mut().cast::<u8>().raw() as usize }

    #[inline]
    pub unsafe fn has_source_position_table(&self) -> bool {
        self.has_source_position_table_with_acquire_load_tag(ACQUIRE_LOAD)
    }

    /// If source positions have not been collected or an exception has been thrown
    /// this will return the empty_trusted_byte_array.
    #[inline]
    pub unsafe fn source_position_table(&self) -> Tagged<TrustedByteArray> {
        // WARNING: This function may be called from a background thread, hence
        // changes to how it accesses the heap can easily lead to bugs.
        let maybe_table = self.raw_source_position_table(ACQUIRE_LOAD);
        let mut table = <Tagged<TrustedByteArray>>::new();
        if try_cast_tagged_union::<TrustedByteArray, _, _, _, CastTraitsTrustedByteArray, _>(maybe_table, table.p()) {
            return table;
        }
        // DCHECK(is_smi(maybe_table));
        Isolate::Current().heap_mut().empty_trusted_byte_array()
    }

    /// Raw accessors to access these fields during code cache deserialization.
    #[inline]
    pub unsafe fn raw_constant_pool(&self) -> TaggedUnion<Union<Smi, TrustedFixedArray>, TaggedObject> {
        let value = TaggedObject::from_tagged_impl(self.constant_pool.load().base.base);
        // This field might be 0 during deserialization.
        // DCHECK(value == Smi::zero() || is_trusted_fixed_array(value));
        trusted_cast::<Union<Smi, TrustedFixedArray>, Object, _, _>(value)
    }

    #[inline]
    pub unsafe fn raw_handler_table(&self) -> TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject> {
        let value = TaggedObject::from_tagged_impl(self.handler_table.load().base.base);
        // This field might be 0 during deserialization.
        // DCHECK(value == Smi::zero() || is_trusted_byte_array(value));
        trusted_cast::<Union<Smi, TrustedByteArray>, Object, _, _>(value)
    }

    /// This accessor can also be used when it's not guaranteed that a source
    /// position table exists, for example because it hasn't been collected. In
    /// that case, a Smi encoding the coverage flags will be returned.
    #[inline]
    pub unsafe fn raw_source_position_table(
        &self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject> {
        let value =
            self.source_position_table.acquire_load::<TaggedUnion<Union<Smi, TrustedByteArray>, TaggedObject>>();
        // This field holds a Smi (0 during deserialization, or encoded coverage flags
        // if source positions have not been collected) or a TrustedByteArray.
        // DCHECK(is_smi(value) || is_trusted_byte_array(value));
        value
    }

    #[inline]
    pub unsafe fn bytecode_array_size(&self) -> i32 { Self::size_for(self.length()) }

    /// Returns the size of bytecode and its metadata. This includes the size of
    /// bytecode, constant pool, source position table, and handler table.
    #[inline]
    pub unsafe fn size_including_metadata(&self) -> i32 {
        let mut size = self.bytecode_array_size();
        let maybe_constant_pool = self.raw_constant_pool();
        let mut array = <Tagged<TrustedFixedArray>>::new();
        if try_cast_tagged_union::<TrustedFixedArray, _, _, _, CastTraitsTrustedFixedArray, _>(
            maybe_constant_pool,
            array.p(),
        ) {
            size = size.wrapping_add(array.size());
        }
        let maybe_handler_table = self.raw_handler_table();
        let mut bytes = <Tagged<TrustedByteArray>>::new();
        if try_cast_tagged_union::<TrustedByteArray, _, _, _, CastTraitsTrustedByteArray, _>(
            maybe_handler_table,
            bytes.p(),
        ) {
            size = size.wrapping_add(bytes.allocated_size());
        }
        let maybe_table = self.raw_source_position_table(ACQUIRE_LOAD).base;
        if is_byte_array(maybe_table) {
            size = size.wrapping_add(cast::<ByteArray, Object, _, Tagged<ByteArray>>(maybe_table).allocated_size());
        }
        size
    }

    /// Mark this BytecodeArray as successfully verified. Must only be called by
    /// the BytecodeVerifier after successful verification.
    /// Under the hood, this will "publish" the BytecodeArray, making it
    /// accessible to the sandbox. As such, (only) after this step the
    /// BytecodeArray can be executed in the interpreter.
    #[inline]
    pub unsafe fn mark_verified(&self, isolate: IsolateForSandbox) {
        // Only once bytecode has been verified do we "publish" it, thereby making it
        // accessible from within the sandbox via the trusted pointer table.
        self.publish_isolate_for_sandbox(isolate);
        // Now we also register the BytecodeArray with its in-sandbox wrapper. It
        // would also be possible to this earlier, when allocating the BytecodeArray,
        // but then we're in a slightly inconsistent state as many routines don't
        // expect to see in-sandbox references to unpublished objects.
        self.wrapper().set_bytecode(Tagged::from_ptr(self.p()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

impl BytecodeWrapper {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().bytecode_wrapper_map());
        self.m().bytecode = TrustedPointerMember::<BytecodeArray>::new();
    }

    #[inline]
    pub unsafe fn bytecode(&self, isolate: IsolateForSandbox) -> Tagged<BytecodeArray> {
        self.bytecode.load_2::<{ BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>(isolate)
    }

    #[inline]
    pub unsafe fn set_bytecode(&self, value: Tagged<BytecodeArray>, mode: WriteBarrierMode) {
        self.bytecode.store::<_, { BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>(self.base.base.p(), value, mode);
    }
}

impl BytecodeArray {
    pub unsafe fn source_position(&self, offset: i32) -> i32 {
        let mut position: i32 = 0;
        if !self.has_source_position_table() {
            return position;
        }
        {
            rt::local!(
                it = SourcePositionTableIterator::construct(
                    self.source_position_table_with_acquire_load_tag(ACQUIRE_LOAD),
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

    pub unsafe fn source_statement_position(&self, offset: i32) -> i32 {
        let mut position: i32 = 0;
        if !self.has_source_position_table() {
            return position;
        }
        {
            rt::local!(
                it = SourcePositionTableIterator::construct(
                    self.source_position_table_with_acquire_load_tag(ACQUIRE_LOAD),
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

    pub unsafe fn print_json(&self, os: Ptr<ostream>) {
        let mut handle_storage = Tagged::from_ptr(self.p());
        let handle = Handle_2::<Self>::with_location(handle_storage.p().cast());
        rt::object!(iterator = BytecodeArrayIterator::construct(handle, 0));
        let mut first_data = true;
        print_str(os, c"{\"data\": [".p());
        while !iterator.done() {
            if !first_data {
                print_str(os, c", ".p());
            }
            first_data = false;
            print_str(
                print_str(os, c"{\"offset\":".p()).shl_i32(iterator.current_offset()),
                c", \"disassembly\":\"".p(),
            );
            rt::object!(disassembly_stream = stringstream::construct());
            iterator.print_current_bytecode_to(
                disassembly_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            );
            if Bytecodes::is_jump(iterator.current_bytecode()) {
                print_str(
                    print_str(disassembly_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" (".p())
                        .shl_i32(iterator.get_jump_target_offset()),
                    c")".p(),
                );
            }
            if Bytecodes::is_switch(iterator.current_bytecode()) {
                print_str(disassembly_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" {".p());
                let mut first_entry = true;
                {
                    let range = iterator.get_jump_table_target_offsets();
                    let begin = range.begin();
                    let end = range.end();
                    while begin.ne(end.p()) {
                        let entry = begin.deref();
                        if !first_entry {
                            print_str(
                                disassembly_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c", ".p(),
                            );
                        }
                        first_entry = false;
                        disassembly_stream
                            .cast::<u8>()
                            .add(offset_of!(stringstream, vptr_16))
                            .cast::<ostream>()
                            .shl_i32(entry.target_offset);
                        begin.inc();
                    }
                }
                print_str(disassembly_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"}".p());
            }
            {
                rt::object!(string, t = disassembly_stream.str());
                rt::scoped!(JSONEscaped, t_2 = JSONEscaped::from_string(t));
                print_str(print_json_escaped(os, t_2.p()), c"\"}".p());
            }
            iterator.advance();
        }
        print_str(os, c"]".p());
        let constant_pool_length = *Ptr::to(&mut self.constant_pool().ulength()).value_move();
        if constant_pool_length > 0 {
            print_str(os, c", \"constantPool\": [".p());
            for i in 0..constant_pool_length {
                let object = self.constant_pool().get(i);
                if i > 0 {
                    print_str(os, c", ".p());
                }
                print_str(
                    print_json_escaped(
                        print_str(os, c"\"".p()),
                        Ptr::to(&mut rt::scoped(JSONEscaped::from_object(object.p())).0),
                    ),
                    c"\"".p(),
                );
            }
            print_str(os, c"]".p());
        }
        print_str(os, c"}".p());
    }

    pub unsafe fn disassemble(&self, os: Ptr<ostream>) {
        // Storage for backing the handle passed to the iterator. This handle won't be
        // updated by the gc, but that's ok because we've disallowed GCs anyway.
        let mut handle_storage = Tagged::from_ptr(self.p());
        let handle = Handle_2::<Self>::with_location(handle_storage.p().cast());
        Self::disassemble_bytecode_array(handle, os);
    }

    pub unsafe fn disassemble_bytecode_array(handle: Handle_2<Self>, os: Ptr<ostream>) {
        print_str(print_str(os, c"Parameter count ".p()).shl_u16(handle.parameter_count()), c"\n".p());
        print_str(print_str(os, c"Register count ".p()).shl_i32(handle.register_count()), c"\n".p());
        print_str(print_str(os, c"Frame size ".p()).shl_i32(handle.frame_size()), c"\n".p());
        let base_address = handle.get_first_bytecode_address();
        rt::local!(
            source_positions = SourcePositionTableIterator::construct(
                handle.source_position_table(),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        rt::object!(iterator = BytecodeArrayIterator::construct(handle, 0));
        while !iterator.done() {
            if !source_positions.done() && iterator.current_offset() == source_positions.code_offset() {
                print___iom_t6(os, setw(5)).shl_i32(source_positions.source_position().script_offset());
                if source_positions.is_breakable() {
                    print_str(
                        os,
                        (if source_positions.is_statement() {
                            Ptr::new(rt::literal(b" S> \0"))
                        } else {
                            Ptr::new(rt::literal(b" E> \0"))
                        })
                        .cast(),
                    );
                } else {
                    print_str(
                        os,
                        (if source_positions.is_statement() {
                            Ptr::new(rt::literal(b" s> \0"))
                        } else {
                            Ptr::new(rt::literal(b" e> \0"))
                        })
                        .cast(),
                    );
                }
                source_positions.advance();
            } else {
                print_str(os, c"         ".p());
            }
            print_str(
                print___iom_t6(
                    print_str(
                        os.shl_void(Ptr::new(
                            base_address.wrapping_add(iterator.current_offset() as usize) as *mut rt::c_void
                        )),
                        c" @ ".p(),
                    ),
                    setw(4),
                )
                .shl_i32(iterator.current_offset()),
                c" : ".p(),
            );
            iterator.print_current_bytecode_to(os);
            if Bytecodes::is_jump(iterator.current_bytecode()) {
                let jump_target = base_address.wrapping_add(iterator.get_jump_target_offset() as usize);
                print_str(
                    print_str(print_str(os, c" (".p()).shl_void(Ptr::new(jump_target as *mut rt::c_void)), c" @ ".p())
                        .shl_i32(iterator.get_jump_target_offset()),
                    c")".p(),
                );
            }
            if Bytecodes::is_switch(iterator.current_bytecode()) {
                print_str(os, c" {".p());
                let mut first_entry = true;
                let range = iterator.get_jump_table_target_offsets();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end.p()) {
                    let entry = begin.deref();
                    if first_entry {
                        first_entry = false;
                    } else {
                        print_str(os, c",".p());
                    }
                    print_str(print_str(os, c" ".p()).shl_i32(entry.case_value), c": @".p())
                        .shl_i32(entry.target_offset);
                    begin.inc();
                }
                print_str(os, c" }".p());
            }
            os.shl(Some(endl_plain));
            iterator.advance();
        }
        print_str(
            print_str(os, c"Constant pool (size = ".p())
                .shl_u32(*Ptr::to(&mut handle.constant_pool().ulength()).value_move()),
            c")\n".p(),
        );
        print_str(
            print_str(os, c"Handler Table (size = ".p())
                .shl_u32(*Ptr::to(&mut handle.handler_table().ulength()).value_move()),
            c")\n".p(),
        );
        let source_position_table = handle.source_position_table();
        print_str(
            print_str(os, c"Source Position Table (size = ".p())
                .shl_u32(*Ptr::to(&mut source_position_table.ulength()).value_move()),
            c")\n".p(),
        );
    }

    pub unsafe fn copy_bytecodes_to(&self, to: Tagged<Self>) {
        // DCHECK_EQ(length(), to->length());
        copy_bytes::<u8>(
            Ptr::new(to.get_first_bytecode_address() as *mut u8),
            Ptr::new(self.get_first_bytecode_address() as *mut u8),
            self.length() as usize,
        );
    }
}
