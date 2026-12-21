// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/streaming-decoder.cc, src/wasm/streaming-decoder.h

use std::ptr;
use crate::include::v8_internal::KB;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    NewWithIsolateAndState, allocator, default_delete, eq_unique_ptr, make_shared, make_shared_with_4_args,
    make_unique, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::optional_3;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorSectionBuffer, VectorU8Vector, vector};
use crate::src::base::logging::{check_eq, check_le, fatal, v8_fatal};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, array_vector, vector_of, vector_of_u8, vector_of_unique_array, vector_of_with_size};
use crate::src::copies::lib::memory::{
    make_unique_decode_function_length, make_unique_with_args_call_more_functions_can_be_serialized_callback,
    make_unique_with_args_streaming_decoder,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::utils::utils::printf;
use crate::src::wasm::compilation_environment::{
    CompilationEvent, CompilationEventCallback, ReleaseAfterFinalEvent, WireBytesStorage,
};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::leb_helper::MAX_VAR_INT32_SIZE;
use crate::src::wasm::module_decoder::{is_valid_section_code, section_name};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{CODE_SECTION_CODE, SectionCode};
use crate::src::wasm::wasm_engine::max_module_size;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_FUNCTION_SIZE;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WireBytesRef};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_INT};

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
pub struct StreamingProcessor {
    pub vptr: Ptr<rt::Table>,
}

impl StreamingProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(STREAMING_PROCESSOR_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Initialize anything isolate-specific in this processor. This can happen
    /// late (after passing in bytes already), but must happen before calling
    /// `finish`.
    #[inline(always)]
    pub unsafe fn initialize_isolate_specific_info(&self, p1: Ptr<Isolate>) {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).initialize_isolate_specific_info)(self.p().raw(), p1.raw())
    }

    /// Process the first 8 bytes of a WebAssembly module. Returns true if the
    /// processing finished successfully and the decoding should continue.
    #[inline(always)]
    pub unsafe fn process_module_header(&self, bytes: Vector<u8>) -> bool {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).process_module_header)(self.p().raw(), bytes)
    }

    /// Process all sections but the code section. Returns true if the processing
    /// finished successfully and the decoding should continue.
    #[inline(always)]
    pub unsafe fn process_section(&self, section_code: SectionCode, bytes: Vector<u8>, offset: u32) -> bool {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).process_section)(
            self.p().raw(),
            section_code,
            bytes,
            offset,
        )
    }

    /// Process the start of the code section. Returns true if the processing
    /// finished successfully and the decoding should continue.
    #[inline(always)]
    pub unsafe fn process_code_section_header(
        &self,
        num_functions: i32,
        offset: u32,
        p3: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) -> bool {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).process_code_section_header)(
            self.p().raw(),
            num_functions,
            offset,
            p3,
            code_section_start,
            code_section_length,
        )
    }

    /// Process a function body. Returns true if the processing finished
    /// successfully and the decoding should continue.
    #[inline(always)]
    pub unsafe fn process_function_body(&self, bytes: Vector<u8>, offset: u32) -> bool {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).process_function_body)(self.p().raw(), bytes, offset)
    }

    /// Report the end of a chunk.
    #[inline(always)]
    pub unsafe fn on_finished_chunk(&self) {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).on_finished_chunk)(self.p().raw())
    }

    /// Report the end of the stream. This will be called even after an error has
    /// been detected. In any case, the parameter is the total received bytes.
    #[inline(always)]
    pub unsafe fn on_finished_stream(&self, bytes: Ptr<UniqueArray<u8>>, after_error: bool) {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).on_finished_stream)(
            self.p().raw(),
            bytes.raw(),
            after_error,
        )
    }

    /// Report the abortion of the stream.
    #[inline(always)]
    pub unsafe fn on_abort(&self) { ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).on_abort)(self.p().raw()) }

    /// Attempt to deserialize the module. Supports embedder caching.
    /// On successful deserialization, ownership of the `wire_bytes` vector is
    /// taken over by the deserialized module (the parameter will be reset to an
    /// empty vector); otherwise ownership stays with the caller.
    #[inline(always)]
    pub unsafe fn deserialize(
        &self,
        module_bytes: Vector<u8>,
        wire_bytes: Ptr<UniqueArray<u8>>,
        can_finish_synchronously: bool,
    ) -> bool {
        ((*self.p().cast::<Ptr<StreamingProcessorVtable>>()).deserialize)(
            self.p().raw(),
            module_bytes,
            wire_bytes.raw(),
            can_finish_synchronously,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingProcessorVtable {
    pub destroy: unsafe fn(*mut StreamingProcessor),
    pub delete: unsafe fn(*mut StreamingProcessor),
    pub initialize_isolate_specific_info: unsafe fn(*mut StreamingProcessor, *mut Isolate),
    pub process_module_header: unsafe fn(*mut StreamingProcessor, Vector<u8>) -> bool,
    pub process_section: unsafe fn(*mut StreamingProcessor, SectionCode, Vector<u8>, u32) -> bool,
    pub process_code_section_header:
        unsafe fn(*mut StreamingProcessor, i32, u32, shared_ptr<WireBytesStorage>, usize, usize) -> bool,
    pub process_function_body: unsafe fn(*mut StreamingProcessor, Vector<u8>, u32) -> bool,
    pub on_finished_chunk: unsafe fn(*mut StreamingProcessor),
    pub on_finished_stream: unsafe fn(*mut StreamingProcessor, *mut UniqueArray<u8>, bool),
    pub on_abort: unsafe fn(*mut StreamingProcessor),
    pub deserialize: unsafe fn(*mut StreamingProcessor, Vector<u8>, *mut UniqueArray<u8>, bool) -> bool,
}

pub static STREAMING_PROCESSOR_VTABLE: rt::Const<(rt::VTable<StreamingProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StreamingProcessorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            initialize_isolate_specific_info: |p0, p1| rt::pure_virtual(),
            process_module_header: |p0, p1| rt::pure_virtual(),
            process_section: |p0, p1, p2, p3| rt::pure_virtual(),
            process_code_section_header: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            process_function_body: |p0, p1, p2| rt::pure_virtual(),
            on_finished_chunk: |p0| rt::pure_virtual(),
            on_finished_stream: |p0, p1, p2| rt::pure_virtual(),
            on_abort: |p0| rt::pure_virtual(),
            deserialize: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

/// The StreamingDecoder takes a sequence of byte arrays, each received by a call
/// of {OnBytesReceived}, and extracts the bytes which belong to section payloads
/// and function bodies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder {
    pub vptr: Ptr<rt::Table>,
    pub stream_state: StreamState,
    pub processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>,
    pub failed_processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>,
    pub state: unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub section_buffers: VectorSectionBuffer,
    pub code_section_processed: bool,
    pub module_offset: u32,
    pub full_wire_bytes: VectorU8Vector,
    pub has_compiled_module_bytes: bool,
    pub url: shared_ptr<string>,
    pub more_functions_can_be_serialized_callback: function<*const __policy_storage, *const shared_ptr<NativeModule>>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StreamState {
    ReceivingBytes,
    Aborted,
    Finished,
    Discarded,
}

impl StreamingDecoder {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StreamingDecoderVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        &self,
        callback: Ptr<function<*const __policy_storage, *const shared_ptr<NativeModule>>>,
    ) {
        self.more_functions_can_be_serialized_callback.assign_move(callback);
    }

    #[inline]
    pub unsafe fn url(&self) -> Ptr<string> { self.url.deref() }

    #[inline]
    pub unsafe fn shared_url(&self) -> shared_ptr<string> { shared_ptr::from_shared_ptr_copy_2(self.url) }

    #[inline]
    pub unsafe fn set_url(&self, url: string_view) {
        // We shouldn't modify {url} while it is being read. The API contract
        // hence states that {set_url()} must be called early.
        // Enforcing this with a CHECK is possibly racy when an attacker with an
        // in-sandbox corruption primitive performs a swapping attack. If that
        // becomes a problem, we can add a lock. As an attack mitigation, a CHECK
        // that fails most of the time is probably good enough.
        let _cmp = matches!(self.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"stream_state_ == kReceivingBytes");
        self.url.arrow().assign(url);
        // Safely crash if a race did happen:
        let _cmp = matches!(self.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"stream_state_ == kReceivingBytes");
    }

    #[inline]
    // DCHECK_EQ(processor == nullptr, failed_processor != nullptr);
    pub unsafe fn ok(&self) -> bool { !eq_unique_ptr(self.processor, Ptr::null()) }

    #[inline]
    pub unsafe fn module_offset(&self) -> u32 { self.module_offset }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoderVtable {
    pub destroy: unsafe fn(*mut StreamingDecoder),
    pub delete: unsafe fn(*mut StreamingDecoder),
}

pub static STREAMING_DECODER_VTABLE: rt::Const<(rt::VTable<StreamingDecoderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StreamingDecoderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

macro_rules! trace_streaming {
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_STREAMING.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2));
        }
    };
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_STREAMING.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
}
pub(crate) use trace_streaming;

