// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/streaming-decoder.cc, src/wasm/streaming-decoder.h

use crate::include::v8_internal::KB;
use crate::include::v8_wasm::WasmStreaming_ModuleCachingInterface;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_7a52a, __policy_storage};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, make_unique_T_712, op_eq, unique_ptr_CompilationEventCallback, unique_ptr_DecodingState,
    unique_ptr_StreamingDecoder, unique_ptr_StreamingProcessor,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_shared_ptr_SectionBuffer, vector_vector_u8};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpLEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_cba87, base_CmpNEImpl_T_T_425_6be21,
};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    VectorOf_UniqueArray_const_u8_ref, VectorOf_span_const_u8_ref, base_ArrayVector_T_243_ac2ff,
    base_VectorOf_T_256_c0fd9, base_VectorOf_T_usize_249_a1b3f, base_Vector_02473, base_Vector_d161b,
};
use crate::src::copies::lib::__memory::shared_ptr::{make_shared_SectionBuffer_2de4, make_shared_string_0};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_DecodeFunctionLength_0, make_unique_StreamingDecoder_65a8, make_unique_ffc0,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::compilation_environment::{
    CompilationEvent, CompilationEventCallback, CompilationEventCallback_ReleaseAfterFinalEvent, CompilationState,
    WireBytesStorage, compilation_event,
};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::leb_helper::kMaxVarInt32Size;
use crate::src::wasm::module_decoder::{IsValidSectionCode, SectionName};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{SectionCode, kCodeSectionCode};
use crate::src::wasm::wasm_engine::max_module_size;
use crate::src::wasm::wasm_limits::kV8MaxWasmFunctionSize;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WireBytesRef};

/// The SectionBuffer is the data object for the content of a single section.
/// It stores all bytes of the section (including section id and section
/// length), and the offset where the actual payload starts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_SectionBuffer {
    pub base: WireBytesStorage,
    pub module_offset_: u32,
    pub bytes_: UniqueArray<u8, *mut u8>,
    pub payload_offset_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_SectionBuffer_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_SectionBuffer),
    pub delete: unsafe fn(*mut StreamingDecoder_SectionBuffer),
    pub GetCode: unsafe fn(*const StreamingDecoder_SectionBuffer, usize) -> base_Vector_d161b<u8>,
    pub GetModuleBytes: unsafe fn(*const StreamingDecoder_SectionBuffer) -> __Cr_optional_15d95<ModuleWireBytes>,
}

pub static StreamingDecoder_SectionBuffer_VTABLE: rt::Const<(rt::VTable<StreamingDecoder_SectionBuffer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingDecoder_SectionBuffer_vtable {
            destroy: StreamingDecoder_SectionBuffer::dtor,
            delete: |p0| unsafe {
                StreamingDecoder_SectionBuffer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCode: |p0, p1| unsafe { StreamingDecoder_SectionBuffer::GetCode(p0, rt::same_bytes(p1)) },
            GetModuleBytes: StreamingDecoder_SectionBuffer::GetModuleBytes,
        },
    },));

impl StreamingDecoder_SectionBuffer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StreamingDecoder_SectionBuffer_VTABLE.0.0.slots as *const rt::Table;
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).bytes_);
        WireBytesStorage::dtor(this as *mut WireBytesStorage);
    }

    /// id: The section id.
    /// payload_length: The length of the payload.
    /// length_bytes: The section length, as it is encoded in the module bytes.
    #[inline]
    pub unsafe fn new(module_offset: u32, id: u8, payload_length: usize, length_bytes: base_Vector_d161b<u8>) -> Self {
        let mut this = Self {
            base: WireBytesStorage::new(),
            module_offset_: module_offset,
            bytes_: rt::room!(UniqueArray<u8, *mut u8>),
            payload_offset_: 0,
        };
        this.base.vptr = &raw const StreamingDecoder_SectionBuffer_VTABLE.0.0.slots as *const rt::Table;
        UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(
            &raw mut this.bytes_,
            1usize.wrapping_add(length_bytes.size()).wrapping_add(payload_length),
        );
        this.payload_offset_ = 1usize.wrapping_add(length_bytes.size());
        *UniqueArray::<u8, *mut u8>::begin(&raw const this.bytes_).add(0) = id;
        rt::memcpy(
            UniqueArray::<u8, *mut u8>::begin(&raw const this.bytes_).add(1) as *mut rt::c_void,
            length_bytes.front() as *const rt::c_void,
            length_bytes.size(),
        );
        this
    }

    #[inline]
    pub unsafe fn section_code(this: *const Self) -> SectionCode {
        *UniqueArray::<u8, *mut u8>::begin(&raw const (*this).bytes_).add(0) as SectionCode
    }

    #[inline]
    pub unsafe fn GetCode(this: *const Self, ref_: WireBytesRef) -> base_Vector_d161b<u8> {
        let offset_in_code_buffer = ref_.offset().wrapping_sub((*this).module_offset_);
        Self::bytes(this)
            .SubVector(offset_in_code_buffer as usize, offset_in_code_buffer.wrapping_add(ref_.length()) as usize)
            .to_Vector_const_u8_u8()
    }

    #[inline]
    pub unsafe fn GetModuleBytes(this: *const Self) -> __Cr_optional_15d95<ModuleWireBytes> {
        __Cr_optional_15d95::<ModuleWireBytes>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn module_offset(this: *const Self) -> u32 { (*this).module_offset_ }

    #[inline]
    pub unsafe fn bytes(this: *const Self) -> base_Vector_02473<u8> {
        base_Vector_02473::<u8>::new_T_59(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
            &raw const (*this).bytes_,
        ))
    }

    #[inline]
    pub unsafe fn payload(this: *const Self) -> base_Vector_02473<u8> {
        Self::bytes(this).op_add((*this).payload_offset_)
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { UniqueArray::<u8, *mut u8>::size(&raw const (*this).bytes_) }

    #[inline]
    pub unsafe fn payload_offset(this: *const Self) -> usize { (*this).payload_offset_ }
}

/// The decoding of a stream of wasm module bytes is organized in states. Each
/// state provides a buffer to store the bytes required for the current state,
/// information on how many bytes have already been received, how many bytes
/// are needed, and a {Next} function which starts the next state once all
/// bytes of the current state were received.
///
/// The states change according to the following state diagram:
///
///       Start
///         |
///         |
///         v
/// DecodeModuleHeader
///         |   _________________________________________
///         |   |                                        |
///         v   v                                        |
///  DecodeSectionID --> DecodeSectionLength --> DecodeSectionPayload
///         A                  |
///         |                  | (if the section id == code)
///         |                  v
///         |      DecodeNumberOfFunctions -- > DecodeFunctionLength
///         |                                          A    |
///         |                                          |    |
///         |  (after all functions were read)         |    v
///         ------------------------------------- DecodeFunctionBody
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodingState_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodingState),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodingState),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodingState, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodingState, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodingState) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodingState) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodingState {
    pub vptr: *const rt::Table,
    pub offset_: usize,
}

pub static StreamingDecoder_DecodingState_VTABLE: rt::Const<(rt::VTable<StreamingDecoder_DecodingState_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingDecoder_DecodingState_vtable {
            destroy: StreamingDecoder_DecodingState::dtor,
            delete: |p0| unsafe {
                StreamingDecoder_DecodingState::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReadBytes: StreamingDecoder_DecodingState::ReadBytes,
            Next: |p0, p1| rt::pure_virtual(),
            buffer: |p0| rt::pure_virtual(),
            is_finishing_allowed: StreamingDecoder_DecodingState::is_finishing_allowed,
        },
    },));

impl StreamingDecoder_DecodingState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const StreamingDecoder_DecodingState_VTABLE.0.0.slots as *const rt::Table, offset_: 0 }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// The number of bytes which were already received.
    #[inline]
    pub unsafe fn offset(this: *const Self) -> usize { (*this).offset_ }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: usize) { (*this).offset_ = value; }

    /// A flag to indicate if finishing the streaming decoder is allowed without
    /// error.
    #[inline]
    pub unsafe fn is_finishing_allowed(this: *const Self) -> bool { false }
}

/// An abstract class to share code among the states which decode VarInts. This
/// class takes over the decoding of the VarInt and then calls the actual decode
/// code with the decoded value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeVarInt32 {
    pub base: StreamingDecoder_DecodingState,
    pub byte_buffer_: [u8; kMaxVarInt32Size],
    /// The maximum valid value decoded in this state. {Next} returns an error if
    /// this value is exceeded.
    pub max_value_: usize,
    pub field_name_: *const i8,
    pub value_: usize,
    pub bytes_consumed_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeVarInt32_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeVarInt32),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeVarInt32),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeVarInt32, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodeVarInt32, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeVarInt32) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeVarInt32) -> bool,
    pub NextWithValue:
        unsafe fn(*mut StreamingDecoder_DecodeVarInt32, *mut StreamingDecoder) -> unique_ptr_DecodingState,
}

pub static StreamingDecoder_DecodeVarInt32_VTABLE: rt::Const<(rt::VTable<StreamingDecoder_DecodeVarInt32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingDecoder_DecodeVarInt32_vtable {
            destroy: StreamingDecoder_DecodeVarInt32::dtor,
            delete: |p0| unsafe {
                StreamingDecoder_DecodeVarInt32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReadBytes: StreamingDecoder_DecodeVarInt32::ReadBytes,
            Next: StreamingDecoder_DecodeVarInt32::Next,
            buffer: StreamingDecoder_DecodeVarInt32::buffer,
            is_finishing_allowed: |p0| unsafe {
                StreamingDecoder_DecodingState::is_finishing_allowed(p0 as *const StreamingDecoder_DecodingState)
            },
            NextWithValue: |p0, p1| rt::pure_virtual(),
        },
    },));

