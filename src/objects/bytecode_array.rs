// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bytecode-array-inl.h, src/objects/bytecode-array.cc, src/objects/bytecode-array.h

use crate::include::v8_internal::MB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::string_format::{JSONEscaped, op_shl};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::globals::{
    AcquireLoadTag, ReleaseStoreTag, kAcquireLoad, kObjectAlignmentMask, kSystemPointerSize, kSystemPointerSizeLog2,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_BytecodeArray;
use crate::src::heap::heap::Heap;
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsets_iterator,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::objects::bit_field_group::BitFieldGroup_CoverageFlags_u32;
use crate::src::objects::casting::{
    Cast_ByteArray_Object_Tagged, TrustedCast_846c, TrustedCast_8f64, TrustedCast_TrustedByteArray_903f, TryCast_3535,
    TryCast_TrustedByteArray_721d,
};
use crate::src::objects::fixed_array::TaggedArrayBase_bb52;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    PrimitiveArrayBase_ByteArray_u8, PrimitiveArrayBase_TrustedByteArray_4388,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, IsByteArray, IsTrustedByteArray};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_BytecodeArray, Tagged_BytecodeWrapper, Tagged_Object, Tagged_TrustedByteArray, Tagged_TrustedFixedArray,
    Tagged_Union_Smi_TrustedByteArray, Tagged_Union_Smi_TrustedFixedArray,
};
use crate::src::objects::tagged_field::{
    TaggedMember_3362, TaggedMember_7b52, TaggedMember_BytecodeWrapper, TaggedMember_Smi,
    TaggedMember_TrustedByteArray_f465,
};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember_BytecodeArray_12_12;
use crate::src::utils::memcopy::CopyBytes_u8;