/// The SectionBuffer is the data object for the content of a single section.
/// It stores all bytes of the section (including section id and section
/// length), and the offset where the actual payload starts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SectionBuffer {
    pub base: WireBytesStorage,
    pub module_offset: u32,
    pub bytes: UniqueArray<u8>,
    pub payload_offset: usize,
}

rt::derives!(SectionBuffer, base: WireBytesStorage);

impl SectionBuffer {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<SectionBufferVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SECTION_BUFFER_VTABLE));
        self.bytes.destroy();
        WireBytesStorage::destroy(self);
    }

    /// id: The section id.
    /// payload_length: The length of the payload.
    /// length_bytes: The section length, as it is encoded in the module bytes.
    #[inline]
    pub unsafe fn new(module_offset: u32, id: u8, payload_length: usize, length_bytes: Vector<u8>) -> Self {
        let mut this =
            Self { base: WireBytesStorage::new(), module_offset, bytes: rt::room!(UniqueArray<u8>), payload_offset: 0 };
        this.vptr = Ptr::new(rt::table!(SECTION_BUFFER_VTABLE));
        UniqueArray::new_for_overwrite(
            this.bytes.p(),
            1usize.wrapping_add(length_bytes.size()).wrapping_add(payload_length),
        );
        this.payload_offset = 1usize.wrapping_add(length_bytes.size());
        *this.bytes.begin().add(0).m() = id;
        rt::memcpy(
            this.bytes.begin().add(1).cast::<rt::c_void>(),
            length_bytes.front().cast::<rt::c_void>(),
            length_bytes.size(),
        );
        this
    }

    #[inline]
    pub unsafe fn section_code(&self) -> SectionCode { *self.bytes.begin().add(0) as SectionCode }

    #[inline]
    pub unsafe fn get_code(&self, ref_: WireBytesRef) -> Vector<u8> {
        rt::dcheck!(self.module_offset <= ref_.offset());
        let offset_in_code_buffer = ref_.offset().wrapping_sub(self.module_offset);
        self.bytes()
            .sub_vector(offset_in_code_buffer as usize, offset_in_code_buffer.wrapping_add(ref_.length()) as usize)
            .to_vector()
    }

    #[inline]
    pub unsafe fn get_module_bytes(&self) -> optional_3<ModuleWireBytes> { optional_3::new() }

    #[inline]
    pub unsafe fn module_offset(&self) -> u32 { self.module_offset }

    #[inline]
    pub unsafe fn bytes(&self) -> Vector<u8> { Vector::from_span(self.bytes.as_span()) }

    #[inline]
    pub unsafe fn payload(&self) -> Vector<u8> { self.bytes().add(self.payload_offset) }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.bytes.size() }

    #[inline]
    pub unsafe fn payload_offset(&self) -> usize { self.payload_offset }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SectionBufferVtable {
    pub destroy: unsafe fn(*mut SectionBuffer),
    pub delete: unsafe fn(*mut SectionBuffer),
    pub get_code: unsafe fn(*const SectionBuffer, usize) -> Vector<u8>,
    pub get_module_bytes: unsafe fn(*const SectionBuffer) -> optional_3<ModuleWireBytes>,
}

pub static SECTION_BUFFER_VTABLE: rt::Const<(rt::VTable<SectionBufferVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SectionBufferVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_code: |p0, p1| unsafe { (*p0).get_code(rt::same_bytes(p1)) },
        get_module_bytes: |p0| unsafe { (*p0).get_module_bytes() },
    },
},));

rt::forward!(SectionBuffer as NewWithIsolateAndState<u32, u8, usize, Vector<u8>>: new(module_offset: u32, id: u8, payload_length: usize, length_bytes: Vector<u8>) -> Self = Self::new);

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodingState {
    pub vptr: Ptr<rt::Table>,
    pub offset: usize,
}

impl DecodingState {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(DECODING_STATE_VTABLE)), offset: 0 } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DecodingStateVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_read_bytes(&self, streaming: Ptr<StreamingDecoder>, bytes: Vector<u8>) -> usize {
        ((*self.p().cast::<Ptr<DecodingStateVtable>>()).read_bytes)(self.p().raw(), streaming.raw(), bytes)
    }

    /// Returns the next state of the streaming decoding.
    #[inline(always)]
    pub unsafe fn next(&self, streaming: Ptr<StreamingDecoder>) -> unique_ptr<Self, default_delete<Self>> {
        ((*self.p().cast::<Ptr<DecodingStateVtable>>()).next)(self.p().raw(), streaming.raw())
    }

    /// The buffer to store the received bytes.
    #[inline(always)]
    pub unsafe fn buffer(&self) -> Vector<u8> {
        ((*self.p().cast::<Ptr<DecodingStateVtable>>()).buffer)(self.p().raw())
    }

    /// The number of bytes which were already received.
    #[inline]
    pub unsafe fn offset(&self) -> usize { self.offset }

    #[inline]
    pub unsafe fn set_offset(&self, value: usize) { self.m().offset = value; }

    #[inline(always)]
    pub unsafe fn dyn_is_finishing_allowed(&self) -> bool {
        ((*self.p().cast::<Ptr<DecodingStateVtable>>()).is_finishing_allowed)(self.p().raw())
    }

    /// A flag to indicate if finishing the streaming decoder is allowed without
    /// error.
    #[inline]
    pub unsafe fn is_finishing_allowed(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodingStateVtable {
    pub destroy: unsafe fn(*mut DecodingState),
    pub delete: unsafe fn(*mut DecodingState),
    pub read_bytes: unsafe fn(*mut DecodingState, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodingState,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodingState) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodingState) -> bool,
}

pub static DECODING_STATE_VTABLE: rt::Const<(rt::VTable<DecodingStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DecodingStateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        read_bytes: |p0, p1, p2| unsafe { (*p0).read_bytes(Ptr::new(p1), p2) },
        next: |p0, p1| rt::pure_virtual(),
        buffer: |p0| rt::pure_virtual(),
        is_finishing_allowed: |p0| unsafe { (*p0).is_finishing_allowed() },
    },
},));

/// An abstract class to share code among the states which decode VarInts. This
/// class takes over the decoding of the VarInt and then calls the actual decode
/// code with the decoded value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeVarInt32 {
    pub base: DecodingState,
    pub byte_buffer: [u8; MAX_VAR_INT32_SIZE],
    /// The maximum valid value decoded in this state. {Next} returns an error if
    /// this value is exceeded.
    pub max_value: usize,
    pub field_name: Ptr<i8>,
    pub value: usize,
    pub bytes_consumed: usize,
}