impl StreamingDecoder_DecodeVarInt32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodingState::dtor(this as *mut StreamingDecoder_DecodingState);
    }

    #[inline]
    pub unsafe fn new(max_value: usize, field_name: *const i8) -> Self {
        let mut this = Self {
            base: StreamingDecoder_DecodingState::new(),
            byte_buffer_: rt::room!([u8; 5]),
            max_value_: max_value,
            field_name_: field_name,
            value_: 0,
            bytes_consumed_: 0,
        };
        this.base.vptr = &raw const StreamingDecoder_DecodeVarInt32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> base_Vector_02473<u8> {
        base_ArrayVector_T_243_ac2ff::<u8, 5>(&raw mut (*this).byte_buffer_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeModuleHeader {
    pub base: StreamingDecoder_DecodingState,
    pub byte_buffer_: [u8; StreamingDecoder_DecodeModuleHeader::kModuleHeaderSize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeModuleHeader_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeModuleHeader),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeModuleHeader),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeModuleHeader, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodeModuleHeader, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeModuleHeader) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeModuleHeader) -> bool,
}

pub static StreamingDecoder_DecodeModuleHeader_VTABLE: rt::Const<(
    rt::VTable<StreamingDecoder_DecodeModuleHeader_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_DecodeModuleHeader_vtable {
        destroy: StreamingDecoder_DecodeModuleHeader::dtor,
        delete: |p0| unsafe {
            StreamingDecoder_DecodeModuleHeader::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReadBytes: |p0, p1, p2| unsafe {
            StreamingDecoder_DecodingState::ReadBytes(p0 as *mut StreamingDecoder_DecodingState, p1, p2)
        },
        Next: StreamingDecoder_DecodeModuleHeader::Next,
        buffer: StreamingDecoder_DecodeModuleHeader::buffer,
        is_finishing_allowed: |p0| unsafe {
            StreamingDecoder_DecodingState::is_finishing_allowed(p0 as *const StreamingDecoder_DecodingState)
        },
    },
},));

impl StreamingDecoder_DecodeModuleHeader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StreamingDecoder_DecodingState::new(), byte_buffer_: [0; Self::kModuleHeaderSize] };
        this.base.vptr = &raw const StreamingDecoder_DecodeModuleHeader_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodingState::dtor(this as *mut StreamingDecoder_DecodingState);
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> base_Vector_02473<u8> {
        base_ArrayVector_T_243_ac2ff::<u8, 8>(&raw mut (*this).byte_buffer_)
    }

    /// The size of the module header.
    pub const kModuleHeaderSize: usize = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeSectionID {
    pub base: StreamingDecoder_DecodingState,
    pub id_: u8,
    /// The start offset of this section in the module.
    pub module_offset_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeSectionID_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeSectionID),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeSectionID),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeSectionID, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodeSectionID, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeSectionID) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeSectionID) -> bool,
}

pub static StreamingDecoder_DecodeSectionID_VTABLE: rt::Const<(rt::VTable<StreamingDecoder_DecodeSectionID_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingDecoder_DecodeSectionID_vtable {
            destroy: StreamingDecoder_DecodeSectionID::dtor,
            delete: |p0| unsafe {
                StreamingDecoder_DecodeSectionID::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReadBytes: |p0, p1, p2| unsafe {
                StreamingDecoder_DecodingState::ReadBytes(p0 as *mut StreamingDecoder_DecodingState, p1, p2)
            },
            Next: StreamingDecoder_DecodeSectionID::Next,
            buffer: StreamingDecoder_DecodeSectionID::buffer,
            is_finishing_allowed: StreamingDecoder_DecodeSectionID::is_finishing_allowed,
        },
    },));

impl StreamingDecoder_DecodeSectionID {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodingState::dtor(this as *mut StreamingDecoder_DecodingState);
    }

    #[inline]
    pub unsafe fn new(module_offset: u32) -> Self {
        let mut this = Self { base: StreamingDecoder_DecodingState::new(), id_: 0, module_offset_: module_offset };
        this.base.vptr = &raw const StreamingDecoder_DecodeSectionID_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> base_Vector_02473<u8> {
        base_Vector_02473::<u8>::new_T_usize(&raw mut (*this).id_, 1)
    }

    #[inline]
    pub unsafe fn is_finishing_allowed(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeSectionLength {
    pub base: StreamingDecoder_DecodeVarInt32,
    pub section_id_: u8,
    /// The start offset of this section in the module.
    pub module_offset_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeSectionLength_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeSectionLength),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeSectionLength),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeSectionLength, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodeSectionLength, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeSectionLength) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeSectionLength) -> bool,
    pub NextWithValue:
        unsafe fn(*mut StreamingDecoder_DecodeSectionLength, *mut StreamingDecoder) -> unique_ptr_DecodingState,
}

pub static StreamingDecoder_DecodeSectionLength_VTABLE: rt::Const<(
    rt::VTable<StreamingDecoder_DecodeSectionLength_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_DecodeSectionLength_vtable {
        destroy: StreamingDecoder_DecodeSectionLength::dtor,
        delete: |p0| unsafe {
            StreamingDecoder_DecodeSectionLength::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReadBytes: |p0, p1, p2| unsafe {
            StreamingDecoder_DecodeVarInt32::ReadBytes(p0 as *mut StreamingDecoder_DecodeVarInt32, p1, p2)
        },
        Next: |p0, p1| unsafe { StreamingDecoder_DecodeVarInt32::Next(p0 as *mut StreamingDecoder_DecodeVarInt32, p1) },
        buffer: |p0| unsafe { StreamingDecoder_DecodeVarInt32::buffer(p0 as *mut StreamingDecoder_DecodeVarInt32) },
        is_finishing_allowed: |p0| unsafe {
            StreamingDecoder_DecodingState::is_finishing_allowed(p0 as *const StreamingDecoder_DecodingState)
        },
        NextWithValue: StreamingDecoder_DecodeSectionLength::NextWithValue,
    },
},));

impl StreamingDecoder_DecodeSectionLength {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodeVarInt32::dtor(this as *mut StreamingDecoder_DecodeVarInt32);
    }

    #[inline]
    pub unsafe fn new(id: u8, module_offset: u32) -> Self {
        let mut this = Self {
            base: StreamingDecoder_DecodeVarInt32::new(max_module_size(), c"section length".as_ptr()),
            section_id_: id,
            module_offset_: module_offset,
        };
        this.base.base.vptr = &raw const StreamingDecoder_DecodeSectionLength_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeSectionPayload {
    pub base: StreamingDecoder_DecodingState,
    pub section_buffer_: *mut StreamingDecoder_SectionBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeSectionPayload_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeSectionPayload),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeSectionPayload),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeSectionPayload, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodeSectionPayload, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeSectionPayload) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeSectionPayload) -> bool,
}

pub static StreamingDecoder_DecodeSectionPayload_VTABLE: rt::Const<(
    rt::VTable<StreamingDecoder_DecodeSectionPayload_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_DecodeSectionPayload_vtable {
        destroy: StreamingDecoder_DecodeSectionPayload::dtor,
        delete: |p0| unsafe {
            StreamingDecoder_DecodeSectionPayload::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReadBytes: |p0, p1, p2| unsafe {
            StreamingDecoder_DecodingState::ReadBytes(p0 as *mut StreamingDecoder_DecodingState, p1, p2)
        },
        Next: StreamingDecoder_DecodeSectionPayload::Next,
        buffer: StreamingDecoder_DecodeSectionPayload::buffer,
        is_finishing_allowed: |p0| unsafe {
            StreamingDecoder_DecodingState::is_finishing_allowed(p0 as *const StreamingDecoder_DecodingState)
        },
    },
},));

impl StreamingDecoder_DecodeSectionPayload {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodingState::dtor(this as *mut StreamingDecoder_DecodingState);
    }

    #[inline]
    pub unsafe fn new(section_buffer: *mut StreamingDecoder_SectionBuffer) -> Self {
        let mut this = Self { base: StreamingDecoder_DecodingState::new(), section_buffer_: section_buffer };
        this.base.vptr = &raw const StreamingDecoder_DecodeSectionPayload_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> base_Vector_02473<u8> {
        StreamingDecoder_SectionBuffer::payload((*this).section_buffer_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeNumberOfFunctions {
    pub base: StreamingDecoder_DecodeVarInt32,
    pub section_buffer_: *mut StreamingDecoder_SectionBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeNumberOfFunctions_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeNumberOfFunctions),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeNumberOfFunctions),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeNumberOfFunctions, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next:
        unsafe fn(*mut StreamingDecoder_DecodeNumberOfFunctions, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeNumberOfFunctions) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeNumberOfFunctions) -> bool,
    pub NextWithValue:
        unsafe fn(*mut StreamingDecoder_DecodeNumberOfFunctions, *mut StreamingDecoder) -> unique_ptr_DecodingState,
}