impl BytecodeArray {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_.load().value() }

    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> i32 {
        TaggedMember_Smi::Acquire_Load(&raw const (*this).length_).value()
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier(&raw mut (*this).length_, Smi::FromInt(value));
    }

    #[inline]
    pub unsafe fn handler_table(this: *const Self) -> Tagged_TrustedByteArray { (*this).handler_table_.load() }

    #[inline]
    pub unsafe fn set_handler_table(this: *mut Self, value: Tagged_TrustedByteArray, mode: WriteBarrierMode) {
        TaggedMember_TrustedByteArray_f465::store(
            &raw mut (*this).handler_table_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn constant_pool(this: *const Self) -> Tagged_TrustedFixedArray { (*this).constant_pool_.load() }

    #[inline]
    pub unsafe fn set_constant_pool(this: *mut Self, value: Tagged_TrustedFixedArray, mode: WriteBarrierMode) {
        TaggedMember_7b52::store(&raw mut (*this).constant_pool_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn wrapper(this: *const Self) -> Tagged_BytecodeWrapper { (*this).wrapper_.load() }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, value: Tagged_BytecodeWrapper, mode: WriteBarrierMode) {
        TaggedMember_BytecodeWrapper::store(&raw mut (*this).wrapper_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn source_position_table(this: *const Self, p1: AcquireLoadTag) -> Tagged_TrustedByteArray {
        TrustedCast_TrustedByteArray_903f(
            TaggedMember_3362::Acquire_Load(&raw const (*this).source_position_table_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_source_position_table(
        this: *mut Self,
        value: Tagged_TrustedByteArray,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_3362::Release_Store(
            &raw mut (*this).source_position_table_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_TrustedByteArray::new_TrustedByteArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_source_position_table(this: *const Self, p1: AcquireLoadTag) -> bool {
        IsTrustedByteArray(Self::raw_source_position_table(this, kAcquireLoad).base)
    }

    #[inline]
    pub unsafe fn clear_source_position_table(this: *mut Self, p1: ReleaseStoreTag) {
        TaggedMember_3362::Release_Store_no_write_barrier(
            &raw mut (*this).source_position_table_,
            Tagged_Union_Smi_TrustedByteArray::new_Smi(Smi::zero()),
        );
    }

    #[inline]
    pub unsafe fn set_source_positions_coverage_flags(
        this: *mut Self,
        coverage_enabled: bool,
        block_coverage_enabled: bool,
    ) {
        let flags: BytecodeArray_CoverageFlags = BytecodeArray_CoverageFlags::new()
            .with_coverage_enabled(coverage_enabled)
            .with_block_coverage_enabled(block_coverage_enabled);
        TaggedMember_3362::Release_Store_no_write_barrier(
            &raw mut (*this).source_position_table_,
            Tagged_Union_Smi_TrustedByteArray::new_Smi(Smi::From31BitPattern(flags.base.value() as i32)),
        );
    }

    #[inline]
    pub unsafe fn coverage_enabled_for_source_positions(this: *const Self) -> bool {
        let flags = BytecodeArray_CoverageFlags::new_u32(Smi::To31BitPattern(
            Self::raw_source_position_table(this, kAcquireLoad).base,
        ));
        flags.coverage_enabled()
    }

    #[inline]
    pub unsafe fn block_coverage_enabled_for_source_positions(this: *const Self) -> bool {
        let flags = BytecodeArray_CoverageFlags::new_u32(Smi::To31BitPattern(
            Self::raw_source_position_table(this, kAcquireLoad).base,
        ));
        flags.block_coverage_enabled()
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> u8 {
        *(Self::bytes_const(this) as *const u8).offset(index as isize)
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: u8) {
        *(Self::bytes(this) as *mut u8).offset(index as isize) = value;
    }

    #[inline]
    pub unsafe fn set_frame_size(this: *mut Self, frame_size: i32) { (*this).frame_size_ = frame_size; }

    #[inline]
    pub unsafe fn frame_size(this: *const Self) -> i32 { (*this).frame_size_ }

    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 { Self::frame_size(this) / kSystemPointerSize }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_size_ }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        Self::parameter_count(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, number_of_parameters: u16) {
        (*this).parameter_size_ = number_of_parameters;
    }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments_ }

    #[inline]
    pub unsafe fn set_max_arguments(this: *mut Self, max_arguments: u16) { (*this).max_arguments_ = max_arguments; }

    #[inline]
    pub unsafe fn max_frame_size(this: *const Self) -> i32 {
        Self::frame_size(this)
            .wrapping_add((Self::max_arguments(this) as i32).wrapping_shl(kSystemPointerSizeLog2 as u32))
    }

    #[inline]
    pub unsafe fn incoming_new_target_or_generator_register(this: *const Self) -> Register {
        let register_operand = (*this).incoming_new_target_or_generator_register_;
        if register_operand == 0 { Register::invalid_value() } else { Register::FromOperand(register_operand) }
    }

    #[inline]
    pub unsafe fn set_incoming_new_target_or_generator_register(
        this: *mut Self,
        incoming_new_target_or_generator_register: Register,
    ) {
        if !incoming_new_target_or_generator_register.is_valid() {
            (*this).incoming_new_target_or_generator_register_ = 0;
        } else {
            (*this).incoming_new_target_or_generator_register_ = incoming_new_target_or_generator_register.ToOperand();
        }
    }

    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        let data_size: i32 = Self::kHeaderSize.wrapping_add(Self::length(this));
        rt::memset(
            HeapObject::address(&raw const (*this).base.base.base).wrapping_add(data_size as usize) as *mut rt::c_void,
            0i32,
            Self::SizeFor(Self::length(this)).wrapping_sub(data_size) as usize,
        );
    }

    #[inline]
    pub unsafe fn GetFirstBytecodeAddress(this: *mut Self) -> usize { Self::bytes(this) as *mut u8 as usize }

    #[inline]
    pub unsafe fn HasSourcePositionTable(this: *const Self) -> bool {
        Self::has_source_position_table(this, kAcquireLoad)
    }

    #[inline]
    pub unsafe fn SourcePositionTable(this: *const Self) -> Tagged_TrustedByteArray {
        // WARNING: This function may be called from a background thread, hence
        // changes to how it accesses the heap can easily lead to bugs.
        let maybe_table = Self::raw_source_position_table(this, kAcquireLoad);
        let mut table = Tagged_TrustedByteArray::new();
        if TryCast_TrustedByteArray_721d(maybe_table, &raw mut table) {
            return table;
        }
        Heap::empty_trusted_byte_array(Isolate::heap(Isolate::Current()))
    }

    #[inline]
    pub unsafe fn raw_constant_pool(this: *const Self) -> Tagged_Union_Smi_TrustedFixedArray {
        let value = Tagged_Object::new_TaggedImpl_1_usize((*this).constant_pool_.load().base.base);
        TrustedCast_846c(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn raw_handler_table(this: *const Self) -> Tagged_Union_Smi_TrustedByteArray {
        let value = Tagged_Object::new_TaggedImpl_1_usize((*this).handler_table_.load().base.base);
        TrustedCast_8f64(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn raw_source_position_table(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged_Union_Smi_TrustedByteArray {
        let value = TaggedMember_3362::Acquire_Load(&raw const (*this).source_position_table_);
        value
    }

    #[inline]
    pub unsafe fn BytecodeArraySize(this: *const Self) -> i32 { Self::SizeFor(Self::length(this)) }

    #[inline]
    pub unsafe fn SizeIncludingMetadata(this: *const Self) -> i32 {
        let mut size = Self::BytecodeArraySize(this);
        let maybe_constant_pool = Self::raw_constant_pool(this);
        let mut array = Tagged_TrustedFixedArray::new();
        if TryCast_3535(maybe_constant_pool, &raw mut array) {
            size = size.wrapping_add(HeapObject::Size(&raw const (*array.op_arrow()).base.base.base.base));
        }
        let maybe_handler_table = Self::raw_handler_table(this);
        let mut bytes = Tagged_TrustedByteArray::new();
        if TryCast_TrustedByteArray_721d(maybe_handler_table, &raw mut bytes) {
            size = size.wrapping_add(PrimitiveArrayBase_TrustedByteArray_4388::AllocatedSize(
                bytes.op_arrow() as *const PrimitiveArrayBase_TrustedByteArray_4388
            ));
        }
        let maybe_table = Self::raw_source_position_table(this, kAcquireLoad).base;
        if IsByteArray(maybe_table) {
            size = size.wrapping_add(PrimitiveArrayBase_ByteArray_u8::AllocatedSize(
                Cast_ByteArray_Object_Tagged(maybe_table, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const PrimitiveArrayBase_ByteArray_u8,
            ));
        }
        size
    }

    #[inline]
    pub unsafe fn MarkVerified(this: *mut Self, isolate: IsolateForSandbox) {
        // Only once bytecode has been verified do we "publish" it, thereby making it
        // accessible from within the sandbox via the trusted pointer table.
        ExposedTrustedObject::Publish_IsolateForSandbox(this as *mut ExposedTrustedObject, isolate);
        // Now we also register the BytecodeArray with its in-sandbox wrapper. It
        // would also be possible to this earlier, when allocating the BytecodeArray,
        // but then we're in a slightly inconsistent state as many routines don't
        // expect to see in-sandbox references to unpublished objects.
        BytecodeWrapper::set_bytecode(
            Self::wrapper(this).op_arrow(),
            Tagged_BytecodeArray::new_BytecodeArray_ptr(this),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl BytecodeWrapper {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).bytecode_wrapper_map());
        (*this).bytecode_ = TrustedPointerMember_BytecodeArray_12_12::new();
    }

    #[inline]
    pub unsafe fn bytecode(this: *const Self, isolate: IsolateForSandbox) -> Tagged_BytecodeArray {
        TrustedPointerMember_BytecodeArray_12_12::load(&raw const (*this).bytecode_, isolate)
    }

    #[inline]
    pub unsafe fn set_bytecode(this: *mut Self, value: Tagged_BytecodeArray, mode: WriteBarrierMode) {
        TrustedPointerMember_BytecodeArray_12_12::store(
            &raw mut (*this).bytecode_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl BytecodeArray {
    pub unsafe fn SourcePosition(this: *const Self, offset: i32) -> i32 {
        let mut position: i32 = 0;
        if !Self::HasSourcePositionTable(this) {
            return position;
        }
        {
            let mut it = rt::room!(SourcePositionTableIterator);
            SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
                &raw mut it,
                Self::source_position_table(this, kAcquireLoad),
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kDontSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(&raw const it)
                && SourcePositionTableIterator::code_offset(&raw const it) <= offset
            {
                position = SourcePositionTableIterator::source_position(&raw const it).ScriptOffset();
                SourcePositionTableIterator::Advance(&raw mut it);
            }
        }
        position
    }

    pub unsafe fn SourceStatementPosition(this: *const Self, offset: i32) -> i32 {
        let mut position: i32 = 0;
        if !Self::HasSourcePositionTable(this) {
            return position;
        }
        {
            let mut it = rt::room!(SourcePositionTableIterator);
            SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
                &raw mut it,
                Self::source_position_table(this, kAcquireLoad),
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(&raw const it)
                && SourcePositionTableIterator::code_offset(&raw const it) <= offset
            {
                if SourcePositionTableIterator::is_statement(&raw const it) {
                    position = SourcePositionTableIterator::source_position(&raw const it).ScriptOffset();
                }
                SourcePositionTableIterator::Advance(&raw mut it);
            }
        }
        position
    }

    pub unsafe fn PrintJson(this: *mut Self, os: *mut ostream) {
        let mut handle_storage = Tagged_BytecodeArray::new_BytecodeArray_ptr(this);
        let handle = Handle_BytecodeArray::new_usize_ptr(&raw mut handle_storage as *mut usize);
        let mut iterator = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(&raw mut iterator, handle, 0);
        let _iterator = rt::guard(&raw mut iterator);
        let mut first_data: bool = true;
        op_shl_char_traits_i8_i8_ptr(os, c"{\"data\": [".as_ptr());
        while !BytecodeArrayIterator::done(&raw const iterator) {
            if !first_data {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            first_data = false;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os, c"{\"offset\":".as_ptr()),
                    BytecodeArrayIterator::current_offset(&raw const iterator),
                ),
                c", \"disassembly\":\"".as_ptr(),
            );
            rt::large!(disassembly_stream, stringstream);
            stringstream::ctor(disassembly_stream);
            let _disassembly_stream = rt::guard(disassembly_stream);
            BytecodeArrayIterator::PrintCurrentBytecodeTo(
                &raw const iterator,
                (disassembly_stream as *mut u8).add(16) as *mut ostream,
            );
            if Bytecodes::IsJump(BytecodeArrayIterator::current_bytecode(&raw const iterator)) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            (disassembly_stream as *mut u8).add(16) as *mut ostream,
                            c" (".as_ptr(),
                        ),
                        BytecodeArrayIterator::GetJumpTargetOffset(&raw const iterator),
                    ),
                    c")".as_ptr(),
                );
            }
            if Bytecodes::IsSwitch(BytecodeArrayIterator::current_bytecode(&raw const iterator)) {
                op_shl_char_traits_i8_i8_ptr((disassembly_stream as *mut u8).add(16) as *mut ostream, c" {".as_ptr());
                let mut first_entry: bool = true;
                let range_1 = BytecodeArrayIterator::GetJumpTableTargetOffsets(&raw const iterator);
                let mut begin_1 = JumpTableTargetOffsets::begin(&raw const range_1);
                let end_1 = JumpTableTargetOffsets::end(&raw const range_1);
                while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
                    let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
                    if !first_entry {
                        op_shl_char_traits_i8_i8_ptr(
                            (disassembly_stream as *mut u8).add(16) as *mut ostream,
                            c", ".as_ptr(),
                        );
                    }
                    first_entry = false;
                    ostream::op_shl_i32((disassembly_stream as *mut u8).add(16) as *mut ostream, entry.target_offset);
                    JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
                }
                op_shl_char_traits_i8_i8_ptr((disassembly_stream as *mut u8).add(16) as *mut ostream, c"}".as_ptr());
            }
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, JSONEscaped);
                JSONEscaped::ctor(t_1.p(), {
                    stringstream::str__const(t_2.p(), disassembly_stream);
                    t_2.live()
                });
                op_shl_char_traits_i8_i8_ptr(op_shl(os, t_1.live()), c"\"}".as_ptr())
            };
            BytecodeArrayIterator::Advance(&raw mut iterator);
        }
        op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
        let constant_pool_length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*Self::constant_pool(this).op_arrow()).base.base,
        ));
        if constant_pool_length > 0 {
            op_shl_char_traits_i8_i8_ptr(os, c", \"constantPool\": [".as_ptr());
            for i in 0..constant_pool_length {
                let object =
                    TaggedArrayBase_bb52::get(Self::constant_pool(this).op_arrow() as *const TaggedArrayBase_bb52, i);
                if i > 0 {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
                {
                    rt::temp!(t_3, JSONEscaped);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), {
                            JSONEscaped::ctor_Tagged_Object(t_3.p(), &raw const object);
                            t_3.live()
                        }),
                        c"\"".as_ptr(),
                    )
                };
            }
            op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    }

    pub unsafe fn Disassemble(this: *mut Self, os: *mut ostream) {
        // Storage for backing the handle passed to the iterator. This handle won't be
        // updated by the gc, but that's ok because we've disallowed GCs anyway.
        let mut handle_storage = Tagged_BytecodeArray::new_BytecodeArray_ptr(this);
        let handle = Handle_BytecodeArray::new_usize_ptr(&raw mut handle_storage as *mut usize);
        Self::Disassemble_Handle_BytecodeArray(handle, os);
    }

    // static
    pub unsafe fn Disassemble_Handle_BytecodeArray(handle: Handle_BytecodeArray, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u16(
                op_shl_char_traits_i8_i8_ptr(os, c"Parameter count ".as_ptr()),
                Self::parameter_count(handle.op_arrow().op_arrow()),
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"Register count ".as_ptr()),
                Self::register_count(handle.op_arrow().op_arrow()),
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"Frame size ".as_ptr()),
                Self::frame_size(handle.op_arrow().op_arrow()),
            ),
            c"\n".as_ptr(),
        );
        let base_address = Self::GetFirstBytecodeAddress(handle.op_arrow().op_arrow());
        let mut source_positions = rt::room!(SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            &raw mut source_positions,
            Self::SourcePositionTable(handle.op_arrow().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        let mut iterator = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(&raw mut iterator, handle, 0);
        let _iterator = rt::guard(&raw mut iterator);
        while !BytecodeArrayIterator::done(&raw const iterator) {
            if !SourcePositionTableIterator::done(&raw const source_positions)
                && BytecodeArrayIterator::current_offset(&raw const iterator)
                    == SourcePositionTableIterator::code_offset(&raw const source_positions)
            {
                ostream::op_shl_i32(
                    op_shl_i8_char_traits_i8(os, setw(5)),
                    SourcePositionTableIterator::source_position(&raw const source_positions).ScriptOffset(),
                );
                if SourcePositionTableIterator::is_breakable(&raw const source_positions) {
                    op_shl_char_traits_i8_i8_ptr(
                        os,
                        if SourcePositionTableIterator::is_statement(&raw const source_positions) {
                            c" S> ".as_ptr() as *const [i8; 5]
                        } else {
                            c" E> ".as_ptr() as *const [i8; 5]
                        } as *const i8,
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        os,
                        if SourcePositionTableIterator::is_statement(&raw const source_positions) {
                            c" s> ".as_ptr() as *const [i8; 5]
                        } else {
                            c" e> ".as_ptr() as *const [i8; 5]
                        } as *const i8,
                    );
                }
                SourcePositionTableIterator::Advance(&raw mut source_positions);
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c"         ".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_i8_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                os,
                                base_address
                                    .wrapping_add(BytecodeArrayIterator::current_offset(&raw const iterator) as usize)
                                    as *const rt::c_void,
                            ),
                            c" @ ".as_ptr(),
                        ),
                        setw(4),
                    ),
                    BytecodeArrayIterator::current_offset(&raw const iterator),
                ),
                c" : ".as_ptr(),
            );
            BytecodeArrayIterator::PrintCurrentBytecodeTo(&raw const iterator, os);
            if Bytecodes::IsJump(BytecodeArrayIterator::current_bytecode(&raw const iterator)) {
                let jump_target: usize =
                    base_address.wrapping_add(BytecodeArrayIterator::GetJumpTargetOffset(&raw const iterator) as usize);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()),
                                jump_target as *mut rt::c_void,
                            ),
                            c" @ ".as_ptr(),
                        ),
                        BytecodeArrayIterator::GetJumpTargetOffset(&raw const iterator),
                    ),
                    c")".as_ptr(),
                );
            }
            if Bytecodes::IsSwitch(BytecodeArrayIterator::current_bytecode(&raw const iterator)) {
                op_shl_char_traits_i8_i8_ptr(os, c" {".as_ptr());
                let mut first_entry: bool = true;
                let range_1 = BytecodeArrayIterator::GetJumpTableTargetOffsets(&raw const iterator);
                let mut begin_1 = JumpTableTargetOffsets::begin(&raw const range_1);
                let end_1 = JumpTableTargetOffsets::end(&raw const range_1);
                while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
                    let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
                    if first_entry {
                        first_entry = false;
                    } else {
                        op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
                    }
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()), entry.case_value),
                            c": @".as_ptr(),
                        ),
                        entry.target_offset,
                    );
                    JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
                }
                op_shl_char_traits_i8_i8_ptr(os, c" }".as_ptr());
            }
            ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
            BytecodeArrayIterator::Advance(&raw mut iterator);
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(os, c"Constant pool (size = ".as_ptr()),
                *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*Self::constant_pool(handle.op_arrow().op_arrow()).op_arrow()).base.base,
                )),
            ),
            c")\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(os, c"Handler Table (size = ".as_ptr()),
                *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*Self::handler_table(handle.op_arrow().op_arrow()).op_arrow()).base.base,
                )),
            ),
            c")\n".as_ptr(),
        );
        let source_position_table = Self::SourcePositionTable(handle.op_arrow().op_arrow());
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(os, c"Source Position Table (size = ".as_ptr()),
                *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*source_position_table.op_arrow()).base.base,
                )),
            ),
            c")\n".as_ptr(),
        );
    }

    pub unsafe fn CopyBytecodesTo(this: *mut Self, to: Tagged_BytecodeArray) {
        CopyBytes_u8(
            Self::GetFirstBytecodeAddress(to.op_arrow()) as *mut u8,
            Self::GetFirstBytecodeAddress(this) as *mut u8,
            Self::length(this) as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArray {
    pub base: ExposedTrustedObject,
    pub length_: TaggedMember_Smi,
    pub wrapper_: TaggedMember_BytecodeWrapper,
    pub source_position_table_: TaggedMember_3362,
    pub handler_table_: TaggedMember_TrustedByteArray_f465,
    pub constant_pool_: TaggedMember_7b52,
    pub frame_size_: i32,
    pub parameter_size_: u16,
    pub max_arguments_: u16,
    pub incoming_new_target_or_generator_register_: i32,
    pub flexible_array_member_data_: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArray_CoverageFlags {
    pub base: BitFieldGroup_CoverageFlags_u32,
}

impl BytecodeArray_CoverageFlags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup_CoverageFlags_u32::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup_CoverageFlags_u32::new() } }

    #[inline]
    pub unsafe fn coverage_enabled(self) -> bool { self.base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn with_coverage_enabled(self, value: bool) -> Self { self.base.with_BitField_bool_0_1(value) }

    #[inline]
    pub unsafe fn block_coverage_enabled(self) -> bool { self.base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn with_block_coverage_enabled(self, value: bool) -> Self { self.base.with_BitField_bool_1_1(value) }
}

impl BytecodeArray {
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        ((Self::kHeaderSize.wrapping_add(length) as isize).wrapping_add(kObjectAlignmentMask) & !kObjectAlignmentMask)
            as i32
    }

    // Maximal memory consumption for a single BytecodeArray.
    pub const kMaxSize: i32 = 512 * MB;

    #[inline]
    pub unsafe fn bytes_const(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn bytes(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data_ }

    pub const kHeaderSize: i32 = 40;

    pub const kMaxLength: i32 = Self::kMaxSize - Self::kHeaderSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWrapper {
    pub base: Struct,
    pub bytecode_: TrustedPointerMember_BytecodeArray_12_12,
}