rt::derives!(DecodeVarInt32, base: DecodingState);

impl DecodeVarInt32 {
    #[inline]
    pub unsafe fn destroy(&self) { DecodingState::destroy(self); }

    #[inline]
    pub unsafe fn new(max_value: usize, field_name: Ptr<i8>) -> Self {
        let mut this = Self {
            base: DecodingState::new(),
            byte_buffer: rt::room!([u8; 5]),
            max_value,
            field_name,
            value: 0,
            bytes_consumed: 0,
        };
        this.vptr = Ptr::new(rt::table!(DECODE_VAR_INT32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn buffer(&self) -> Vector<u8> { array_vector(self.byte_buffer.p()) }

    #[inline(always)]
    pub unsafe fn next_with_value(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        ((*self.p().cast::<Ptr<DecodeVarInt32Vtable>>()).next_with_value)(self.p().raw(), streaming.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeVarInt32Vtable {
    pub destroy: unsafe fn(*mut DecodeVarInt32),
    pub delete: unsafe fn(*mut DecodeVarInt32),
    pub read_bytes: unsafe fn(*mut DecodeVarInt32, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeVarInt32,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeVarInt32) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeVarInt32) -> bool,
    pub next_with_value: unsafe fn(
        *mut DecodeVarInt32,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
}

pub static DECODE_VAR_INT32_VTABLE: rt::Const<(rt::VTable<DecodeVarInt32Vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DecodeVarInt32Vtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        read_bytes: |p0, p1, p2| unsafe { (*p0).read_bytes(Ptr::new(p1), p2) },
        next: |p0, p1| unsafe { (*p0).next(Ptr::new(p1)) },
        buffer: |p0| unsafe { (*p0).buffer() },
        is_finishing_allowed: |p0| unsafe { Ptr::new(p0 as *mut DecodingState).is_finishing_allowed() },
        next_with_value: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeModuleHeader {
    pub base: DecodingState,
    pub byte_buffer: [u8; DecodeModuleHeader::MODULE_HEADER_SIZE],
}

rt::derives!(DecodeModuleHeader, base: DecodingState);

impl DecodeModuleHeader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DecodingState::new(), byte_buffer: [0; Self::MODULE_HEADER_SIZE] };
        this.vptr = Ptr::new(rt::table!(DECODE_MODULE_HEADER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { DecodingState::destroy(self); }

    #[inline]
    pub unsafe fn buffer(&self) -> Vector<u8> { array_vector(self.byte_buffer.p()) }

    /// The size of the module header.
    pub const MODULE_HEADER_SIZE: usize = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeModuleHeaderVtable {
    pub destroy: unsafe fn(*mut DecodeModuleHeader),
    pub delete: unsafe fn(*mut DecodeModuleHeader),
    pub read_bytes: unsafe fn(*mut DecodeModuleHeader, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeModuleHeader,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeModuleHeader) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeModuleHeader) -> bool,
}

pub static DECODE_MODULE_HEADER_VTABLE: rt::Const<(rt::VTable<DecodeModuleHeaderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DecodeModuleHeaderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            read_bytes: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut DecodingState).read_bytes(Ptr::new(p1), p2) },
            next: |p0, p1| unsafe { (*p0).next(Ptr::new(p1)) },
            buffer: |p0| unsafe { (*p0).buffer() },
            is_finishing_allowed: |p0| unsafe { Ptr::new(p0 as *mut DecodingState).is_finishing_allowed() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionID {
    pub base: DecodingState,
    pub id: u8,
    /// The start offset of this section in the module.
    pub module_offset: u32,
}

rt::derives!(DecodeSectionID, base: DecodingState);

impl DecodeSectionID {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DecodeSectionIDVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DecodingState::destroy(self); }

    #[inline]
    pub unsafe fn new(module_offset: u32) -> Self {
        let mut this = Self { base: DecodingState::new(), id: 0, module_offset };
        this.vptr = Ptr::new(rt::table!(DECODE_SECTION_ID_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn buffer(&self) -> Vector<u8> { Vector::with_data(self.id.p(), 1) }

    #[inline]
    pub unsafe fn is_finishing_allowed(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionIDVtable {
    pub destroy: unsafe fn(*mut DecodeSectionID),
    pub delete: unsafe fn(*mut DecodeSectionID),
    pub read_bytes: unsafe fn(*mut DecodeSectionID, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeSectionID,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeSectionID) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeSectionID) -> bool,
}

pub static DECODE_SECTION_ID_VTABLE: rt::Const<(rt::VTable<DecodeSectionIDVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DecodeSectionIDVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        read_bytes: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut DecodingState).read_bytes(Ptr::new(p1), p2) },
        next: |p0, p1| unsafe { (*p0).next(Ptr::new(p1)) },
        buffer: |p0| unsafe { (*p0).buffer() },
        is_finishing_allowed: |p0| unsafe { (*p0).is_finishing_allowed() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionLength {
    pub base: DecodeVarInt32,
    pub section_id: u8,
    /// The start offset of this section in the module.
    pub module_offset: u32,
}

rt::derives!(DecodeSectionLength, base: DecodeVarInt32);

impl DecodeSectionLength {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DecodeSectionLengthVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DecodeVarInt32::destroy(self); }

    #[inline]
    pub unsafe fn new(id: u8, module_offset: u32) -> Self {
        let mut this =
            Self { base: DecodeVarInt32::new(max_module_size(), c"section length".p()), section_id: id, module_offset };
        this.vptr = Ptr::new(rt::table!(DECODE_SECTION_LENGTH_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionLengthVtable {
    pub destroy: unsafe fn(*mut DecodeSectionLength),
    pub delete: unsafe fn(*mut DecodeSectionLength),
    pub read_bytes: unsafe fn(*mut DecodeSectionLength, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeSectionLength,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeSectionLength) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeSectionLength) -> bool,
    pub next_with_value: unsafe fn(
        *mut DecodeSectionLength,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
}

pub static DECODE_SECTION_LENGTH_VTABLE: rt::Const<(rt::VTable<DecodeSectionLengthVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DecodeSectionLengthVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            read_bytes: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).read_bytes(Ptr::new(p1), p2) },
            next: |p0, p1| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).next(Ptr::new(p1)) },
            buffer: |p0| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).buffer() },
            is_finishing_allowed: |p0| unsafe { Ptr::new(p0 as *mut DecodingState).is_finishing_allowed() },
            next_with_value: |p0, p1| unsafe { (*p0).next_with_value(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionPayload {
    pub base: DecodingState,
    pub section_buffer: Ptr<SectionBuffer>,
}

rt::derives!(DecodeSectionPayload, base: DecodingState);

impl DecodeSectionPayload {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DecodeSectionPayloadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DecodingState::destroy(self); }

    #[inline]
    pub unsafe fn new(section_buffer: Ptr<SectionBuffer>) -> Self {
        let mut this = Self { base: DecodingState::new(), section_buffer };
        this.vptr = Ptr::new(rt::table!(DECODE_SECTION_PAYLOAD_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn buffer(&self) -> Vector<u8> { self.section_buffer.payload() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionPayloadVtable {
    pub destroy: unsafe fn(*mut DecodeSectionPayload),
    pub delete: unsafe fn(*mut DecodeSectionPayload),
    pub read_bytes: unsafe fn(*mut DecodeSectionPayload, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeSectionPayload,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeSectionPayload) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeSectionPayload) -> bool,
}

pub static DECODE_SECTION_PAYLOAD_VTABLE: rt::Const<(rt::VTable<DecodeSectionPayloadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DecodeSectionPayloadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            read_bytes: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut DecodingState).read_bytes(Ptr::new(p1), p2) },
            next: |p0, p1| unsafe { (*p0).next(Ptr::new(p1)) },
            buffer: |p0| unsafe { (*p0).buffer() },
            is_finishing_allowed: |p0| unsafe { Ptr::new(p0 as *mut DecodingState).is_finishing_allowed() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeNumberOfFunctions {
    pub base: DecodeVarInt32,
    pub section_buffer: Ptr<SectionBuffer>,
}

rt::derives!(DecodeNumberOfFunctions, base: DecodeVarInt32);

impl DecodeNumberOfFunctions {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DecodeNumberOfFunctionsVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DecodeVarInt32::destroy(self); }

    #[inline]
    pub unsafe fn new(section_buffer: Ptr<SectionBuffer>) -> Self {
        let mut this = Self {
            base: DecodeVarInt32::new(V8_FLAGS.max_wasm_functions.to_value() as usize, c"functions count".p()),
            section_buffer,
        };
        this.vptr = Ptr::new(rt::table!(DECODE_NUMBER_OF_FUNCTIONS_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeNumberOfFunctionsVtable {
    pub destroy: unsafe fn(*mut DecodeNumberOfFunctions),
    pub delete: unsafe fn(*mut DecodeNumberOfFunctions),
    pub read_bytes: unsafe fn(*mut DecodeNumberOfFunctions, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeNumberOfFunctions,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeNumberOfFunctions) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeNumberOfFunctions) -> bool,
    pub next_with_value: unsafe fn(
        *mut DecodeNumberOfFunctions,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
}

pub static DECODE_NUMBER_OF_FUNCTIONS_VTABLE: rt::Const<(rt::VTable<DecodeNumberOfFunctionsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DecodeNumberOfFunctionsVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            read_bytes: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).read_bytes(Ptr::new(p1), p2) },
            next: |p0, p1| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).next(Ptr::new(p1)) },
            buffer: |p0| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).buffer() },
            is_finishing_allowed: |p0| unsafe { Ptr::new(p0 as *mut DecodingState).is_finishing_allowed() },
            next_with_value: |p0, p1| unsafe { (*p0).next_with_value(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionLength {
    pub base: DecodeVarInt32,
    pub section_buffer: Ptr<SectionBuffer>,
    pub buffer_offset: usize,
    pub num_remaining_functions: usize,
}

rt::derives!(DecodeFunctionLength, base: DecodeVarInt32);

impl DecodeFunctionLength {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DecodeFunctionLengthVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DecodeVarInt32::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        section_buffer: Ptr<SectionBuffer>,
        buffer_offset: usize,
        num_remaining_functions: usize,
    ) {
        *self.p().cast::<DecodeVarInt32>().m() =
            DecodeVarInt32::new(V8_MAX_WASM_FUNCTION_SIZE, c"function body size".p());
        self.m().vptr = Ptr::new(rt::table!(DECODE_FUNCTION_LENGTH_VTABLE));
        self.m().section_buffer = section_buffer;
        self.m().buffer_offset = buffer_offset;
        self.m().num_remaining_functions = num_remaining_functions.wrapping_sub(1);
        rt::dcheck!(num_remaining_functions > 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionLengthVtable {
    pub destroy: unsafe fn(*mut DecodeFunctionLength),
    pub delete: unsafe fn(*mut DecodeFunctionLength),
    pub read_bytes: unsafe fn(*mut DecodeFunctionLength, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeFunctionLength,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeFunctionLength) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeFunctionLength) -> bool,
    pub next_with_value: unsafe fn(
        *mut DecodeFunctionLength,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
}

pub static DECODE_FUNCTION_LENGTH_VTABLE: rt::Const<(rt::VTable<DecodeFunctionLengthVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DecodeFunctionLengthVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            read_bytes: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).read_bytes(Ptr::new(p1), p2) },
            next: |p0, p1| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).next(Ptr::new(p1)) },
            buffer: |p0| unsafe { Ptr::new(p0 as *mut DecodeVarInt32).buffer() },
            is_finishing_allowed: |p0| unsafe { Ptr::new(p0 as *mut DecodingState).is_finishing_allowed() },
            next_with_value: |p0, p1| unsafe { (*p0).next_with_value(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionBody {
    pub base: DecodingState,
    pub section_buffer: Ptr<SectionBuffer>,
    pub buffer_offset: usize,
    pub function_body_length: usize,
    pub num_remaining_functions: usize,
    pub module_offset: u32,
}

rt::derives!(DecodeFunctionBody, base: DecodingState);

impl DecodeFunctionBody {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DecodeFunctionBodyVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DecodingState::destroy(self); }

    #[inline]
    pub unsafe fn new(
        section_buffer: Ptr<SectionBuffer>,
        buffer_offset: usize,
        function_body_length: usize,
        num_remaining_functions: usize,
        module_offset: u32,
    ) -> Self {
        let mut this = Self {
            base: DecodingState::new(),
            section_buffer,
            buffer_offset,
            function_body_length,
            num_remaining_functions,
            module_offset,
        };
        this.vptr = Ptr::new(rt::table!(DECODE_FUNCTION_BODY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn buffer(&self) -> Vector<u8> {
        let remaining_buffer = self.section_buffer.bytes().add(self.buffer_offset);
        remaining_buffer.sub_vector(0, self.function_body_length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionBodyVtable {
    pub destroy: unsafe fn(*mut DecodeFunctionBody),
    pub delete: unsafe fn(*mut DecodeFunctionBody),
    pub read_bytes: unsafe fn(*mut DecodeFunctionBody, *mut StreamingDecoder, Vector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeFunctionBody,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeFunctionBody) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeFunctionBody) -> bool,
}

pub static DECODE_FUNCTION_BODY_VTABLE: rt::Const<(rt::VTable<DecodeFunctionBodyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DecodeFunctionBodyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            read_bytes: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut DecodingState).read_bytes(Ptr::new(p1), p2) },
            next: |p0, p1| unsafe { (*p0).next(Ptr::new(p1)) },
            buffer: |p0| unsafe { (*p0).buffer() },
            is_finishing_allowed: |p0| unsafe { Ptr::new(p0 as *mut DecodingState).is_finishing_allowed() },
        },
    },));

impl StreamingDecoder {
    /// The buffer passed into on_bytes_received is owned by the caller.
    pub unsafe fn on_bytes_received(&self, mut bytes: Vector<u8>) {
        trace_streaming!(c"OnBytesReceived(%zu bytes)\n".p(), bytes.size());
        // If {on_bytes_received} is still called after {NotifyCompilationDiscarded},
        // this is probably just unfortunate timing (the user navigating away while
        // data came in).
        if matches!(self.stream_state, StreamState::Discarded) {
            return;
        }
        // {on_bytes_received} should not be called after {Finish} or {Abort}.
        let _cmp = matches!(self.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        // Note: The bytes are passed by the embedder, and they might point into the
        // sandbox. Hence we copy them once and then process those copied bytes, to
        // avoid being vulnerable to concurrent modification.
        // Since we might not be able to store the bytes contiguously in memory,
        // remember up to two byte vectors to process after copying.
        let mut copied_bytes: [Vector<u8>; 2] = [Vector::<u8>::new(), Vector::<u8>::new()];
        // Fill the previous vector, growing up to 16kB. After that, allocate new
        // vectors on overflow.
        // DCHECK(!full_wire_bytes.empty());
        let mut last_wire_byte_vector = self.full_wire_bytes.back_mut();
        let existing_vector_size = last_wire_byte_vector.size();
        let remaining_capacity =
            last_wire_byte_vector.capacity().max(16 * KB as usize).wrapping_sub(existing_vector_size);
        let bytes_for_existing_vector = remaining_capacity.min(bytes.size());
        last_wire_byte_vector.insert_copy_with_last_str(
            __wrap_iter::from_ptr(last_wire_byte_vector.end_mut()),
            bytes.data(),
            bytes.data().add(bytes_for_existing_vector),
        );
        copied_bytes[0] =
            vector_of_with_size(last_wire_byte_vector.data_mut().add(existing_vector_size), bytes_for_existing_vector)
                .to_vector();
        if bytes.size() > bytes_for_existing_vector {
            // The previous vector's capacity is not enough to hold all new bytes, and
            // it's bigger than 16kB, so expensive to copy. Allocate a new vector for
            // the remaining bytes, growing exponentially.
            let new_capacity = bytes
                .size()
                .wrapping_sub(bytes_for_existing_vector)
                .max(2usize.wrapping_mul(last_wire_byte_vector.capacity()));
            self.full_wire_bytes.emplace_back();
            last_wire_byte_vector = self.full_wire_bytes.back_mut();
            last_wire_byte_vector.reserve(new_capacity);
            last_wire_byte_vector.insert_copy_with_last_str(
                __wrap_iter::from_ptr(last_wire_byte_vector.end_mut()),
                bytes.data().add(bytes_for_existing_vector),
                bytes.end(),
            );
            copied_bytes[1] = vector_of(last_wire_byte_vector).to_vector();
        }
        // Do not access `bytes` any more after copying.
        // DCHECK_EQ(bytes.size(), copied_bytes[0].size() + copied_bytes[1].size());
        bytes = Vector::<u8>::new();
        // Skip processing the bytes if we assume that we can deserialize the module
        // in the end.
        if self.has_compiled_module_bytes {
            return;
        }
        for vec in rt::values_in(copied_bytes.p()) {
            let mut current: usize = 0;
            while self.ok() && current < vec.size() {
                let num_bytes = self.state.dyn_read_bytes(self.p(), vec.sub_vector_from(current));
                current = current.wrapping_add(num_bytes);
                self.m().module_offset = self.module_offset.wrapping_add(num_bytes as u32);
                if (*self.state.arrow()).offset() == self.state.buffer().size() {
                    self.state.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(self.state.next(self.p())).0));
                }
            }
        }
        if self.ok() {
            self.processor.on_finished_chunk();
        }
    }
}

impl DecodingState {
    /// Reads the bytes for the current state and returns the number of read
    /// bytes.
    pub unsafe fn read_bytes(&self, streaming: Ptr<StreamingDecoder>, bytes: Vector<u8>) -> usize {
        let remaining_buf = self.buffer().add(self.offset());
        let num_bytes = bytes.size().min(remaining_buf.size());
        trace_streaming!(c"ReadBytes(%zu bytes)\n".p(), num_bytes);
        rt::memcpy(remaining_buf.begin().cast::<rt::c_void>(), bytes.front().cast::<rt::c_void>(), num_bytes);
        self.set_offset(self.offset().wrapping_add(num_bytes));
        num_bytes
    }
}

#[cfg(not(feature = "libv8.so"))]
impl StreamingDecoder {
    /// If `can_finish_synchronously` is true, successful cached-module
    /// deserialization via `caching_callback` may invoke the completion callback
    /// synchronously on the current stack (when allowed on the Isolate);
    /// otherwise completion is always deferred to a foreground task.
    pub unsafe fn finish(
        &self,
        caching_callback: Ptr<function<*const __policy_storage, *mut ModuleCachingInterface>>,
        can_finish_synchronously: bool,
    ) {
        trace_streaming!(c"Finish\n".p());
        // {Finish} should not be called after {Finish} or {Abort}.
        // We check for those explicitly to understand failures like
        // https://crbug.com/462888125 better.
        let _cmp = !matches!(self.stream_state, StreamState::Finished);
        rt::check!(_cmp, v8_fatal, c"StreamState::kFinished != stream_state_");
        let _cmp = !matches!(self.stream_state, StreamState::Aborted);
        rt::check!(_cmp, v8_fatal, c"StreamState::kAborted != stream_state_");
        // If {Finish} is called after {NotifyCompilationDiscarded}, this is probably
        // just unfortunate timing (the user navigating away while the stream
        // finishes).
        if matches!(self.stream_state, StreamState::Discarded) {
            return;
        }
        // Do not update the stream state yet (to `Finished`), as we will feed back
        // the wire bytes into `on_bytes_received` if deserialization fails below.
        let _cmp = matches!(self.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        check_eq!(
            eq_unique_ptr(self.processor, Ptr::null()),
            !eq_unique_ptr(self.failed_processor, Ptr::null()),
            c"processor_ == nullptr == failed_processor_ != nullptr"
        );
        // If we just finished actual decoding and the byte stream ended too early,
        // the rest of this function should not see "ok()", so mark the failure now.
        // If we have cached compiled bytes, then actual decoding was skipped before,
        // so in that case we shouldn't report an error yet.
        if !self.has_compiled_module_bytes && self.ok() && !self.state.dyn_is_finishing_allowed() {
            self.fail();
        }
        // Create a final copy of the overall wire bytes; this will finally be
        // transferred and stored in the NativeModule.
        rt::scoped!(UniqueArray<u8>, bytes_copy = UniqueArray::<u8>::new());
        // DCHECK_IMPLIES(full_wire_bytes.back().empty(), full_wire_bytes.size() == 1);
        let mut total_length: usize = 0;
        if !self.full_wire_bytes.back_mut().empty() {
            for bytes in rt::each(self.full_wire_bytes.begin_mut().__i, self.full_wire_bytes.end_mut().__i) {
                total_length = total_length.wrapping_add(bytes.size());
            }
            if self.ok() {
                // {DecodeSectionLength} enforces this with graceful error reporting.
                check_le!(total_length, max_module_size(), c"total_length <= max_module_size()");
            }
            rt::object!(mut all_bytes = UniqueArray::<u8>::new_for_overwrite(total_length));
            let mut ptr = all_bytes.begin();
            for bytes in rt::each(self.full_wire_bytes.begin_mut().__i, self.full_wire_bytes.end_mut().__i) {
                rt::memcpy(ptr.cast::<rt::c_void>(), bytes.data_mut().cast::<rt::c_void>(), bytes.size());
                ptr = ptr.add(bytes.size());
            }
            // DCHECK_EQ(all_bytes.end(), ptr);
            bytes_copy.assign_2(all_bytes.p());
        }
        // If we have a caching callback, then get the serialized module now via the
        // callback and try to deserialize it.
        if self.ok() && caching_callback.to_bool() {
            // Check that the embedder did call `set_has_compiled_module_bytes` before.
            if !self.has_compiled_module_bytes {
                fatal!(c"When passing a caching callback, you should have called SetHasCompiledModuleBytes before to avoid compilation during streaming");
            }
            let mut caching_interface = CachingInterface::new(self.p(), bytes_copy.p(), can_finish_synchronously);
            // Call the embedder.
            caching_callback.call(caching_interface.base.p());
            if caching_interface.did_deserialize {
                return;
            }
            // If we did not deserialize then `wire_bytes` still holds our owned copy.
            // DCHECK_EQ(total_length, bytes_copy.size());
            // The embedder did not provide a cached module or deserialization failed.
            // Restart decoding using |bytes_copy|.
            // Reset {full_wire_bytes} to a single empty vector.
            self.full_wire_bytes.assign(initializer_list::<vector<u8, allocator<u8>>>::of(
                &rt::scoped([vector::<u8, allocator<u8>>::new()]).0,
            ));
            self.m().has_compiled_module_bytes = false;
            self.on_bytes_received(vector_of_unique_array(bytes_copy.p()));
            // The decoder has received all wire bytes; fall through and finish.
        }
        // Update the stream state now to disallow further calls to {Finish} or
        // {Abort}.
        let _cmp = matches!(self.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        self.m().stream_state = StreamState::Finished;
        if self.ok() && !self.state.dyn_is_finishing_allowed() {
            // The byte stream ended too early, we report an error.
            self.fail();
        }
        // Reset the processor field before calling {on_finished_stream} so any
        // subsequent {Abort} while the foreground completion task is pending is a
        // no-op.
        let failed = !self.ok();
        rt::scoped!(unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>, processor = unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new_move(if failed { self.failed_processor.p() } else { self.processor.p() }));
        let a = processor.arrow();
        rt::object!(t = UniqueArray::<u8>::construct(bytes_copy.p()));
        a.on_finished_stream(t, failed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachingInterface {
    pub base: ModuleCachingInterface,
    pub decoder: Ptr<StreamingDecoder>,
    pub wire_bytes: Ptr<UniqueArray<u8>>,
    pub can_finish_synchronously: bool,
    pub did_try_deserialization: bool,
    pub did_deserialize: bool,
}

rt::derives!(CachingInterface, base: ModuleCachingInterface);

impl CachingInterface {
    #[inline]
    pub unsafe fn new(
        decoder: Ptr<StreamingDecoder>,
        wire_bytes: Ptr<UniqueArray<u8>>,
        can_finish_synchronously: bool,
    ) -> Self {
        let mut this = Self {
            base: ModuleCachingInterface::new(),
            decoder,
            wire_bytes,
            can_finish_synchronously,
            did_try_deserialization: false,
            did_deserialize: false,
        };
        this.vptr = Ptr::new(rt::table!(CACHING_INTERFACE_VTABLE));
        this
    }

    /// Public API:
    #[inline]
    pub unsafe fn get_wire_bytes(&self) -> span<u8> { span::<u8>::from_value_u8_unique_array(self.wire_bytes) }

    #[inline]
    pub unsafe fn set_cached_compiled_module_bytes(&self, module_bytes: span<u8>) -> bool {
        if self.did_try_deserialization {
            fatal!(c"SetCachedCompiledModuleBytes can only be called once");
        }
        self.m().did_try_deserialization = true;
        let _cmp = matches!(self.decoder.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == decoder->stream_state_");
        // Move {processor} to a local variable and mark the stream as
        // {Finished} before calling {Deserialize}. When
        // {can_finish_synchronously} is true, {Deserialize} can synchronously
        // finish compilation, invoke embedder callbacks (which may destroy the
        // embedder's {StreamingDecoder} reference), and destroy the
        // {AsyncCompileJob} (dropping its {StreamingDecoder} reference).
        self.decoder.m().stream_state = StreamState::Finished;
        rt::scoped!(unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>, processor = unique_ptr::new_move(self.decoder.processor.p()));
        self.m().did_deserialize =
            processor.deserialize(vector_of_u8(module_bytes), self.wire_bytes, self.can_finish_synchronously);
        if !self.did_deserialize {
            // Deserialization failed; restore {processor} and {stream_state}
            // so {Finish} can fall back to decoding and compiling the wire bytes.
            let _cmp = matches!(self.decoder.stream_state, StreamState::Finished);
            rt::check!(_cmp, v8_fatal, c"StreamState::kFinished == decoder->stream_state_");
            self.decoder.processor.assign_move::<(), (), ()>(processor.p());
            self.decoder.m().stream_state = StreamState::ReceivingBytes;
        }
        self.did_deserialize
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachingInterfaceVtable {
    pub get_wire_bytes: unsafe fn(*const CachingInterface) -> span<u8>,
    pub set_cached_compiled_module_bytes: unsafe fn(*mut CachingInterface, span<u8>) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static CACHING_INTERFACE_VTABLE: rt::Const<(rt::VTable<CachingInterfaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CachingInterfaceVtable {
        get_wire_bytes: |p0| unsafe { (*p0).get_wire_bytes() },
        set_cached_compiled_module_bytes: |p0, p1| unsafe { (*p0).set_cached_compiled_module_bytes(p1) },
    },
},));

impl StreamingDecoder {
    pub unsafe fn abort(&self) {
        trace_streaming!(c"Abort\n".p());
        // {Abort} is safe to happen in pretty much any state.
        self.m().stream_state = StreamState::Aborted;
        if !self.processor.to_bool() && !self.failed_processor.to_bool() {
            return;
        }
        self.fail();
        self.failed_processor.on_abort();
        self.failed_processor.reset::<(), (), (), ()>(Ptr::null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMoreFunctionsCanBeSerializedCallback {
    pub base: CompilationEventCallback,
    pub native_module: weak_ptr<NativeModule>,
    pub callback: function<*const __policy_storage, *const shared_ptr<NativeModule>>,
    pub cache_count: i32,
}

rt::derives!(CallMoreFunctionsCanBeSerializedCallback, base: CompilationEventCallback);

impl CallMoreFunctionsCanBeSerializedCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<CallMoreFunctionsCanBeSerializedCallbackVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_VTABLE));
        self.callback.destroy();
        self.native_module.destroy();
        CompilationEventCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut native_module: weak_ptr<NativeModule>,
        callback: Ptr<function<*const __policy_storage, *const shared_ptr<NativeModule>>>,
    ) {
        let _native_module = rt::guard(native_module.p());
        *self.p().cast::<CompilationEventCallback>().m() = CompilationEventCallback::new();
        self.m().vptr = Ptr::new(rt::table!(CALL_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_VTABLE));
        self.m().native_module = weak_ptr::new_move(native_module.p());
        self.m().callback = function::new_move(callback);
        self.m().cache_count = 0;
        // As a baseline we also count the modules that could be cached but
        // never reach the threshold.
        rt::scoped!(shared_ptr<NativeModule>, module = self.native_module.lock());
        if module.to_bool() {
            module.counter_updates().add_sample(
                rt::MemberFn::new(Counters::wasm_cache_count_plain as unsafe fn(*mut Counters) -> *mut Histogram),
                0,
            );
        }
    }

    #[inline]
    pub unsafe fn call(&self, event: CompilationEvent) {
        if !matches!(event, CompilationEvent::FinishedCompilationChunk) {
            return;
        }
        // If the native module is still alive, get back a shared ptr and call the
        // callback.
        rt::scoped!(shared_ptr<NativeModule>, native_module = self.native_module.lock());
        if native_module.to_bool() {
            native_module.counter_updates().add_sample(
                rt::MemberFn::new(Counters::wasm_cache_count_plain as unsafe fn(*mut Counters) -> *mut Histogram),
                {
                    self.m().cache_count = self.cache_count.wrapping_add(1);
                    self.cache_count
                },
            );
            self.callback.call(native_module.p());
        }
    }

    #[inline]
    pub unsafe fn release_after_final_event(&self) -> ReleaseAfterFinalEvent {
        ReleaseAfterFinalEvent::KeepAfterFinalEvent
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMoreFunctionsCanBeSerializedCallbackVtable {
    pub destroy: unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback),
    pub delete: unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback),
    pub call: unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback, u8),
    pub release_after_final_event: unsafe fn(*mut CallMoreFunctionsCanBeSerializedCallback) -> u8,
}

pub static CALL_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<CallMoreFunctionsCanBeSerializedCallbackVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallMoreFunctionsCanBeSerializedCallbackVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        call: |p0, p1| unsafe { (*p0).call(CompilationEvent::from_raw(p1)) },
        release_after_final_event: |p0| unsafe { (*p0).release_after_final_event() as u8 },
    },
},));

impl StreamingDecoder {
    pub unsafe fn notify_native_module_created(&self, native_module: Ptr<shared_ptr<NativeModule>>) {
        if !self.more_functions_can_be_serialized_callback.to_bool() {
            return;
        }
        let comp_state = native_module.compilation_state();
        comp_state.add_callback(
            unique_ptr::<CompilationEventCallback, default_delete<CompilationEventCallback>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_call_more_functions_can_be_serialized_callback(
                    *native_module,
                    self.more_functions_can_be_serialized_callback.p(),
                ))
                .0,
            )),
        );
        self.more_functions_can_be_serialized_callback.assign_ptrrtcvoid(Ptr::null());
    }
}

impl DecodeVarInt32 {
    pub unsafe fn read_bytes(&self, streaming: Ptr<StreamingDecoder>, bytes: Vector<u8>) -> usize {
        let buf = self.buffer();
        let remaining_buf = buf.add(self.offset());
        let mut new_bytes = bytes.size().min(remaining_buf.size());
        trace_streaming!(c"ReadBytes of a VarInt\n".p());
        rt::memcpy(remaining_buf.begin().cast::<rt::c_void>(), bytes.front().cast::<rt::c_void>(), new_bytes);
        buf.truncate(self.offset().wrapping_add(new_bytes));
        rt::scoped!(
            Decoder,
            decoder = Decoder::new(buf.to_vector(), streaming.module_offset().wrapping_sub(self.offset() as u32))
        );
        self.m().value = decoder.consume_u32v(self.field_name) as usize;
        if decoder.failed() {
            if new_bytes == remaining_buf.size() {
                // We only report an error if we read all bytes.
                streaming.fail();
            }
            self.set_offset(self.offset().wrapping_add(new_bytes));
            return new_bytes;
        }
        // The number of bytes we actually needed to read.
        // DCHECK_GT(decoder.pc(), buffer().begin());
        self.m().bytes_consumed = rt::ptr_diff(decoder.pc(), buf.begin()) as usize;
        trace_streaming!(c"  ==> %zu bytes consumed\n".p(), self.bytes_consumed);
        // We read all the bytes we needed.
        rt::dcheck!(self.bytes_consumed > DecodingState::offset(self));
        new_bytes = self.bytes_consumed.wrapping_sub(self.offset());
        // Set the offset to the buffer size to signal that we are at the end of this
        // section.
        self.set_offset(self.buffer().size());
        new_bytes
    }

    pub unsafe fn next(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        if !streaming.ok() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if self.value > self.max_value {
            return streaming.to_error_state();
        }
        self.next_with_value(streaming)
    }
}

impl DecodeModuleHeader {
    pub unsafe fn next(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeModuleHeader\n".p());
        streaming.process_module_header();
        if !streaming.ok() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                DecodeSectionID::new(streaming.module_offset()),
            ))
            .0,
        ))
    }
}

impl DecodeSectionID {
    pub unsafe fn next(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        if FlagValues::TRACE_WASM_STREAMING.to_value() {
            printf(c"DecodeSectionID: %u (%s)\n".p(), rt::va!(self.id as i32, section_name(self.id as SectionCode)));
        }
        if !is_valid_section_code(self.id) {
            return streaming.to_error_state();
        }
        if self.id as i32 == CODE_SECTION_CODE as i32 {
            // Explicitly check for multiple code sections as module decoder never
            // sees the code section and hence cannot track this section.
            if streaming.code_section_processed {
                return streaming.to_error_state();
            }
            streaming.m().code_section_processed = true;
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr_decode_section_length(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>>>(
                DecodeSectionLength::new(self.id, self.module_offset),
            ))
            .0,
        ))
    }
}

impl DecodeSectionLength {
    pub unsafe fn next_with_value(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeSectionLength(%zu)\n".p(), self.value);
        // Check if this section fits into the overall module length limit.
        // Note: {this->module_offset_} is the position of the section ID byte,
        // {streaming->module_offset_} is the start of the section's payload (i.e.
        // right after the just-decoded section length varint).
        // The latter can already exceed the max module size, when the previous
        // section barely fit into it, and this new section's ID or length crossed
        // the threshold.
        let payload_start = streaming.module_offset();
        let max_size = max_module_size();
        if payload_start as usize > max_size || max_size.wrapping_sub(payload_start as usize) < self.value {
            return streaming.to_error_state();
        }
        let buf = streaming.create_new_buffer(
            self.module_offset,
            self.section_id,
            self.value,
            self.buffer().sub_vector(0, self.bytes_consumed).to_vector(),
        );
        rt::dcheck!(!buf.is_null());
        if self.value == 0 {
            if self.section_id as i32 == CODE_SECTION_CODE as i32 {
                return streaming.to_error_state();
            }
            // Process section without payload as well, to enforce section order and
            // other feature checks specific to each individual section.
            streaming.process_section(buf);
            if !streaming.ok() {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            // There is no payload, we go to the next section immediately.
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                    DecodeSectionID::new(streaming.module_offset),
                ))
                .0,
            ));
        }
        if self.section_id as i32 == CODE_SECTION_CODE as i32 {
            // We reached the code section. All functions of the code section are put
            // into the same SectionBuffer.
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr_decode_number_of_functions(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>>(DecodeNumberOfFunctions::new(buf))).0));
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<DecodeSectionPayload, default_delete<DecodeSectionPayload>>>(
                DecodeSectionPayload::new(buf),
            ))
            .0,
        ))
    }
}