pub static StreamingDecoder_DecodeNumberOfFunctions_VTABLE: rt::Const<(
    rt::VTable<StreamingDecoder_DecodeNumberOfFunctions_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_DecodeNumberOfFunctions_vtable {
        destroy: StreamingDecoder_DecodeNumberOfFunctions::dtor,
        delete: |p0| unsafe {
            StreamingDecoder_DecodeNumberOfFunctions::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReadBytes: |p0, p1, p2| unsafe {
            StreamingDecoder_DecodeVarInt32::ReadBytes(p0 as *mut StreamingDecoder_DecodeVarInt32, p1, p2)
        },
        Next: |p0, p1| unsafe { StreamingDecoder_DecodeVarInt32::Next(p0 as *mut StreamingDecoder_DecodeVarInt32, p1) },
        buffer: |p0| unsafe { StreamingDecoder_DecodeVarInt32::buffer(p0 as *mut StreamingDecoder_DecodeVarInt32) },
        is_finishing_allowed: |p0| unsafe {
            StreamingDecoder_DecodingState::is_finishing_allowed(p0 as *const StreamingDecoder_DecodingState)
        },
        NextWithValue: StreamingDecoder_DecodeNumberOfFunctions::NextWithValue,
    },
},));

impl StreamingDecoder_DecodeNumberOfFunctions {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodeVarInt32::dtor(this as *mut StreamingDecoder_DecodeVarInt32);
    }

    #[inline]
    pub unsafe fn new(section_buffer: *mut StreamingDecoder_SectionBuffer) -> Self {
        let mut this = Self {
            base: StreamingDecoder_DecodeVarInt32::new(
                (*v8_flags.p()).max_wasm_functions.to_i32() as usize,
                c"functions count".as_ptr(),
            ),
            section_buffer_: section_buffer,
        };
        this.base.base.vptr = &raw const StreamingDecoder_DecodeNumberOfFunctions_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeFunctionLength {
    pub base: StreamingDecoder_DecodeVarInt32,
    pub section_buffer_: *mut StreamingDecoder_SectionBuffer,
    pub buffer_offset_: usize,
    pub num_remaining_functions_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeFunctionLength_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeFunctionLength),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeFunctionLength),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeFunctionLength, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodeFunctionLength, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeFunctionLength) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeFunctionLength) -> bool,
    pub NextWithValue:
        unsafe fn(*mut StreamingDecoder_DecodeFunctionLength, *mut StreamingDecoder) -> unique_ptr_DecodingState,
}

pub static StreamingDecoder_DecodeFunctionLength_VTABLE: rt::Const<(
    rt::VTable<StreamingDecoder_DecodeFunctionLength_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_DecodeFunctionLength_vtable {
        destroy: StreamingDecoder_DecodeFunctionLength::dtor,
        delete: |p0| unsafe {
            StreamingDecoder_DecodeFunctionLength::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReadBytes: |p0, p1, p2| unsafe {
            StreamingDecoder_DecodeVarInt32::ReadBytes(p0 as *mut StreamingDecoder_DecodeVarInt32, p1, p2)
        },
        Next: |p0, p1| unsafe { StreamingDecoder_DecodeVarInt32::Next(p0 as *mut StreamingDecoder_DecodeVarInt32, p1) },
        buffer: |p0| unsafe { StreamingDecoder_DecodeVarInt32::buffer(p0 as *mut StreamingDecoder_DecodeVarInt32) },
        is_finishing_allowed: |p0| unsafe {
            StreamingDecoder_DecodingState::is_finishing_allowed(p0 as *const StreamingDecoder_DecodingState)
        },
        NextWithValue: StreamingDecoder_DecodeFunctionLength::NextWithValue,
    },
},));

impl StreamingDecoder_DecodeFunctionLength {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodeVarInt32::dtor(this as *mut StreamingDecoder_DecodeVarInt32);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        section_buffer: *mut StreamingDecoder_SectionBuffer,
        buffer_offset: usize,
        num_remaining_functions: usize,
    ) {
        *(this as *mut StreamingDecoder_DecodeVarInt32) =
            StreamingDecoder_DecodeVarInt32::new(kV8MaxWasmFunctionSize, c"function body size".as_ptr());
        (*this).base.base.vptr = &raw const StreamingDecoder_DecodeFunctionLength_VTABLE.0.0.slots as *const rt::Table;
        (*this).section_buffer_ = section_buffer;
        (*this).buffer_offset_ = buffer_offset;
        (*this).num_remaining_functions_ = num_remaining_functions.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeFunctionBody {
    pub base: StreamingDecoder_DecodingState,
    pub section_buffer_: *mut StreamingDecoder_SectionBuffer,
    pub buffer_offset_: usize,
    pub function_body_length_: usize,
    pub num_remaining_functions_: usize,
    pub module_offset_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_DecodeFunctionBody_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder_DecodeFunctionBody),
    pub delete: unsafe fn(*mut StreamingDecoder_DecodeFunctionBody),
    pub ReadBytes:
        unsafe fn(*mut StreamingDecoder_DecodeFunctionBody, *mut StreamingDecoder, base_Vector_d161b<u8>) -> usize,
    pub Next: unsafe fn(*mut StreamingDecoder_DecodeFunctionBody, *mut StreamingDecoder) -> unique_ptr_DecodingState,
    pub buffer: unsafe fn(*mut StreamingDecoder_DecodeFunctionBody) -> base_Vector_02473<u8>,
    pub is_finishing_allowed: unsafe fn(*const StreamingDecoder_DecodeFunctionBody) -> bool,
}

pub static StreamingDecoder_DecodeFunctionBody_VTABLE: rt::Const<(
    rt::VTable<StreamingDecoder_DecodeFunctionBody_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_DecodeFunctionBody_vtable {
        destroy: StreamingDecoder_DecodeFunctionBody::dtor,
        delete: |p0| unsafe {
            StreamingDecoder_DecodeFunctionBody::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReadBytes: |p0, p1, p2| unsafe {
            StreamingDecoder_DecodingState::ReadBytes(p0 as *mut StreamingDecoder_DecodingState, p1, p2)
        },
        Next: StreamingDecoder_DecodeFunctionBody::Next,
        buffer: StreamingDecoder_DecodeFunctionBody::buffer,
        is_finishing_allowed: |p0| unsafe {
            StreamingDecoder_DecodingState::is_finishing_allowed(p0 as *const StreamingDecoder_DecodingState)
        },
    },
},));

impl StreamingDecoder_DecodeFunctionBody {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StreamingDecoder_DecodingState::dtor(this as *mut StreamingDecoder_DecodingState);
    }

    #[inline]
    pub unsafe fn new(
        section_buffer: *mut StreamingDecoder_SectionBuffer,
        buffer_offset: usize,
        function_body_length: usize,
        num_remaining_functions: usize,
        module_offset: u32,
    ) -> Self {
        let mut this = Self {
            base: StreamingDecoder_DecodingState::new(),
            section_buffer_: section_buffer,
            buffer_offset_: buffer_offset,
            function_body_length_: function_body_length,
            num_remaining_functions_: num_remaining_functions,
            module_offset_: module_offset,
        };
        this.base.vptr = &raw const StreamingDecoder_DecodeFunctionBody_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> base_Vector_02473<u8> {
        let remaining_buffer =
            StreamingDecoder_SectionBuffer::bytes((*this).section_buffer_).op_add((*this).buffer_offset_);
        remaining_buffer.SubVector(0, (*this).function_body_length_)
    }
}

impl StreamingDecoder {
    /// The buffer passed into OnBytesReceived is owned by the caller.
    pub unsafe fn OnBytesReceived(this: *mut Self, mut bytes: base_Vector_d161b<u8>) {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"OnBytesReceived(%zu bytes)\n".as_ptr(), rt::va!(bytes.size()));
        }
        // If {OnBytesReceived} is still called after {NotifyCompilationDiscarded},
        // this is probably just unfortunate timing (the user navigating away while
        // data came in).
        if (*this).stream_state_ == Self::kDiscarded {
            return;
        }
        // {OnBytesReceived} should not be called after {Finish} or {Abort}.
        let _cmp = base_CmpEQImpl_T_T_424_cba87(Self::kReceivingBytes, (*this).stream_state_);
        rt::check!(_cmp, V8_Fatal, c"StreamState::kReceivingBytes == stream_state_");
        // Note: The bytes are passed by the embedder, and they might point into the
        // sandbox. Hence we copy them once and then process those copied bytes, to
        // avoid being vulnerable to concurrent modification.
        // Since we might not be able to store the bytes contiguously in memory,
        // remember up to two byte vectors to process after copying.
        let mut copied_bytes: [base_Vector_d161b<u8>; 2] =
            [base_Vector_d161b::<u8>::new(), base_Vector_d161b::<u8>::new()];
        // Fill the previous vector, growing up to 16kB. After that, allocate new
        // vectors on overflow.
        let mut last_wire_byte_vector = vector_vector_u8::back(&raw mut (*this).full_wire_bytes_);
        let existing_vector_size = vector_JsType::size(last_wire_byte_vector);
        let remaining_capacity =
            vector_JsType::capacity(last_wire_byte_vector).max(16 * KB as usize).wrapping_sub(existing_vector_size);
        let bytes_for_existing_vector = remaining_capacity.min(bytes.size());
        vector_JsType::__Cr_insert_T_T_T_542_8ec91(
            last_wire_byte_vector,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(last_wire_byte_vector)),
            bytes.data(),
            bytes.data().add(bytes_for_existing_vector),
        );
        copied_bytes[0] = base_VectorOf_T_usize_249_a1b3f::<u8>(
            vector_JsType::data(last_wire_byte_vector).add(existing_vector_size),
            bytes_for_existing_vector,
        )
        .to_Vector_const_u8_u8();
        if bytes.size() > bytes_for_existing_vector {
            // The previous vector's capacity is not enough to hold all new bytes, and
            // it's bigger than 16kB, so expensive to copy. Allocate a new vector for
            // the remaining bytes, growing exponentially.
            let new_capacity = bytes
                .size()
                .wrapping_sub(bytes_for_existing_vector)
                .max(2usize.wrapping_mul(vector_JsType::capacity(last_wire_byte_vector)));
            vector_vector_u8::__Cr_emplace_back_1091_22537(&raw mut (*this).full_wire_bytes_);
            last_wire_byte_vector = vector_vector_u8::back(&raw mut (*this).full_wire_bytes_);
            vector_JsType::__Cr_reserve_usize_4df19(last_wire_byte_vector, new_capacity);
            vector_JsType::__Cr_insert_T_T_T_542_8ec91(
                last_wire_byte_vector,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(last_wire_byte_vector)),
                bytes.data().add(bytes_for_existing_vector),
                bytes.end(),
            );
            copied_bytes[1] = base_VectorOf_T_256_c0fd9::<u8>(last_wire_byte_vector).to_Vector_const_u8_u8();
        }
        // Do not access `bytes` any more after copying.
        bytes = base_Vector_d161b::<u8>::new();
        // Skip processing the bytes if we assume that we can deserialize the module
        // in the end.
        if (*this).has_compiled_module_bytes_ {
            return;
        }
        for vec in rt::values_in(&raw const copied_bytes) {
            let mut current: usize = 0;
            while Self::ok(this) && current < vec.size() {
                let this_1 = (*this).state_.op_arrow();
                let num_bytes: usize = ((**(this_1 as *const *const StreamingDecoder_DecodingState_vtable)).ReadBytes)(
                    this_1,
                    this,
                    vec.SubVectorFrom(current),
                );
                current = current.wrapping_add(num_bytes);
                (*this).module_offset_ = (*this).module_offset_.wrapping_add(num_bytes as u32);
                if StreamingDecoder_DecodingState::offset((*this).state_.op_arrow())
                    == ({
                        let this_2 = (*this).state_.op_arrow();
                        ((**(this_2 as *const *const StreamingDecoder_DecodingState_vtable)).buffer)(this_2)
                    })
                    .size()
                {
                    let this_3 = (*this).state_.op_arrow();
                    unique_ptr_DecodingState::op_assign_unique_ptr_DecodingState_ref(
                        &raw mut (*this).state_,
                        &mut rt::scoped(((**(this_3 as *const *const StreamingDecoder_DecodingState_vtable)).Next)(
                            this_3, this,
                        ))
                        .0,
                    );
                }
            }
        }
        if Self::ok(this) {
            let this_4 = (*this).processor_.op_arrow();
            ((**(this_4 as *const *const StreamingProcessor_vtable)).OnFinishedChunk)(this_4);
        }
    }
}