impl DecodeSectionPayload {
    pub unsafe fn next(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeSectionPayload\n".p());
        streaming.process_section(self.section_buffer);
        if !streaming.ok() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                DecodeSectionID::new(streaming.module_offset()),
            ))
            .0,
        ))
    }
}

impl DecodeNumberOfFunctions {
    pub unsafe fn next_with_value(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeNumberOfFunctions(%zu)\n".p(), self.value);
        // Copy the bytes we read into the section buffer.
        let payload_buf = self.section_buffer.payload();
        if payload_buf.size() < self.bytes_consumed {
            return streaming.to_error_state();
        }
        rt::memcpy(
            payload_buf.begin().cast::<rt::c_void>(),
            self.buffer().begin().cast::<rt::c_void>(),
            self.bytes_consumed,
        );
        let code_section_start =
            (self.section_buffer.module_offset() as usize).wrapping_add(self.section_buffer.payload_offset());
        let code_section_len = payload_buf.size();
        rt::dcheck!(MAX_INT as usize >= self.value);
        streaming.start_code_section(
            self.value as i32,
            shared_ptr::from_shared_ptr_copy(*streaming.section_buffers.back_mut()),
            code_section_start,
            code_section_len,
        );
        if !streaming.ok() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        // {value} is the number of functions.
        if self.value == 0 {
            if payload_buf.size() != self.bytes_consumed {
                return streaming.to_error_state();
            }
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                    DecodeSectionID::new(streaming.module_offset()),
                ))
                .0,
            ));
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_decode_function_length(
                self.section_buffer,
                self.section_buffer.payload_offset().wrapping_add(self.bytes_consumed),
                self.value,
            ))
            .0,
        ))
    }
}

impl DecodeFunctionLength {
    pub unsafe fn next_with_value(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeFunctionLength(%zu)\n".p(), self.value);
        // Copy the bytes we consumed into the section buffer.
        let fun_length_buffer = self.section_buffer.bytes().add(self.buffer_offset);
        if fun_length_buffer.size() < self.bytes_consumed {
            return streaming.to_error_state();
        }
        rt::memcpy(
            fun_length_buffer.begin().cast::<rt::c_void>(),
            self.buffer().begin().cast::<rt::c_void>(),
            self.bytes_consumed,
        );
        // {value} is the length of the function.
        if self.value == 0 {
            return streaming.to_error_state();
        }
        if self.buffer_offset.wrapping_add(self.bytes_consumed).wrapping_add(self.value) > self.section_buffer.length()
        {
            return streaming.to_error_state();
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<DecodeFunctionBody, default_delete<DecodeFunctionBody>>>(
                DecodeFunctionBody::new(
                    self.section_buffer,
                    self.buffer_offset.wrapping_add(self.bytes_consumed),
                    self.value,
                    self.num_remaining_functions,
                    streaming.module_offset(),
                ),
            ))
            .0,
        ))
    }
}

impl DecodeFunctionBody {
    pub unsafe fn next(
        &self,
        streaming: Ptr<StreamingDecoder>,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeFunctionBody\n".p());
        streaming.process_function_body(self.buffer().to_vector(), self.module_offset);
        if !streaming.ok() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let end_offset = self.buffer_offset.wrapping_add(self.function_body_length);
        if self.num_remaining_functions > 0 {
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_decode_function_length(
                    self.section_buffer,
                    end_offset,
                    self.num_remaining_functions,
                ))
                .0,
            ));
        }
        // We just read the last function body. Continue with the next section.
        if end_offset != self.section_buffer.length() {
            return streaming.to_error_state();
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                DecodeSectionID::new(streaming.module_offset()),
            ))
            .0,
        ))
    }
}