impl StreamingDecoder_DecodingState {
    /// Reads the bytes for the current state and returns the number of read
    /// bytes.
    pub unsafe fn ReadBytes(this: *mut Self, streaming: *mut StreamingDecoder, bytes: base_Vector_d161b<u8>) -> usize {
        let remaining_buf =
            ((**(this as *const *const StreamingDecoder_DecodingState_vtable)).buffer)(this).op_add(Self::offset(this));
        let num_bytes = bytes.size().min(remaining_buf.size());
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"ReadBytes(%zu bytes)\n".as_ptr(), rt::va!(num_bytes));
        }
        rt::memcpy(remaining_buf.begin() as *mut rt::c_void, bytes.front() as *const rt::c_void, num_bytes);
        Self::set_offset(this, Self::offset(this).wrapping_add(num_bytes));
        num_bytes
    }
}

impl StreamingDecoder {
    /// If `can_finish_synchronously` is true, successful cached-module
    /// deserialization via `caching_callback` may invoke the completion callback
    /// synchronously on the current stack (when allowed on the Isolate);
    /// otherwise completion is always deferred to a foreground task.
    pub unsafe fn Finish(
        this: *mut Self,
        caching_callback: *const __Cr_function_703b7<
            *const __policy_storage,
            *mut WasmStreaming_ModuleCachingInterface,
        >,
        can_finish_synchronously: bool,
    ) {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Finish\n".as_ptr(), rt::va!());
        }
        // {Finish} should not be called after {Finish} or {Abort}.
        // We check for those explicitly to understand failures like
        // https://crbug.com/462888125 better.
        let _cmp = base_CmpNEImpl_T_T_425_6be21(Self::kFinished, (*this).stream_state_);
        rt::check!(_cmp, V8_Fatal, c"StreamState::kFinished != stream_state_");
        let _cmp = base_CmpNEImpl_T_T_425_6be21(Self::kAborted, (*this).stream_state_);
        rt::check!(_cmp, V8_Fatal, c"StreamState::kAborted != stream_state_");
        // If {Finish} is called after {NotifyCompilationDiscarded}, this is probably
        // just unfortunate timing (the user navigating away while the stream
        // finishes).
        if (*this).stream_state_ == Self::kDiscarded {
            return;
        }
        // Do not update the stream state yet (to `kFinished`), as we will feed back
        // the wire bytes into `OnBytesReceived` if deserialization fails below.
        let _cmp = base_CmpEQImpl_T_T_424_cba87(Self::kReceivingBytes, (*this).stream_state_);
        rt::check!(_cmp, V8_Fatal, c"StreamState::kReceivingBytes == stream_state_");
        let _cmp = CmpEQImpl_bool_bool(
            op_eq::<StreamingProcessor, __Cr_default_delete_b7b17<StreamingProcessor>>(
                (*this).processor_,
                std::ptr::null_mut::<rt::c_void>(),
            ),
            !op_eq::<StreamingProcessor, __Cr_default_delete_b7b17<StreamingProcessor>>(
                (*this).failed_processor_,
                std::ptr::null_mut::<rt::c_void>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"processor_ == nullptr == failed_processor_ != nullptr");
        // If we just finished actual decoding and the byte stream ended too early,
        // the rest of this function should not see "ok()", so mark the failure now.
        // If we have cached compiled bytes, then actual decoding was skipped before,
        // so in that case we shouldn't report an error yet.
        if !(*this).has_compiled_module_bytes_
            && Self::ok(this)
            && !{
                let this_1 = (*this).state_.op_arrow() as *const StreamingDecoder_DecodingState;
                ((**(this_1 as *const *const StreamingDecoder_DecodingState_vtable)).is_finishing_allowed)(this_1)
            }
        {
            Self::Fail(this);
        }
        // Create a final copy of the overall wire bytes; this will finally be
        // transferred and stored in the NativeModule.
        let mut bytes_copy = UniqueArray::<u8, *const u8>::base_new_b2129();
        let _bytes_copy = rt::guard(&raw mut bytes_copy);
        let mut total_length: usize = 0;
        if !vector_JsType::empty(vector_vector_u8::back(&raw mut (*this).full_wire_bytes_)) {
            for bytes in rt::each(
                vector_vector_u8::begin(&raw mut (*this).full_wire_bytes_).__i_,
                vector_vector_u8::end(&raw mut (*this).full_wire_bytes_).__i_,
            ) {
                total_length = total_length.wrapping_add(vector_JsType::size(bytes));
            }
            if Self::ok(this) {
                // {DecodeSectionLength} enforces this with graceful error reporting.
                let _cmp = CmpLEImpl_usize_usize(total_length, max_module_size());
                rt::check!(_cmp, V8_Fatal, c"total_length <= max_module_size()");
            }
            let mut all_bytes = rt::room!(UniqueArray<u8, *mut u8>);
            UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(&raw mut all_bytes, total_length);
            let _all_bytes = rt::guard(&raw mut all_bytes);
            let mut ptr = UniqueArray::<u8, *mut u8>::begin(&raw const all_bytes);
            for bytes in rt::each(
                vector_vector_u8::begin(&raw mut (*this).full_wire_bytes_).__i_,
                vector_vector_u8::end(&raw mut (*this).full_wire_bytes_).__i_,
            ) {
                rt::memcpy(
                    ptr as *mut rt::c_void,
                    vector_JsType::data(bytes) as *const rt::c_void,
                    vector_JsType::size(bytes),
                );
                ptr = ptr.add(vector_JsType::size(bytes));
            }
            UniqueArray::<u8, *const u8>::base_op_assign_T_85_ede2f(&raw mut bytes_copy, &raw mut all_bytes);
        }
        // If we have a caching callback, then get the serialized module now via the
        // callback and try to deserialize it.
        if Self::ok(this)
            && __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::to_bool(
                caching_callback,
            )
        {
            // Check that the embedder did call `SetHasCompiledModuleBytes` before.
            if !(*this).has_compiled_module_bytes_ {
                rt::fatal!(V8_Fatal, c"When passing a caching callback, you should have called SetHasCompiledModuleBytes before to avoid compilation during streaming");
            }
            let mut caching_interface =
                StreamingDecoder_Finish_CachingInterface::new(this, &raw mut bytes_copy, can_finish_synchronously);
            // Call the embedder.
            __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_call_T_const_fdabb(caching_callback, &raw mut caching_interface.base);
            if caching_interface.did_deserialize {
                return;
            }
            // If we did not deserialize then `wire_bytes` still holds our owned copy.
            // The embedder did not provide a cached module or deserialization failed.
            // Restart decoding using |bytes_copy|.
            // Reset {full_wire_bytes} to a single empty vector.
            vector_vector_u8::assign(
                &raw mut (*this).full_wire_bytes_,
                initializer_list::<vector_JsType> {
                    __begin_: &rt::scoped([vector_JsType::new()]).0 as *const [vector_JsType; 1]
                        as *const vector_JsType,
                    __size_: 1,
                },
            );
            (*this).has_compiled_module_bytes_ = false;
            Self::OnBytesReceived(this, VectorOf_UniqueArray_const_u8_ref(&raw mut bytes_copy));
            // The decoder has received all wire bytes; fall through and finish.
        }
        // Update the stream state now to disallow further calls to {Finish} or
        // {Abort}.
        let _cmp = base_CmpEQImpl_T_T_424_cba87(Self::kReceivingBytes, (*this).stream_state_);
        rt::check!(_cmp, V8_Fatal, c"StreamState::kReceivingBytes == stream_state_");
        (*this).stream_state_ = Self::kFinished;
        if Self::ok(this)
            && !{
                let this_2 = (*this).state_.op_arrow() as *const StreamingDecoder_DecodingState;
                ((**(this_2 as *const *const StreamingDecoder_DecodingState_vtable)).is_finishing_allowed)(this_2)
            }
        {
            // The byte stream ended too early, we report an error.
            Self::Fail(this);
        }
        // Reset the processor field before calling {OnFinishedStream} so any
        // subsequent {Abort} while the foreground completion task is pending is a
        // no-op.
        let failed = !Self::ok(this);
        let mut processor = unique_ptr_StreamingProcessor::new(if failed {
            &raw mut (*this).failed_processor_
        } else {
            &raw mut (*this).processor_
        });
        let _processor = rt::guard(&raw mut processor);
        {
            rt::temp!(t_4, UniqueArray<u8, *const u8>);
            let this_3 = processor.op_arrow();
            ((**(this_3 as *const *const StreamingProcessor_vtable)).OnFinishedStream)(
                this_3,
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_4.p(), &raw mut bytes_copy);
                    t_4.live()
                },
                failed,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_Finish_CachingInterface_vtable {
    pub GetWireBytes: unsafe fn(*const StreamingDecoder_Finish_CachingInterface) -> __Cr_span_af3c9<u8, *const u8>,
    pub SetCachedCompiledModuleBytes:
        unsafe fn(*mut StreamingDecoder_Finish_CachingInterface, __Cr_span_af3c9<u8, *const u8>) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_Finish_CachingInterface {
    pub base: WasmStreaming_ModuleCachingInterface,
    pub decoder: *mut StreamingDecoder,
    pub wire_bytes: *mut UniqueArray<u8, *const u8>,
    pub can_finish_synchronously: bool,
    pub did_try_deserialization: bool,
    pub did_deserialize: bool,
}

pub static StreamingDecoder_Finish_CachingInterface_VTABLE: rt::Const<(
    rt::VTable<StreamingDecoder_Finish_CachingInterface_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_Finish_CachingInterface_vtable {
        GetWireBytes: StreamingDecoder_Finish_CachingInterface::GetWireBytes,
        SetCachedCompiledModuleBytes: StreamingDecoder_Finish_CachingInterface::SetCachedCompiledModuleBytes,
    },
},));

impl StreamingDecoder_Finish_CachingInterface {
    #[inline]
    pub unsafe fn new(
        decoder: *mut StreamingDecoder,
        wire_bytes: *mut UniqueArray<u8, *const u8>,
        can_finish_synchronously: bool,
    ) -> Self {
        let mut this = Self {
            base: WasmStreaming_ModuleCachingInterface::new(),
            decoder,
            wire_bytes,
            can_finish_synchronously,
            did_try_deserialization: false,
            did_deserialize: false,
        };
        this.base.vptr = &raw const StreamingDecoder_Finish_CachingInterface_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Public API:
    #[inline]
    pub unsafe fn GetWireBytes(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        __Cr_span_af3c9::<u8, *const u8>::new_UniqueArray_const_u8_ref((*this).wire_bytes)
    }

    #[inline]
    pub unsafe fn SetCachedCompiledModuleBytes(this: *mut Self, module_bytes: __Cr_span_af3c9<u8, *const u8>) -> bool {
        if (*this).did_try_deserialization {
            rt::fatal!(V8_Fatal, c"SetCachedCompiledModuleBytes can only be called once");
        }
        (*this).did_try_deserialization = true;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(StreamingDecoder::kReceivingBytes, (*(*this).decoder).stream_state_);
        rt::check!(_cmp, V8_Fatal, c"StreamState::kReceivingBytes == decoder->stream_state_");
        // Move {processor_} to a local variable and mark the stream as
        // {kFinished} before calling {Deserialize}. When
        // {can_finish_synchronously} is true, {Deserialize} can synchronously
        // finish compilation, invoke embedder callbacks (which may destroy the
        // embedder's {StreamingDecoder} reference), and destroy the
        // {AsyncCompileJob} (dropping its {StreamingDecoder} reference).
        (*(*this).decoder).stream_state_ = StreamingDecoder::kFinished;
        let mut processor = unique_ptr_StreamingProcessor::new(&raw mut (*(*this).decoder).processor_);
        let _processor = rt::guard(&raw mut processor);
        let this_1 = processor.op_arrow();
        (*this).did_deserialize = ((**(this_1 as *const *const StreamingProcessor_vtable)).Deserialize)(
            this_1,
            VectorOf_span_const_u8_ref(module_bytes),
            (*this).wire_bytes,
            (*this).can_finish_synchronously,
        );
        if !(*this).did_deserialize {
            // Deserialization failed; restore {processor_} and {stream_state_}
            // so {Finish} can fall back to decoding and compiling the wire bytes.
            let _cmp = base_CmpEQImpl_T_T_424_cba87(StreamingDecoder::kFinished, (*(*this).decoder).stream_state_);
            rt::check!(_cmp, V8_Fatal, c"StreamState::kFinished == decoder->stream_state_");
            unique_ptr_StreamingProcessor::op_assign_unique_ptr_StreamingProcessor_ref(
                &raw mut (*(*this).decoder).processor_,
                &raw mut processor,
            );
            (*(*this).decoder).stream_state_ = StreamingDecoder::kReceivingBytes;
        }
        (*this).did_deserialize
    }
}

impl StreamingDecoder {
    pub unsafe fn Abort(this: *mut Self) {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Abort\n".as_ptr(), rt::va!());
        }
        // {Abort} is safe to happen in pretty much any state.
        (*this).stream_state_ = Self::kAborted;
        if !(*this).processor_.to_bool() && !(*this).failed_processor_.to_bool() {
            return;
        }
        Self::Fail(this);
        let this_1 = (*this).failed_processor_.op_arrow();
        ((**(this_1 as *const *const StreamingProcessor_vtable)).OnAbort)(this_1);
        unique_ptr_StreamingProcessor::reset_StreamingProcessor_ptr(
            &raw mut (*this).failed_processor_,
            std::ptr::null_mut::<StreamingProcessor>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMoreFunctionsCanBeSerializedCallback {
    pub base: CompilationEventCallback,
    pub native_module_: weak_ptr<NativeModule>,
    pub callback_: __Cr_function_fn_7a52a,
    pub cache_count_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMoreFunctionsCanBeSerializedCallback_vtable {
    pub destroy: unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback),
    pub delete: unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback),
    pub call: unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback, CompilationEvent),
    pub release_after_final_event:
        unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback) -> CompilationEventCallback_ReleaseAfterFinalEvent,
}

pub static CallMoreFunctionsCanBeSerializedCallback_VTABLE: rt::Const<(
    rt::VTable<CallMoreFunctionsCanBeSerializedCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallMoreFunctionsCanBeSerializedCallback_vtable {
        destroy: CallMoreFunctionsCanBeSerializedCallback::dtor,
        delete: |p0| unsafe {
            CallMoreFunctionsCanBeSerializedCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        call: CallMoreFunctionsCanBeSerializedCallback::call,
        release_after_final_event: CallMoreFunctionsCanBeSerializedCallback::release_after_final_event,
    },
},));

impl CallMoreFunctionsCanBeSerializedCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CallMoreFunctionsCanBeSerializedCallback_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_7a52a::__Cr_dtor_3bcba(&raw mut (*this).callback_);
        weak_ptr::<NativeModule>::dtor(&raw mut (*this).native_module_);
        CompilationEventCallback::dtor(this as *mut CompilationEventCallback);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut native_module: weak_ptr<NativeModule>,
        callback: *mut __Cr_function_fn_7a52a,
    ) {
        let _native_module = rt::guard(&raw mut native_module);
        *(this as *mut CompilationEventCallback) = CompilationEventCallback::new();
        (*this).base.vptr = &raw const CallMoreFunctionsCanBeSerializedCallback_VTABLE.0.0.slots as *const rt::Table;
        (*this).native_module_ = weak_ptr::<NativeModule>::__Cr_new_T_c68df(&raw mut native_module);
        (*this).callback_ = __Cr_function_fn_7a52a::__Cr_new_function_fn_ref_c3a29(callback);
        (*this).cache_count_ = 0;
        // As a baseline we also count the modules that could be cached but
        // never reach the threshold.
        {
            let mut module = weak_ptr::<NativeModule>::lock(&raw const (*this).native_module_);
            let _module = rt::guard(&raw mut module);
            if module.__Cr_to_bool_const_8afed() {
                DelayedCounterUpdates::AddSample(
                    NativeModule::counter_updates(module.op_arrow()),
                    rt::MemberFn::new(Counters::wasm_cache_count as unsafe fn(*mut Counters) -> *mut Histogram),
                    0,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, event: CompilationEvent) {
        if event != compilation_event::kFinishedCompilationChunk {
            return;
        }
        // If the native module is still alive, get back a shared ptr and call the
        // callback.
        {
            let mut native_module = weak_ptr::<NativeModule>::lock(&raw const (*this).native_module_);
            let _native_module = rt::guard(&raw mut native_module);
            if native_module.__Cr_to_bool_const_8afed() {
                DelayedCounterUpdates::AddSample(
                    NativeModule::counter_updates(native_module.op_arrow()),
                    rt::MemberFn::new(Counters::wasm_cache_count as unsafe fn(*mut Counters) -> *mut Histogram),
                    {
                        (*this).cache_count_ = (*this).cache_count_.wrapping_add(1);
                        (*this).cache_count_
                    },
                );
                __Cr_function_fn_7a52a::__Cr_call_T_const_fdabb(&raw const (*this).callback_, &raw const native_module);
            }
        }
    }

    #[inline]
    pub unsafe fn release_after_final_event(this: *mut Self) -> CompilationEventCallback_ReleaseAfterFinalEvent {
        CompilationEventCallback::kKeepAfterFinalEvent
    }
}

impl StreamingDecoder {
    pub unsafe fn NotifyNativeModuleCreated(
        this: *mut Self,
        native_module: *const shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        if !__Cr_function_fn_7a52a::to_bool(&raw const (*this).more_functions_can_be_serialized_callback_) {
            return;
        }
        let comp_state = NativeModule::compilation_state((*native_module).op_arrow());
        CompilationState::AddCallback(
            comp_state,
            unique_ptr_CompilationEventCallback::__Cr_new_T_192_5224d::<CallMoreFunctionsCanBeSerializedCallback>(
                &mut rt::scoped(make_unique_ffc0(
                    *native_module,
                    &raw mut (*this).more_functions_can_be_serialized_callback_,
                ))
                .0,
            ),
        );
        __Cr_function_fn_7a52a::__Cr_op_assign_mutrtcvoid_13af4(
            &raw mut (*this).more_functions_can_be_serialized_callback_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl StreamingDecoder_DecodeVarInt32 {
    pub unsafe fn ReadBytes(this: *mut Self, streaming: *mut StreamingDecoder, bytes: base_Vector_d161b<u8>) -> usize {
        let mut buf: base_Vector_02473<u8> = Self::buffer(this);
        let remaining_buf =
            buf.op_add(StreamingDecoder_DecodingState::offset(this as *const StreamingDecoder_DecodingState));
        let mut new_bytes = bytes.size().min(remaining_buf.size());
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"ReadBytes of a VarInt\n".as_ptr(), rt::va!());
        }
        rt::memcpy(remaining_buf.begin() as *mut rt::c_void, bytes.front() as *const rt::c_void, new_bytes);
        base_Vector_02473::<u8>::Truncate(
            &raw mut buf,
            StreamingDecoder_DecodingState::offset(this as *const StreamingDecoder_DecodingState)
                .wrapping_add(new_bytes),
        );
        rt::local!(decoder, Decoder);
        Decoder::ctor(
            decoder,
            buf.to_Vector_const_u8_u8(),
            StreamingDecoder::module_offset(streaming).wrapping_sub(StreamingDecoder_DecodingState::offset(
                this as *const StreamingDecoder_DecodingState,
            ) as u32),
        );
        let _decoder = rt::guard(decoder);
        (*this).value_ = Decoder::consume_u32v(decoder, (*this).field_name_) as usize;
        if Decoder::failed(decoder) {
            if new_bytes == remaining_buf.size() {
                // We only report an error if we read all bytes.
                StreamingDecoder::Fail(streaming);
            }
            StreamingDecoder_DecodingState::set_offset(
                this as *mut StreamingDecoder_DecodingState,
                StreamingDecoder_DecodingState::offset(this as *const StreamingDecoder_DecodingState)
                    .wrapping_add(new_bytes),
            );
            return new_bytes;
        }
        // The number of bytes we actually needed to read.
        (*this).bytes_consumed_ = rt::ptr_diff(Decoder::pc(decoder), buf.begin()) as usize;
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"  ==> %zu bytes consumed\n".as_ptr(), rt::va!((*this).bytes_consumed_));
        }
        // We read all the bytes we needed.
        new_bytes = (*this)
            .bytes_consumed_
            .wrapping_sub(StreamingDecoder_DecodingState::offset(this as *const StreamingDecoder_DecodingState));
        // Set the offset to the buffer size to signal that we are at the end of this
        // section.
        StreamingDecoder_DecodingState::set_offset(
            this as *mut StreamingDecoder_DecodingState,
            Self::buffer(this).size(),
        );
        new_bytes
    }

    pub unsafe fn Next(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr_DecodingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if (*this).value_ > (*this).max_value_ {
            return StreamingDecoder::ToErrorState(streaming);
        }
        ((**(this as *const *const StreamingDecoder_DecodeVarInt32_vtable)).NextWithValue)(this, streaming)
    }
}

impl StreamingDecoder_DecodeModuleHeader {
    pub unsafe fn Next(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"DecodeModuleHeader\n".as_ptr(), rt::va!());
        }
        StreamingDecoder::ProcessModuleHeader(streaming);
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr_DecodingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeSectionID>(
            &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeSectionID>(
                StreamingDecoder_DecodeSectionID::new(StreamingDecoder::module_offset(streaming)),
            ))
            .0,
        )
    }
}