impl StreamingDecoder {
    pub unsafe fn construct(&self, mut processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>) {
        let _processor = rt::guard(processor.p());
        self.m().vptr = Ptr::new(rt::table!(STREAMING_DECODER_VTABLE));
        self.m().stream_state = StreamState::ReceivingBytes;
        self.m().processor = unique_ptr::new_move(processor.p());
        self.m().failed_processor = unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new();
        self.m().state = unique_ptr::<DecodingState, default_delete<DecodingState>>::with_ptr(
            rt::new_at(
                rt::operator_new(size_of::<DecodeModuleHeader>()).cast::<DecodeModuleHeader>(),
                DecodeModuleHeader::new(),
            )
            .cast(),
        );
        self.m().section_buffers = VectorSectionBuffer::new();
        self.m().code_section_processed = false;
        self.m().module_offset = 0;
        self.m().full_wire_bytes = {
            VectorU8Vector::from_initializer_list_initializer_list(initializer_list::<vector<u8, allocator<u8>>>::of(
                &rt::scoped([vector::<u8, allocator<u8>>::new()]).0,
            ))
        };
        self.m().has_compiled_module_bytes = false;
        self.m().url = make_shared::<string>();
        self.m().more_functions_can_be_serialized_callback =
            function::<*const __policy_storage, *const shared_ptr<NativeModule>>::new();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STREAMING_DECODER_VTABLE));
        self.more_functions_can_be_serialized_callback.destroy();
        self.url.destroy();
        self.full_wire_bytes.destroy_2();
        self.section_buffers.destroy_2();
        self.state.destroy::<(), (), (), ()>();
        self.failed_processor.destroy::<(), (), (), ()>();
        self.processor.destroy::<(), (), (), ()>();
    }

    /// Initialize anything isolate-specific in this decoder. This can happen late
    /// (after passing in bytes already), but must happen before calling `finish`.
    pub unsafe fn initialize_isolate_specific_info(&self, isolate: Ptr<Isolate>) {
        let failed = !self.ok();
        let processor: Ptr<StreamingProcessor> =
            if failed { self.failed_processor.get() } else { self.processor.get() };
        processor.initialize_isolate_specific_info(isolate);
    }

    pub unsafe fn set_has_compiled_module_bytes(&self) {
        let has_wire_bytes = self.full_wire_bytes.size() > 1
            || (self.full_wire_bytes.size() == 1 && !self.full_wire_bytes.index_mut(0).empty());
        if has_wire_bytes {
            fatal!(c"SetHasCompiledModuleBytes has to be called before OnBytesReceived");
        }
        self.m().has_compiled_module_bytes = true;
    }

    /// Creates a buffer for the next section of the module.
    pub unsafe fn create_new_buffer(
        &self,
        module_offset: u32,
        section_id: u8,
        length: usize,
        length_bytes: Vector<u8>,
    ) -> Ptr<SectionBuffer> {
        // Section buffers are allocated in the same order they appear in the module,
        // they will be processed and later on concatenated in that same order.
        self.section_buffers.emplace_back_with_arg::<shared_ptr<SectionBuffer>, Ptr<shared_ptr<SectionBuffer>>>(
            Ptr::to(
                &mut rt::scoped(make_shared_with_4_args::<SectionBuffer, _, _, _, _, _, _, _, _>(
                    module_offset,
                    section_id,
                    length,
                    length_bytes,
                ))
                .0,
            ),
        );
        self.section_buffers.back_mut().get()
    }

    pub unsafe fn to_error_state(&self) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        self.fail();
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }

    pub unsafe fn process_module_header(&self) {
        if !self.ok() {
            return;
        }
        if !self.processor.process_module_header(self.state.buffer().to_vector()) {
            self.fail();
        }
    }

    pub unsafe fn process_section(&self, buffer: Ptr<SectionBuffer>) {
        if !self.ok() {
            return;
        }
        if !self.processor.process_section(
            buffer.section_code(),
            buffer.payload().to_vector(),
            buffer.module_offset().wrapping_add(buffer.payload_offset() as u32),
        ) {
            self.fail();
        }
    }

    pub unsafe fn start_code_section(
        &self,
        num_functions: i32,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) {
        let _wire_bytes_storage = rt::guard(wire_bytes_storage.p());
        if !self.ok() {
            return;
        }
        // The offset passed to {process_code_section_header} is an error offset and
        // not the start offset of a buffer. Therefore we need the -1 here.
        if !self.processor.process_code_section_header(
            num_functions,
            self.module_offset().wrapping_sub(1),
            shared_ptr::new_move(wire_bytes_storage.p()),
            code_section_start,
            code_section_length,
        ) {
            self.fail();
        }
    }

    pub unsafe fn process_function_body(&self, bytes: Vector<u8>, module_offset: u32) {
        if !self.ok() {
            return;
        }
        if !self.processor.process_function_body(bytes, module_offset) {
            self.fail();
        }
    }

    pub unsafe fn fail(&self) {
        // {Fail} is called as part of {Finish} and {Abort}, so we can be in any
        // state. But we must still have a processor, i.e.  {Abort} or {Finish} have
        // not completed yet.
        // DCHECK_EQ(processor == nullptr, failed_processor != nullptr);
        if !eq_unique_ptr(self.processor, Ptr::null()) {
            self.failed_processor.assign_move::<(), (), ()>(self.processor.p());
        }
        // DCHECK_NULL(processor);
        // DCHECK_NOT_NULL(failed_processor);
    }

    /// Notify the StreamingDecoder that the job is finished and the
    /// StreamingProcessor should not be called anymore.
    pub unsafe fn notify_compilation_stopped(&self) {
        // This is safe to happen in pretty much any state.
        // Update `ReceivingBytes` to `Discarded`, but keep `kAborted` or
        // `Finished`.
        if matches!(self.stream_state, StreamState::ReceivingBytes) {
            self.m().stream_state = StreamState::Discarded;
        }
        let active_processor: Ptr<unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>> =
            if self.processor.to_bool() { self.processor.p() } else { self.failed_processor.p() };
        active_processor.reset::<(), (), (), ()>(Ptr::null());
        // DCHECK_NULL(processor);
        // DCHECK_NULL(failed_processor);
    }

    pub unsafe fn create(
        mut processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _processor = rt::guard(processor.p());
        make_unique_with_args_streaming_decoder(processor.p())
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/streaming_decoder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