impl StreamingDecoder_DecodeSectionID {
    pub unsafe fn Next(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(
                c"DecodeSectionID: %u (%s)\n".as_ptr(),
                rt::va!((*this).id_ as i32, SectionName((*this).id_ as SectionCode)),
            );
        }
        if !IsValidSectionCode((*this).id_) {
            return StreamingDecoder::ToErrorState(streaming);
        }
        if (*this).id_ as i32 == kCodeSectionCode as i32 {
            // Explicitly check for multiple code sections as module decoder never
            // sees the code section and hence cannot track this section.
            if (*streaming).code_section_processed_ {
                return StreamingDecoder::ToErrorState(streaming);
            }
            (*streaming).code_section_processed_ = true;
        }
        unique_ptr_DecodingState::new_f177(
            &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeSectionLength>(
                StreamingDecoder_DecodeSectionLength::new((*this).id_, (*this).module_offset_),
            ))
            .0,
        )
    }
}

impl StreamingDecoder_DecodeSectionLength {
    pub unsafe fn NextWithValue(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"DecodeSectionLength(%zu)\n".as_ptr(), rt::va!((*this).base.value_));
        }
        // Check if this section fits into the overall module length limit.
        // Note: {this->module_offset_} is the position of the section ID byte,
        // {streaming->module_offset_} is the start of the section's payload (i.e.
        // right after the just-decoded section length varint).
        // The latter can already exceed the max module size, when the previous
        // section barely fit into it, and this new section's ID or length crossed
        // the threshold.
        let payload_start = StreamingDecoder::module_offset(streaming);
        let max_size = max_module_size();
        if payload_start as usize > max_size || max_size.wrapping_sub(payload_start as usize) < (*this).base.value_ {
            return StreamingDecoder::ToErrorState(streaming);
        }
        let buf = StreamingDecoder::CreateNewBuffer(
            streaming,
            (*this).module_offset_,
            (*this).section_id_,
            (*this).base.value_,
            StreamingDecoder_DecodeVarInt32::buffer(this as *mut StreamingDecoder_DecodeVarInt32)
                .SubVector(0, (*this).base.bytes_consumed_)
                .to_Vector_const_u8_u8(),
        );
        if (*this).base.value_ == 0 {
            if (*this).section_id_ as i32 == kCodeSectionCode as i32 {
                return StreamingDecoder::ToErrorState(streaming);
            }
            // Process section without payload as well, to enforce section order and
            // other feature checks specific to each individual section.
            StreamingDecoder::ProcessSection(streaming, buf);
            if !StreamingDecoder::ok(streaming) {
                return unique_ptr_DecodingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            // There is no payload, we go to the next section immediately.
            return unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeSectionID>(
                &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeSectionID>(
                    StreamingDecoder_DecodeSectionID::new((*streaming).module_offset_),
                ))
                .0,
            );
        }
        if (*this).section_id_ as i32 == kCodeSectionCode as i32 {
            // We reached the code section. All functions of the code section are put
            // into the same SectionBuffer.
            return unique_ptr_DecodingState::new_b6c1(
                &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeNumberOfFunctions>(
                    StreamingDecoder_DecodeNumberOfFunctions::new(buf),
                ))
                .0,
            );
        }
        unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeSectionPayload>(
            &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeSectionPayload>(
                StreamingDecoder_DecodeSectionPayload::new(buf),
            ))
            .0,
        )
    }
}

impl StreamingDecoder_DecodeSectionPayload {
    pub unsafe fn Next(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"DecodeSectionPayload\n".as_ptr(), rt::va!());
        }
        StreamingDecoder::ProcessSection(streaming, (*this).section_buffer_);
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr_DecodingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeSectionID>(
            &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeSectionID>(
                StreamingDecoder_DecodeSectionID::new(StreamingDecoder::module_offset(streaming)),
            ))
            .0,
        )
    }
}

impl StreamingDecoder_DecodeNumberOfFunctions {
    pub unsafe fn NextWithValue(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"DecodeNumberOfFunctions(%zu)\n".as_ptr(), rt::va!((*this).base.value_));
        }
        // Copy the bytes we read into the section buffer.
        let payload_buf = StreamingDecoder_SectionBuffer::payload((*this).section_buffer_);
        if payload_buf.size() < (*this).base.bytes_consumed_ {
            return StreamingDecoder::ToErrorState(streaming);
        }
        rt::memcpy(
            payload_buf.begin() as *mut rt::c_void,
            StreamingDecoder_DecodeVarInt32::buffer(this as *mut StreamingDecoder_DecodeVarInt32).begin()
                as *const rt::c_void,
            (*this).base.bytes_consumed_,
        );
        let code_section_start = (StreamingDecoder_SectionBuffer::module_offset((*this).section_buffer_) as usize)
            .wrapping_add(StreamingDecoder_SectionBuffer::payload_offset((*this).section_buffer_));
        let code_section_len = payload_buf.size();
        StreamingDecoder::StartCodeSection(
            streaming,
            (*this).base.value_ as i32,
            shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_T_407_d4e4d::<StreamingDecoder_SectionBuffer>(
                *vector_shared_ptr_SectionBuffer::back(&raw mut (*streaming).section_buffers_),
            ),
            code_section_start,
            code_section_len,
        );
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr_DecodingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // {value} is the number of functions.
        if (*this).base.value_ == 0 {
            if payload_buf.size() != (*this).base.bytes_consumed_ {
                return StreamingDecoder::ToErrorState(streaming);
            }
            return unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeSectionID>(
                &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeSectionID>(
                    StreamingDecoder_DecodeSectionID::new(StreamingDecoder::module_offset(streaming)),
                ))
                .0,
            );
        }
        unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeFunctionLength>(
            &mut rt::scoped(make_unique_DecodeFunctionLength_0(
                (*this).section_buffer_,
                StreamingDecoder_SectionBuffer::payload_offset((*this).section_buffer_)
                    .wrapping_add((*this).base.bytes_consumed_),
                (*this).base.value_,
            ))
            .0,
        )
    }
}

impl StreamingDecoder_DecodeFunctionLength {
    pub unsafe fn NextWithValue(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"DecodeFunctionLength(%zu)\n".as_ptr(), rt::va!((*this).base.value_));
        }
        // Copy the bytes we consumed into the section buffer.
        let fun_length_buffer =
            StreamingDecoder_SectionBuffer::bytes((*this).section_buffer_).op_add((*this).buffer_offset_);
        if fun_length_buffer.size() < (*this).base.bytes_consumed_ {
            return StreamingDecoder::ToErrorState(streaming);
        }
        rt::memcpy(
            fun_length_buffer.begin() as *mut rt::c_void,
            StreamingDecoder_DecodeVarInt32::buffer(this as *mut StreamingDecoder_DecodeVarInt32).begin()
                as *const rt::c_void,
            (*this).base.bytes_consumed_,
        );
        // {value} is the length of the function.
        if (*this).base.value_ == 0 {
            return StreamingDecoder::ToErrorState(streaming);
        }
        if (*this).buffer_offset_.wrapping_add((*this).base.bytes_consumed_).wrapping_add((*this).base.value_)
            > StreamingDecoder_SectionBuffer::length((*this).section_buffer_)
        {
            return StreamingDecoder::ToErrorState(streaming);
        }
        unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeFunctionBody>(
            &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeFunctionBody>(
                StreamingDecoder_DecodeFunctionBody::new(
                    (*this).section_buffer_,
                    (*this).buffer_offset_.wrapping_add((*this).base.bytes_consumed_),
                    (*this).base.value_,
                    (*this).num_remaining_functions_,
                    StreamingDecoder::module_offset(streaming),
                ),
            ))
            .0,
        )
    }
}

impl StreamingDecoder_DecodeFunctionBody {
    pub unsafe fn Next(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr_DecodingState {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"DecodeFunctionBody\n".as_ptr(), rt::va!());
        }
        StreamingDecoder::ProcessFunctionBody(
            streaming,
            Self::buffer(this).to_Vector_const_u8_u8(),
            (*this).module_offset_,
        );
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr_DecodingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let end_offset = (*this).buffer_offset_.wrapping_add((*this).function_body_length_);
        if (*this).num_remaining_functions_ > 0 {
            return unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeFunctionLength>(
                &mut rt::scoped(make_unique_DecodeFunctionLength_0(
                    (*this).section_buffer_,
                    end_offset,
                    (*this).num_remaining_functions_,
                ))
                .0,
            );
        }
        // We just read the last function body. Continue with the next section.
        if end_offset != StreamingDecoder_SectionBuffer::length((*this).section_buffer_) {
            return StreamingDecoder::ToErrorState(streaming);
        }
        unique_ptr_DecodingState::__Cr_new_T_192_5224d::<StreamingDecoder_DecodeSectionID>(
            &mut rt::scoped(make_unique_T_712::<StreamingDecoder_DecodeSectionID>(
                StreamingDecoder_DecodeSectionID::new(StreamingDecoder::module_offset(streaming)),
            ))
            .0,
        )
    }
}

impl StreamingDecoder {
    pub unsafe fn ctor(this: *mut Self, mut processor: unique_ptr_StreamingProcessor) {
        let _processor = rt::guard(&raw mut processor);
        (*this).vptr = &raw const StreamingDecoder_VTABLE.0.0.slots as *const rt::Table;
        (*this).stream_state_ = Self::kReceivingBytes;
        (*this).processor_ = unique_ptr_StreamingProcessor::new(&raw mut processor);
        (*this).failed_processor_ = unique_ptr_StreamingProcessor::new_157();
        (*this).state_ = unique_ptr_DecodingState::new_165(rt::new_at(
            rt::operator_new(size_of::<StreamingDecoder_DecodeModuleHeader>())
                as *mut StreamingDecoder_DecodeModuleHeader,
            StreamingDecoder_DecodeModuleHeader::new(),
        ) as *mut StreamingDecoder_DecodingState);
        (*this).section_buffers_ = vector_shared_ptr_SectionBuffer::new();
        (*this).code_section_processed_ = false;
        (*this).module_offset_ = 0;
        vector_vector_u8::__Cr_ctor_T_721cd(
            &raw mut (*this).full_wire_bytes_,
            initializer_list::<vector_JsType> {
                __begin_: &rt::scoped([vector_JsType::new()]).0 as *const [vector_JsType; 1] as *const vector_JsType,
                __size_: 1,
            },
        );
        (*this).has_compiled_module_bytes_ = false;
        (*this).url_ = make_shared_string_0();
        (*this).more_functions_can_be_serialized_callback_ = __Cr_function_fn_7a52a::__Cr_new_4563b();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const StreamingDecoder_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_7a52a::__Cr_dtor_3bcba(&raw mut (*this).more_functions_can_be_serialized_callback_);
        shared_ptr::<string, *mut string>::dtor(&raw mut (*this).url_);
        vector_vector_u8::__Cr_dtor_ac359(&raw mut (*this).full_wire_bytes_);
        vector_shared_ptr_SectionBuffer::__Cr_dtor_9a447(&raw mut (*this).section_buffers_);
        unique_ptr_DecodingState::__Cr_dtor_80b13(&raw mut (*this).state_);
        unique_ptr_StreamingProcessor::__Cr_dtor_0c6e6(&raw mut (*this).failed_processor_);
        unique_ptr_StreamingProcessor::__Cr_dtor_0c6e6(&raw mut (*this).processor_);
    }

    /// Initialize anything isolate-specific in this decoder. This can happen late
    /// (after passing in bytes already), but must happen before calling `Finish`.
    pub unsafe fn InitializeIsolateSpecificInfo(this: *mut Self, isolate: *mut Isolate) {
        let failed = !Self::ok(this);
        let processor: *mut StreamingProcessor =
            if failed { (*this).failed_processor_.get() } else { (*this).processor_.get() };
        ((**(processor as *const *const StreamingProcessor_vtable)).InitializeIsolateSpecificInfo)(processor, isolate);
    }

    pub unsafe fn SetHasCompiledModuleBytes(this: *mut Self) {
        let has_wire_bytes = vector_vector_u8::size(&raw const (*this).full_wire_bytes_) > 1
            || (vector_vector_u8::size(&raw const (*this).full_wire_bytes_) == 1
                && !vector_JsType::empty(vector_vector_u8::op_index(&raw mut (*this).full_wire_bytes_, 0)));
        if has_wire_bytes {
            rt::fatal!(V8_Fatal, c"SetHasCompiledModuleBytes has to be called before OnBytesReceived");
        }
        (*this).has_compiled_module_bytes_ = true;
    }

    /// Creates a buffer for the next section of the module.
    pub unsafe fn CreateNewBuffer(
        this: *mut Self,
        module_offset: u32,
        section_id: u8,
        length: usize,
        length_bytes: base_Vector_d161b<u8>,
    ) -> *mut StreamingDecoder_SectionBuffer {
        // Section buffers are allocated in the same order they appear in the module,
        // they will be processed and later on concatenated in that same order.
        vector_shared_ptr_SectionBuffer::__Cr_emplace_back_T_1091_0c095(
            &raw mut (*this).section_buffers_,
            &mut rt::scoped(make_shared_SectionBuffer_2de4(module_offset, section_id, length, length_bytes)).0,
        );
        (*vector_shared_ptr_SectionBuffer::back(&raw mut (*this).section_buffers_)).get()
    }

    pub unsafe fn ToErrorState(this: *mut Self) -> unique_ptr_DecodingState {
        Self::Fail(this);
        unique_ptr_DecodingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    pub unsafe fn ProcessModuleHeader(this: *mut Self) {
        if !Self::ok(this) {
            return;
        }
        let this_1 = (*this).processor_.op_arrow();
        if !((**(this_1 as *const *const StreamingProcessor_vtable)).ProcessModuleHeader)(
            this_1,
            ({
                let this_2 = (*this).state_.op_arrow();
                ((**(this_2 as *const *const StreamingDecoder_DecodingState_vtable)).buffer)(this_2)
            })
            .to_Vector_const_u8_u8(),
        ) {
            Self::Fail(this);
        }
    }

    pub unsafe fn ProcessSection(this: *mut Self, buffer: *mut StreamingDecoder_SectionBuffer) {
        if !Self::ok(this) {
            return;
        }
        let this_1 = (*this).processor_.op_arrow();
        if !((**(this_1 as *const *const StreamingProcessor_vtable)).ProcessSection)(
            this_1,
            StreamingDecoder_SectionBuffer::section_code(buffer),
            StreamingDecoder_SectionBuffer::payload(buffer).to_Vector_const_u8_u8(),
            StreamingDecoder_SectionBuffer::module_offset(buffer)
                .wrapping_add(StreamingDecoder_SectionBuffer::payload_offset(buffer) as u32),
        ) {
            Self::Fail(this);
        }
    }

    pub unsafe fn StartCodeSection(
        this: *mut Self,
        num_functions: i32,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage, *mut WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        if !Self::ok(this) {
            return;
        }
        // The offset passed to {ProcessCodeSectionHeader} is an error offset and
        // not the start offset of a buffer. Therefore we need the -1 here.
        let this_1 = (*this).processor_.op_arrow();
        if !((**(this_1 as *const *const StreamingProcessor_vtable)).ProcessCodeSectionHeader)(
            this_1,
            num_functions,
            Self::module_offset(this).wrapping_sub(1),
            shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_T_8c1f9(&raw mut wire_bytes_storage),
            code_section_start,
            code_section_length,
        ) {
            Self::Fail(this);
        }
    }

    pub unsafe fn ProcessFunctionBody(this: *mut Self, bytes: base_Vector_d161b<u8>, module_offset: u32) {
        if !Self::ok(this) {
            return;
        }
        let this_1 = (*this).processor_.op_arrow();
        if !((**(this_1 as *const *const StreamingProcessor_vtable)).ProcessFunctionBody)(this_1, bytes, module_offset)
        {
            Self::Fail(this);
        }
    }

    pub unsafe fn Fail(this: *mut Self) {
        // {Fail} is called as part of {Finish} and {Abort}, so we can be in any
        // state. But we must still have a processor, i.e.  {Abort} or {Finish} have
        // not completed yet.
        if !op_eq::<StreamingProcessor, __Cr_default_delete_b7b17<StreamingProcessor>>(
            (*this).processor_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            unique_ptr_StreamingProcessor::op_assign_unique_ptr_StreamingProcessor_ref(
                &raw mut (*this).failed_processor_,
                &raw mut (*this).processor_,
            );
        }
    }

    /// Notify the StreamingDecoder that the job is finished and the
    /// StreamingProcessor should not be called anymore.
    pub unsafe fn NotifyCompilationStopped(this: *mut Self) {
        // This is safe to happen in pretty much any state.
        // Update `kReceivingBytes` to `kDiscarded`, but keep `kAborted` or
        // `kFinished`.
        if (*this).stream_state_ == Self::kReceivingBytes {
            (*this).stream_state_ = Self::kDiscarded;
        }
        let active_processor: *mut unique_ptr_StreamingProcessor =
            if (*this).processor_.to_bool() { &raw mut (*this).processor_ } else { &raw mut (*this).failed_processor_ };
        unique_ptr_StreamingProcessor::reset_StreamingProcessor_ptr(
            active_processor,
            std::ptr::null_mut::<StreamingProcessor>(),
        );
    }

    pub unsafe fn Create(mut processor: unique_ptr_StreamingProcessor) -> unique_ptr_StreamingDecoder {
        let _processor = rt::guard(&raw mut processor);
        make_unique_StreamingDecoder_65a8(&raw mut processor)
    }
}

/// This class is an interface for the StreamingDecoder to start the processing
/// of the incoming module bytes. The StreamingDecoder will call the methods
/// of the StreamingProcessor as the corresponding parts of the module are
/// decoded.
///
/// In the case of asynchronous streaming compilation, the
/// {AsyncStreamingProcessor} (in module-compiler.cc) is used to connect the
/// decoder to an {AsyncCompileJob}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingProcessor_vtable {
    pub destroy: unsafe fn(*mut StreamingProcessor),
    pub delete: unsafe fn(*mut StreamingProcessor),
    pub InitializeIsolateSpecificInfo: unsafe fn(*mut StreamingProcessor, *mut Isolate),
    pub ProcessModuleHeader: unsafe fn(*mut StreamingProcessor, base_Vector_d161b<u8>) -> bool,
    pub ProcessSection: unsafe fn(*mut StreamingProcessor, SectionCode, base_Vector_d161b<u8>, u32) -> bool,
    pub ProcessCodeSectionHeader: unsafe fn(
        *mut StreamingProcessor,
        i32,
        u32,
        shared_ptr<WireBytesStorage, *mut WireBytesStorage>,
        usize,
        usize,
    ) -> bool,
    pub ProcessFunctionBody: unsafe fn(*mut StreamingProcessor, base_Vector_d161b<u8>, u32) -> bool,
    pub OnFinishedChunk: unsafe fn(*mut StreamingProcessor),
    pub OnFinishedStream: unsafe fn(*mut StreamingProcessor, *mut UniqueArray<u8, *const u8>, bool),
    pub OnAbort: unsafe fn(*mut StreamingProcessor),
    pub Deserialize:
        unsafe fn(*mut StreamingProcessor, base_Vector_d161b<u8>, *mut UniqueArray<u8, *const u8>, bool) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingProcessor {
    pub vptr: *const rt::Table,
}

pub static StreamingProcessor_VTABLE: rt::Const<(rt::VTable<StreamingProcessor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingProcessor_vtable {
            destroy: StreamingProcessor::dtor,
            delete: |p0| unsafe {
                StreamingProcessor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            InitializeIsolateSpecificInfo: |p0, p1| rt::pure_virtual(),
            ProcessModuleHeader: |p0, p1| rt::pure_virtual(),
            ProcessSection: |p0, p1, p2, p3| rt::pure_virtual(),
            ProcessCodeSectionHeader: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            ProcessFunctionBody: |p0, p1, p2| rt::pure_virtual(),
            OnFinishedChunk: |p0| rt::pure_virtual(),
            OnFinishedStream: |p0, p1, p2| rt::pure_virtual(),
            OnAbort: |p0| rt::pure_virtual(),
            Deserialize: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl StreamingProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const StreamingProcessor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// The StreamingDecoder takes a sequence of byte arrays, each received by a call
/// of {OnBytesReceived}, and extracts the bytes which belong to section payloads
/// and function bodies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder_vtable {
    pub destroy: unsafe fn(*mut StreamingDecoder),
    pub delete: unsafe fn(*mut StreamingDecoder),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder {
    pub vptr: *const rt::Table,
    pub stream_state_: StreamingDecoder_StreamState,
    pub processor_: unique_ptr_StreamingProcessor,
    pub failed_processor_: unique_ptr_StreamingProcessor,
    pub state_: unique_ptr_DecodingState,
    pub section_buffers_: vector_shared_ptr_SectionBuffer,
    pub code_section_processed_: bool,
    pub module_offset_: u32,
    pub full_wire_bytes_: vector_vector_u8,
    pub has_compiled_module_bytes_: bool,
    pub url_: shared_ptr<string, *mut string>,
    pub more_functions_can_be_serialized_callback_: __Cr_function_fn_7a52a,
}

pub static StreamingDecoder_VTABLE: rt::Const<(rt::VTable<StreamingDecoder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoder_vtable {
        destroy: StreamingDecoder::dtor,
        delete: |p0| unsafe {
            StreamingDecoder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl StreamingDecoder {
    #[inline]
    pub unsafe fn SetMoreFunctionsCanBeSerializedCallback(this: *mut Self, callback: *mut __Cr_function_fn_7a52a) {
        __Cr_function_fn_7a52a::__Cr_op_assign_function_fn_ref_8b806(
            &raw mut (*this).more_functions_can_be_serialized_callback_,
            callback,
        );
    }

    #[inline]
    pub unsafe fn url(this: *const Self) -> *const string { (*this).url_.op_deref() }

    #[inline]
    pub unsafe fn shared_url(this: *const Self) -> shared_ptr<string, *const string> {
        shared_ptr::<string, *const string>::__Cr_new_T_407_63fd7((*this).url_)
    }

    #[inline]
    pub unsafe fn SetUrl(this: *mut Self, url: basic_string_view<i8, char_traits_i8>) {
        // We shouldn't modify {url_} while it is being read. The API contract
        // hence states that {SetUrl()} must be called early.
        // Enforcing this with a CHECK is possibly racy when an attacker with an
        // in-sandbox corruption primitive performs a swapping attack. If that
        // becomes a problem, we can add a lock. As an attack mitigation, a CHECK
        // that fails most of the time is probably good enough.
        let _cmp = base_CmpEQImpl_T_T_424_cba87((*this).stream_state_, Self::kReceivingBytes);
        rt::check!(_cmp, V8_Fatal, c"stream_state_ == kReceivingBytes");
        string::assign_string_view_0((*this).url_.op_arrow(), url);
        // Safely crash if a race did happen:
        let _cmp = base_CmpEQImpl_T_T_424_cba87((*this).stream_state_, Self::kReceivingBytes);
        rt::check!(_cmp, V8_Fatal, c"stream_state_ == kReceivingBytes");
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool {
        !op_eq::<StreamingProcessor, __Cr_default_delete_b7b17<StreamingProcessor>>(
            (*this).processor_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn module_offset(this: *const Self) -> u32 { (*this).module_offset_ }
}

pub type StreamingDecoder_StreamState = u32;
impl StreamingDecoder {
    pub const kReceivingBytes: StreamingDecoder_StreamState = 0;
    pub const kAborted: StreamingDecoder_StreamState = 1;
    pub const kFinished: StreamingDecoder_StreamState = 2;
    pub const kDiscarded: StreamingDecoder_StreamState = 3;
}
