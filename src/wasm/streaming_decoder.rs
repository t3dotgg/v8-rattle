// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/streaming-decoder.cc, src/wasm/streaming-decoder.h

use crate::include::v8_internal::KB;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    ConstructWithImpl, Delete, NewWithIsolateAndState, allocator, default_delete, eq_unique_ptr, make_shared_2,
    make_shared_3, make_unique, make_unique_with_args_move_2, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorSectionBuffer, VectorU8Vector, vector};
use crate::src::base::logging::{check_eq_4, check_le, fatal, v8_fatal};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    ConstVector, Vector, array_vector, vector_of, vector_of_ref, vector_of_u8, vector_of_with_size,
};
use crate::src::copies::base::logging::{cmp_eq_impl_stream_state, cmp_ne_impl_stream_state};
use crate::src::copies::lib::memory::{
    make_unique_call_more_functions_can_be_serialized_callback, make_unique_decode_function_length,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::utils::utils::print_f;
use crate::src::wasm::compilation_environment::{
    CompilationEvent, CompilationEventCallback, CompilationState, ReleaseAfterFinalEvent, WireBytesStorage,
};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::leb_helper::MAX_VAR_INT32_SIZE;
use crate::src::wasm::module_decoder::{is_valid_section_code, section_name};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{CODE_SECTION_CODE, SectionCode};
use crate::src::wasm::wasm_engine::max_module_size;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_FUNCTION_SIZE;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WireBytesRef};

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
    pub vptr: *const rt::Table,
}

impl StreamingProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(STREAMING_PROCESSOR_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StreamingProcessorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Initialize anything isolate-specific in this processor. This can happen
    /// late (after passing in bytes already), but must happen before calling
    /// `finish`.
    #[inline(always)]
    pub unsafe fn initialize_isolate_specific_info(this: *mut Self, p1: *mut Isolate) {
        ((**(this as *const *const StreamingProcessorVtable)).initialize_isolate_specific_info)(this, p1)
    }

    /// Process the first 8 bytes of a WebAssembly module. Returns true if the
    /// processing finished successfully and the decoding should continue.
    #[inline(always)]
    pub unsafe fn process_module_header(this: *mut Self, bytes: ConstVector<u8>) -> bool {
        ((**(this as *const *const StreamingProcessorVtable)).process_module_header)(this, bytes)
    }

    /// Process all sections but the code section. Returns true if the processing
    /// finished successfully and the decoding should continue.
    #[inline(always)]
    pub unsafe fn process_section(
        this: *mut Self,
        section_code: SectionCode,
        bytes: ConstVector<u8>,
        offset: u32,
    ) -> bool {
        ((**(this as *const *const StreamingProcessorVtable)).process_section)(this, section_code, bytes, offset)
    }

    /// Process the start of the code section. Returns true if the processing
    /// finished successfully and the decoding should continue.
    #[inline(always)]
    pub unsafe fn process_code_section_header(
        this: *mut Self,
        num_functions: i32,
        offset: u32,
        p3: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) -> bool {
        ((**(this as *const *const StreamingProcessorVtable)).process_code_section_header)(
            this,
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
    pub unsafe fn process_function_body(this: *mut Self, bytes: ConstVector<u8>, offset: u32) -> bool {
        ((**(this as *const *const StreamingProcessorVtable)).process_function_body)(this, bytes, offset)
    }

    /// Report the end of a chunk.
    #[inline(always)]
    pub unsafe fn on_finished_chunk(this: *mut Self) {
        ((**(this as *const *const StreamingProcessorVtable)).on_finished_chunk)(this)
    }

    /// Report the end of the stream. This will be called even after an error has
    /// been detected. In any case, the parameter is the total received bytes.
    #[inline(always)]
    pub unsafe fn on_finished_stream(this: *mut Self, bytes: *mut UniqueArray<u8, *const u8>, after_error: bool) {
        ((**(this as *const *const StreamingProcessorVtable)).on_finished_stream)(this, bytes, after_error)
    }

    /// Report the abortion of the stream.
    #[inline(always)]
    pub unsafe fn on_abort(this: *mut Self) { ((**(this as *const *const StreamingProcessorVtable)).on_abort)(this) }

    /// Attempt to deserialize the module. Supports embedder caching.
    /// On successful deserialization, ownership of the `wire_bytes` vector is
    /// taken over by the deserialized module (the parameter will be reset to an
    /// empty vector); otherwise ownership stays with the caller.
    #[inline(always)]
    pub unsafe fn deserialize(
        this: *mut Self,
        module_bytes: ConstVector<u8>,
        wire_bytes: *mut UniqueArray<u8, *const u8>,
        can_finish_synchronously: bool,
    ) -> bool {
        ((**(this as *const *const StreamingProcessorVtable)).deserialize)(
            this,
            module_bytes,
            wire_bytes,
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
    pub process_module_header: unsafe fn(*mut StreamingProcessor, ConstVector<u8>) -> bool,
    pub process_section: unsafe fn(*mut StreamingProcessor, SectionCode, ConstVector<u8>, u32) -> bool,
    pub process_code_section_header:
        unsafe fn(*mut StreamingProcessor, i32, u32, shared_ptr<WireBytesStorage>, usize, usize) -> bool,
    pub process_function_body: unsafe fn(*mut StreamingProcessor, ConstVector<u8>, u32) -> bool,
    pub on_finished_chunk: unsafe fn(*mut StreamingProcessor),
    pub on_finished_stream: unsafe fn(*mut StreamingProcessor, *mut UniqueArray<u8, *const u8>, bool),
    pub on_abort: unsafe fn(*mut StreamingProcessor),
    pub deserialize: unsafe fn(*mut StreamingProcessor, ConstVector<u8>, *mut UniqueArray<u8, *const u8>, bool) -> bool,
}

pub static STREAMING_PROCESSOR_VTABLE: rt::Const<(rt::VTable<StreamingProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingProcessorVtable {
            destroy: StreamingProcessor::destroy,
            delete: |p0| unsafe {
                StreamingProcessor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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

rt::forward!(StreamingProcessor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// The StreamingDecoder takes a sequence of byte arrays, each received by a call
/// of {OnBytesReceived}, and extracts the bytes which belong to section payloads
/// and function bodies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder {
    pub vptr: *const rt::Table,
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
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StreamingDecoderVtable)).delete)(this) }

    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *const shared_ptr<NativeModule>>,
    ) {
        function::<*const __policy_storage, *const shared_ptr<NativeModule>>::assign_move(
            &raw mut (*this).more_functions_can_be_serialized_callback,
            callback,
        );
    }

    #[inline]
    pub unsafe fn url(this: *const Self) -> *const string { (*this).url.deref() }

    #[inline]
    pub unsafe fn shared_url(this: *const Self) -> shared_ptr<string, *const string> {
        shared_ptr::<string, *const string>::from_shared_ptr_copy((*this).url)
    }

    #[inline]
    pub unsafe fn set_url(this: *mut Self, url: string_view) {
        // We shouldn't modify {url} while it is being read. The API contract
        // hence states that {set_url()} must be called early.
        // Enforcing this with a CHECK is possibly racy when an attacker with an
        // in-sandbox corruption primitive performs a swapping attack. If that
        // becomes a problem, we can add a lock. As an attack mitigation, a CHECK
        // that fails most of the time is probably good enough.
        let _cmp = cmp_eq_impl_stream_state((*this).stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"stream_state_ == kReceivingBytes");
        string::assign((*this).url.arrow(), url);
        // Safely crash if a race did happen:
        let _cmp = cmp_eq_impl_stream_state((*this).stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"stream_state_ == kReceivingBytes");
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool {
        !eq_unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>(
            (*this).processor,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn module_offset(this: *const Self) -> u32 { (*this).module_offset }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoderVtable {
    pub destroy: unsafe fn(*mut StreamingDecoder),
    pub delete: unsafe fn(*mut StreamingDecoder),
}

pub static STREAMING_DECODER_VTABLE: rt::Const<(rt::VTable<StreamingDecoderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingDecoderVtable {
        destroy: StreamingDecoder::destroy,
        delete: |p0| unsafe {
            StreamingDecoder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(StreamingDecoder as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

macro_rules! trace_streaming {
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_STREAMING.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2));
        }
    };
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_STREAMING.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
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

impl SectionBuffer {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const SectionBufferVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SECTION_BUFFER_VTABLE);
        <UniqueArray<u8>>::destroy(&raw mut (*this).bytes);
        WireBytesStorage::destroy(this as *mut WireBytesStorage);
    }
}

rt::forward!(SectionBuffer as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl SectionBuffer {
    /// id: The section id.
    /// payload_length: The length of the payload.
    /// length_bytes: The section length, as it is encoded in the module bytes.
    #[inline]
    pub unsafe fn new(module_offset: u32, id: u8, payload_length: usize, length_bytes: ConstVector<u8>) -> Self {
        let mut this =
            Self { base: WireBytesStorage::new(), module_offset, bytes: rt::room!(UniqueArray<u8>), payload_offset: 0 };
        this.base.vptr = rt::table!(SECTION_BUFFER_VTABLE);
        <UniqueArray<u8>>::new_for_overwrite(
            &raw mut this.bytes,
            1usize.wrapping_add(length_bytes.size()).wrapping_add(payload_length),
        );
        this.payload_offset = 1usize.wrapping_add(length_bytes.size());
        *<UniqueArray<u8>>::begin(&raw const this.bytes).add(0) = id;
        rt::memcpy(
            <UniqueArray<u8>>::begin(&raw const this.bytes).add(1) as *mut rt::c_void,
            length_bytes.front() as *const rt::c_void,
            length_bytes.size(),
        );
        this
    }

    #[inline]
    pub unsafe fn section_code(this: *const Self) -> SectionCode {
        *<UniqueArray<u8>>::begin(&raw const (*this).bytes).add(0) as SectionCode
    }

    #[inline]
    pub unsafe fn get_code(this: *const Self, ref_: WireBytesRef) -> ConstVector<u8> {
        let offset_in_code_buffer = ref_.offset().wrapping_sub((*this).module_offset);
        Self::bytes(this)
            .sub_vector(offset_in_code_buffer as usize, offset_in_code_buffer.wrapping_add(ref_.length()) as usize)
            .to_u8_vector()
    }

    #[inline]
    pub unsafe fn get_module_bytes(this: *const Self) -> optional<ModuleWireBytes> {
        optional::<ModuleWireBytes>::new()
    }

    #[inline]
    pub unsafe fn module_offset(this: *const Self) -> u32 { (*this).module_offset }

    #[inline]
    pub unsafe fn bytes(this: *const Self) -> Vector<u8> {
        Vector::<u8>::from_span(<UniqueArray<u8>>::as_span(&raw const (*this).bytes))
    }

    #[inline]
    pub unsafe fn payload(this: *const Self) -> Vector<u8> { Self::bytes(this).add((*this).payload_offset) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { <UniqueArray<u8>>::size(&raw const (*this).bytes) }

    #[inline]
    pub unsafe fn payload_offset(this: *const Self) -> usize { (*this).payload_offset }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SectionBufferVtable {
    pub destroy: unsafe fn(*mut SectionBuffer),
    pub delete: unsafe fn(*mut SectionBuffer),
    pub get_code: unsafe fn(*const SectionBuffer, usize) -> ConstVector<u8>,
    pub get_module_bytes: unsafe fn(*const SectionBuffer) -> optional<ModuleWireBytes>,
}

pub static SECTION_BUFFER_VTABLE: rt::Const<(rt::VTable<SectionBufferVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SectionBufferVtable {
        destroy: SectionBuffer::destroy,
        delete: |p0| unsafe {
            SectionBuffer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_code: |p0, p1| unsafe { SectionBuffer::get_code(p0, rt::same_bytes(p1)) },
        get_module_bytes: SectionBuffer::get_module_bytes,
    },
},));

rt::forward!(SectionBuffer as NewWithIsolateAndState<u32, u8, usize, ConstVector<u8>>: new(module_offset: u32, id: u8, payload_length: usize, length_bytes: ConstVector<u8>) -> Self = Self::new);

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
    pub vptr: *const rt::Table,
    pub offset: usize,
}

impl DecodingState {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(DECODING_STATE_VTABLE), offset: 0 } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DecodingStateVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn dyn_read_bytes(this: *mut Self, streaming: *mut StreamingDecoder, bytes: ConstVector<u8>) -> usize {
        ((**(this as *const *const DecodingStateVtable)).read_bytes)(this, streaming, bytes)
    }

    /// Returns the next state of the streaming decoding.
    #[inline(always)]
    pub unsafe fn next(this: *mut Self, streaming: *mut StreamingDecoder) -> unique_ptr<Self, default_delete<Self>> {
        ((**(this as *const *const DecodingStateVtable)).next)(this, streaming)
    }

    /// The buffer to store the received bytes.
    #[inline(always)]
    pub unsafe fn buffer(this: *mut Self) -> Vector<u8> {
        ((**(this as *const *const DecodingStateVtable)).buffer)(this)
    }

    /// The number of bytes which were already received.
    #[inline]
    pub unsafe fn offset(this: *const Self) -> usize { (*this).offset }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: usize) { (*this).offset = value; }

    #[inline(always)]
    pub unsafe fn dyn_is_finishing_allowed(this: *const Self) -> bool {
        ((**(this as *const *const DecodingStateVtable)).is_finishing_allowed)(this)
    }

    /// A flag to indicate if finishing the streaming decoder is allowed without
    /// error.
    #[inline]
    pub unsafe fn is_finishing_allowed(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodingStateVtable {
    pub destroy: unsafe fn(*mut DecodingState),
    pub delete: unsafe fn(*mut DecodingState),
    pub read_bytes: unsafe fn(*mut DecodingState, *mut StreamingDecoder, ConstVector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodingState,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodingState) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodingState) -> bool,
}

pub static DECODING_STATE_VTABLE: rt::Const<(rt::VTable<DecodingStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DecodingStateVtable {
        destroy: DecodingState::destroy,
        delete: |p0| unsafe {
            DecodingState::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        read_bytes: DecodingState::read_bytes,
        next: |p0, p1| rt::pure_virtual(),
        buffer: |p0| rt::pure_virtual(),
        is_finishing_allowed: DecodingState::is_finishing_allowed,
    },
},));

rt::forward!(DecodingState as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub field_name: *const i8,
    pub value: usize,
    pub bytes_consumed: usize,
}

impl DecodeVarInt32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodingState::destroy(this as *mut DecodingState); }

    #[inline]
    pub unsafe fn new(max_value: usize, field_name: *const i8) -> Self {
        let mut this = Self {
            base: DecodingState::new(),
            byte_buffer: rt::room!([u8; 5]),
            max_value,
            field_name,
            value: 0,
            bytes_consumed: 0,
        };
        this.base.vptr = rt::table!(DECODE_VAR_INT32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> Vector<u8> { array_vector::<u8, 5>(&raw mut (*this).byte_buffer) }

    #[inline(always)]
    pub unsafe fn next_with_value(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        ((**(this as *const *const DecodeVarInt32Vtable)).next_with_value)(this, streaming)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeVarInt32Vtable {
    pub destroy: unsafe fn(*mut DecodeVarInt32),
    pub delete: unsafe fn(*mut DecodeVarInt32),
    pub read_bytes: unsafe fn(*mut DecodeVarInt32, *mut StreamingDecoder, ConstVector<u8>) -> usize,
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
    type_info: std::ptr::null(),
    slots: DecodeVarInt32Vtable {
        destroy: DecodeVarInt32::destroy,
        delete: |p0| unsafe {
            DecodeVarInt32::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        read_bytes: DecodeVarInt32::read_bytes,
        next: DecodeVarInt32::next,
        buffer: DecodeVarInt32::buffer,
        is_finishing_allowed: |p0| unsafe { DecodingState::is_finishing_allowed(p0 as *const DecodingState) },
        next_with_value: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeModuleHeader {
    pub base: DecodingState,
    pub byte_buffer: [u8; DecodeModuleHeader::MODULE_HEADER_SIZE],
}

impl DecodeModuleHeader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DecodingState::new(), byte_buffer: [0; Self::MODULE_HEADER_SIZE] };
        this.base.vptr = rt::table!(DECODE_MODULE_HEADER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodingState::destroy(this as *mut DecodingState); }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> Vector<u8> { array_vector::<u8, 8>(&raw mut (*this).byte_buffer) }

    /// The size of the module header.
    pub const MODULE_HEADER_SIZE: usize = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeModuleHeaderVtable {
    pub destroy: unsafe fn(*mut DecodeModuleHeader),
    pub delete: unsafe fn(*mut DecodeModuleHeader),
    pub read_bytes: unsafe fn(*mut DecodeModuleHeader, *mut StreamingDecoder, ConstVector<u8>) -> usize,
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
        type_info: std::ptr::null(),
        slots: DecodeModuleHeaderVtable {
            destroy: DecodeModuleHeader::destroy,
            delete: |p0| unsafe {
                DecodeModuleHeader::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            read_bytes: |p0, p1, p2| unsafe { DecodingState::read_bytes(p0 as *mut DecodingState, p1, p2) },
            next: DecodeModuleHeader::next,
            buffer: DecodeModuleHeader::buffer,
            is_finishing_allowed: |p0| unsafe { DecodingState::is_finishing_allowed(p0 as *const DecodingState) },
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

impl DecodeSectionID {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DecodeSectionIDVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodingState::destroy(this as *mut DecodingState); }
}

rt::forward!(DecodeSectionID as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DecodeSectionID {
    #[inline]
    pub unsafe fn new(module_offset: u32) -> Self {
        let mut this = Self { base: DecodingState::new(), id: 0, module_offset };
        this.base.vptr = rt::table!(DECODE_SECTION_ID_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> Vector<u8> { Vector::<u8>::with_data(&raw mut (*this).id, 1) }

    #[inline]
    pub unsafe fn is_finishing_allowed(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionIDVtable {
    pub destroy: unsafe fn(*mut DecodeSectionID),
    pub delete: unsafe fn(*mut DecodeSectionID),
    pub read_bytes: unsafe fn(*mut DecodeSectionID, *mut StreamingDecoder, ConstVector<u8>) -> usize,
    pub next: unsafe fn(
        *mut DecodeSectionID,
        *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub buffer: unsafe fn(*mut DecodeSectionID) -> Vector<u8>,
    pub is_finishing_allowed: unsafe fn(*const DecodeSectionID) -> bool,
}

pub static DECODE_SECTION_ID_VTABLE: rt::Const<(rt::VTable<DecodeSectionIDVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DecodeSectionIDVtable {
        destroy: DecodeSectionID::destroy,
        delete: |p0| unsafe {
            DecodeSectionID::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        read_bytes: |p0, p1, p2| unsafe { DecodingState::read_bytes(p0 as *mut DecodingState, p1, p2) },
        next: DecodeSectionID::next,
        buffer: DecodeSectionID::buffer,
        is_finishing_allowed: DecodeSectionID::is_finishing_allowed,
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

impl DecodeSectionLength {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DecodeSectionLengthVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodeVarInt32::destroy(this as *mut DecodeVarInt32); }
}

rt::forward!(DecodeSectionLength as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DecodeSectionLength {
    #[inline]
    pub unsafe fn new(id: u8, module_offset: u32) -> Self {
        let mut this = Self {
            base: DecodeVarInt32::new(max_module_size(), c"section length".as_ptr()),
            section_id: id,
            module_offset,
        };
        this.base.base.vptr = rt::table!(DECODE_SECTION_LENGTH_VTABLE);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionLengthVtable {
    pub destroy: unsafe fn(*mut DecodeSectionLength),
    pub delete: unsafe fn(*mut DecodeSectionLength),
    pub read_bytes: unsafe fn(*mut DecodeSectionLength, *mut StreamingDecoder, ConstVector<u8>) -> usize,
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
        type_info: std::ptr::null(),
        slots: DecodeSectionLengthVtable {
            destroy: DecodeSectionLength::destroy,
            delete: |p0| unsafe {
                DecodeSectionLength::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            read_bytes: |p0, p1, p2| unsafe { DecodeVarInt32::read_bytes(p0 as *mut DecodeVarInt32, p1, p2) },
            next: |p0, p1| unsafe { DecodeVarInt32::next(p0 as *mut DecodeVarInt32, p1) },
            buffer: |p0| unsafe { DecodeVarInt32::buffer(p0 as *mut DecodeVarInt32) },
            is_finishing_allowed: |p0| unsafe { DecodingState::is_finishing_allowed(p0 as *const DecodingState) },
            next_with_value: DecodeSectionLength::next_with_value,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionPayload {
    pub base: DecodingState,
    pub section_buffer: *mut SectionBuffer,
}

impl DecodeSectionPayload {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DecodeSectionPayloadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodingState::destroy(this as *mut DecodingState); }
}

rt::forward!(DecodeSectionPayload as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DecodeSectionPayload {
    #[inline]
    pub unsafe fn new(section_buffer: *mut SectionBuffer) -> Self {
        let mut this = Self { base: DecodingState::new(), section_buffer };
        this.base.vptr = rt::table!(DECODE_SECTION_PAYLOAD_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> Vector<u8> { SectionBuffer::payload((*this).section_buffer) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeSectionPayloadVtable {
    pub destroy: unsafe fn(*mut DecodeSectionPayload),
    pub delete: unsafe fn(*mut DecodeSectionPayload),
    pub read_bytes: unsafe fn(*mut DecodeSectionPayload, *mut StreamingDecoder, ConstVector<u8>) -> usize,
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
        type_info: std::ptr::null(),
        slots: DecodeSectionPayloadVtable {
            destroy: DecodeSectionPayload::destroy,
            delete: |p0| unsafe {
                DecodeSectionPayload::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            read_bytes: |p0, p1, p2| unsafe { DecodingState::read_bytes(p0 as *mut DecodingState, p1, p2) },
            next: DecodeSectionPayload::next,
            buffer: DecodeSectionPayload::buffer,
            is_finishing_allowed: |p0| unsafe { DecodingState::is_finishing_allowed(p0 as *const DecodingState) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeNumberOfFunctions {
    pub base: DecodeVarInt32,
    pub section_buffer: *mut SectionBuffer,
}

impl DecodeNumberOfFunctions {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DecodeNumberOfFunctionsVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodeVarInt32::destroy(this as *mut DecodeVarInt32); }
}

rt::forward!(DecodeNumberOfFunctions as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DecodeNumberOfFunctions {
    #[inline]
    pub unsafe fn new(section_buffer: *mut SectionBuffer) -> Self {
        let mut this = Self {
            base: DecodeVarInt32::new(V8_FLAGS.max_wasm_functions.to_i32() as usize, c"functions count".as_ptr()),
            section_buffer,
        };
        this.base.base.vptr = rt::table!(DECODE_NUMBER_OF_FUNCTIONS_VTABLE);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeNumberOfFunctionsVtable {
    pub destroy: unsafe fn(*mut DecodeNumberOfFunctions),
    pub delete: unsafe fn(*mut DecodeNumberOfFunctions),
    pub read_bytes: unsafe fn(*mut DecodeNumberOfFunctions, *mut StreamingDecoder, ConstVector<u8>) -> usize,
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
        type_info: std::ptr::null(),
        slots: DecodeNumberOfFunctionsVtable {
            destroy: DecodeNumberOfFunctions::destroy,
            delete: |p0| unsafe {
                DecodeNumberOfFunctions::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            read_bytes: |p0, p1, p2| unsafe { DecodeVarInt32::read_bytes(p0 as *mut DecodeVarInt32, p1, p2) },
            next: |p0, p1| unsafe { DecodeVarInt32::next(p0 as *mut DecodeVarInt32, p1) },
            buffer: |p0| unsafe { DecodeVarInt32::buffer(p0 as *mut DecodeVarInt32) },
            is_finishing_allowed: |p0| unsafe { DecodingState::is_finishing_allowed(p0 as *const DecodingState) },
            next_with_value: DecodeNumberOfFunctions::next_with_value,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionLength {
    pub base: DecodeVarInt32,
    pub section_buffer: *mut SectionBuffer,
    pub buffer_offset: usize,
    pub num_remaining_functions: usize,
}

impl DecodeFunctionLength {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DecodeFunctionLengthVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodeVarInt32::destroy(this as *mut DecodeVarInt32); }
}

rt::forward!(DecodeFunctionLength as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DecodeFunctionLength {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        section_buffer: *mut SectionBuffer,
        buffer_offset: usize,
        num_remaining_functions: usize,
    ) {
        *(this as *mut DecodeVarInt32) = DecodeVarInt32::new(V8_MAX_WASM_FUNCTION_SIZE, c"function body size".as_ptr());
        (*this).base.base.vptr = rt::table!(DECODE_FUNCTION_LENGTH_VTABLE);
        (*this).section_buffer = section_buffer;
        (*this).buffer_offset = buffer_offset;
        (*this).num_remaining_functions = num_remaining_functions.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionLengthVtable {
    pub destroy: unsafe fn(*mut DecodeFunctionLength),
    pub delete: unsafe fn(*mut DecodeFunctionLength),
    pub read_bytes: unsafe fn(*mut DecodeFunctionLength, *mut StreamingDecoder, ConstVector<u8>) -> usize,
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
        type_info: std::ptr::null(),
        slots: DecodeFunctionLengthVtable {
            destroy: DecodeFunctionLength::destroy,
            delete: |p0| unsafe {
                DecodeFunctionLength::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            read_bytes: |p0, p1, p2| unsafe { DecodeVarInt32::read_bytes(p0 as *mut DecodeVarInt32, p1, p2) },
            next: |p0, p1| unsafe { DecodeVarInt32::next(p0 as *mut DecodeVarInt32, p1) },
            buffer: |p0| unsafe { DecodeVarInt32::buffer(p0 as *mut DecodeVarInt32) },
            is_finishing_allowed: |p0| unsafe { DecodingState::is_finishing_allowed(p0 as *const DecodingState) },
            next_with_value: DecodeFunctionLength::next_with_value,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionBody {
    pub base: DecodingState,
    pub section_buffer: *mut SectionBuffer,
    pub buffer_offset: usize,
    pub function_body_length: usize,
    pub num_remaining_functions: usize,
    pub module_offset: u32,
}

impl DecodeFunctionBody {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DecodeFunctionBodyVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DecodingState::destroy(this as *mut DecodingState); }
}

rt::forward!(DecodeFunctionBody as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DecodeFunctionBody {
    #[inline]
    pub unsafe fn new(
        section_buffer: *mut SectionBuffer,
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
        this.base.vptr = rt::table!(DECODE_FUNCTION_BODY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> Vector<u8> {
        let remaining_buffer = SectionBuffer::bytes((*this).section_buffer).add((*this).buffer_offset);
        remaining_buffer.sub_vector(0, (*this).function_body_length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeFunctionBodyVtable {
    pub destroy: unsafe fn(*mut DecodeFunctionBody),
    pub delete: unsafe fn(*mut DecodeFunctionBody),
    pub read_bytes: unsafe fn(*mut DecodeFunctionBody, *mut StreamingDecoder, ConstVector<u8>) -> usize,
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
        type_info: std::ptr::null(),
        slots: DecodeFunctionBodyVtable {
            destroy: DecodeFunctionBody::destroy,
            delete: |p0| unsafe {
                DecodeFunctionBody::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            read_bytes: |p0, p1, p2| unsafe { DecodingState::read_bytes(p0 as *mut DecodingState, p1, p2) },
            next: DecodeFunctionBody::next,
            buffer: DecodeFunctionBody::buffer,
            is_finishing_allowed: |p0| unsafe { DecodingState::is_finishing_allowed(p0 as *const DecodingState) },
        },
    },));

impl StreamingDecoder {
    /// The buffer passed into on_bytes_received is owned by the caller.
    pub unsafe fn on_bytes_received(this: *mut Self, mut bytes: ConstVector<u8>) {
        trace_streaming!(c"OnBytesReceived(%zu bytes)\n".as_ptr(), bytes.size());
        // If {on_bytes_received} is still called after {NotifyCompilationDiscarded},
        // this is probably just unfortunate timing (the user navigating away while
        // data came in).
        if matches!((*this).stream_state, StreamState::Discarded) {
            return;
        }
        // {on_bytes_received} should not be called after {Finish} or {Abort}.
        let _cmp = cmp_eq_impl_stream_state(StreamState::ReceivingBytes, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        // Note: The bytes are passed by the embedder, and they might point into the
        // sandbox. Hence we copy them once and then process those copied bytes, to
        // avoid being vulnerable to concurrent modification.
        // Since we might not be able to store the bytes contiguously in memory,
        // remember up to two byte vectors to process after copying.
        let mut copied_bytes: [ConstVector<u8>; 2] = [ConstVector::<u8>::new(), ConstVector::<u8>::new()];
        // Fill the previous vector, growing up to 16kB. After that, allocate new
        // vectors on overflow.
        let mut last_wire_byte_vector = VectorU8Vector::back_mut(&raw mut (*this).full_wire_bytes);
        let existing_vector_size = vector::<u8, allocator<u8>>::size(last_wire_byte_vector);
        let remaining_capacity = vector::<u8, allocator<u8>>::capacity(last_wire_byte_vector)
            .max(16 * KB as usize)
            .wrapping_sub(existing_vector_size);
        let bytes_for_existing_vector = remaining_capacity.min(bytes.size());
        vector::<u8, allocator<u8>>::insert_copy_with_last_str_u8_2(
            last_wire_byte_vector,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(last_wire_byte_vector)),
            bytes.data(),
            bytes.data().add(bytes_for_existing_vector),
        );
        copied_bytes[0] = vector_of_with_size::<*mut u8, Vector<u8>>(
            vector::<u8, allocator<u8>>::data_mut(last_wire_byte_vector).add(existing_vector_size),
            bytes_for_existing_vector,
        )
        .to_u8_vector();
        if bytes.size() > bytes_for_existing_vector {
            // The previous vector's capacity is not enough to hold all new bytes, and
            // it's bigger than 16kB, so expensive to copy. Allocate a new vector for
            // the remaining bytes, growing exponentially.
            let new_capacity = bytes.size().wrapping_sub(bytes_for_existing_vector).max(2usize.wrapping_mul(vector::<
                u8,
                allocator<u8>,
            >::capacity(
                last_wire_byte_vector,
            )));
            VectorU8Vector::emplace_back_2(&raw mut (*this).full_wire_bytes);
            last_wire_byte_vector = VectorU8Vector::back_mut(&raw mut (*this).full_wire_bytes);
            vector::<u8, allocator<u8>>::reserve_4(last_wire_byte_vector, new_capacity);
            vector::<u8, allocator<u8>>::insert_copy_with_last_str_u8_2(
                last_wire_byte_vector,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(last_wire_byte_vector)),
                bytes.data().add(bytes_for_existing_vector),
                bytes.end(),
            );
            copied_bytes[1] = vector_of::<vector<u8, allocator<u8>>, u8>(last_wire_byte_vector).to_u8_vector();
        }
        // Do not access `bytes` any more after copying.
        bytes = ConstVector::<u8>::new();
        // Skip processing the bytes if we assume that we can deserialize the module
        // in the end.
        if (*this).has_compiled_module_bytes {
            return;
        }
        for vec in rt::values_in(&raw const copied_bytes) {
            let mut current: usize = 0;
            while Self::ok(this) && current < vec.size() {
                let num_bytes =
                    DecodingState::dyn_read_bytes((*this).state.arrow(), this, vec.sub_vector_from(current));
                current = current.wrapping_add(num_bytes);
                (*this).module_offset = (*this).module_offset.wrapping_add(num_bytes as u32);
                if DecodingState::offset((*this).state.arrow()) == DecodingState::buffer((*this).state.arrow()).size() {
                    unique_ptr::<DecodingState, default_delete<DecodingState>>::assign_move::<(), (), ()>(
                        &raw mut (*this).state,
                        &mut rt::scoped(DecodingState::next((*this).state.arrow(), this)).0,
                    );
                }
            }
        }
        if Self::ok(this) {
            StreamingProcessor::on_finished_chunk((*this).processor.arrow());
        }
    }
}

impl DecodingState {
    /// Reads the bytes for the current state and returns the number of read
    /// bytes.
    pub unsafe fn read_bytes(this: *mut Self, streaming: *mut StreamingDecoder, bytes: ConstVector<u8>) -> usize {
        let remaining_buf = Self::buffer(this).add(Self::offset(this));
        let num_bytes = bytes.size().min(remaining_buf.size());
        trace_streaming!(c"ReadBytes(%zu bytes)\n".as_ptr(), num_bytes);
        rt::memcpy(remaining_buf.begin() as *mut rt::c_void, bytes.front() as *const rt::c_void, num_bytes);
        Self::set_offset(this, Self::offset(this).wrapping_add(num_bytes));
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
        this: *mut Self,
        caching_callback: *const function<*const __policy_storage, *mut ModuleCachingInterface>,
        can_finish_synchronously: bool,
    ) {
        trace_streaming!(c"Finish\n".as_ptr());
        // {Finish} should not be called after {Finish} or {Abort}.
        // We check for those explicitly to understand failures like
        // https://crbug.com/462888125 better.
        let _cmp = cmp_ne_impl_stream_state(StreamState::Finished, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kFinished != stream_state_");
        let _cmp = cmp_ne_impl_stream_state(StreamState::Aborted, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kAborted != stream_state_");
        // If {Finish} is called after {NotifyCompilationDiscarded}, this is probably
        // just unfortunate timing (the user navigating away while the stream
        // finishes).
        if matches!((*this).stream_state, StreamState::Discarded) {
            return;
        }
        // Do not update the stream state yet (to `Finished`), as we will feed back
        // the wire bytes into `on_bytes_received` if deserialization fails below.
        let _cmp = cmp_eq_impl_stream_state(StreamState::ReceivingBytes, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        check_eq_4!(
            eq_unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>(
                (*this).processor,
                std::ptr::null_mut::<rt::c_void>()
            ),
            !eq_unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>(
                (*this).failed_processor,
                std::ptr::null_mut::<rt::c_void>()
            ),
            c"processor_ == nullptr == failed_processor_ != nullptr"
        );
        // If we just finished actual decoding and the byte stream ended too early,
        // the rest of this function should not see "ok()", so mark the failure now.
        // If we have cached compiled bytes, then actual decoding was skipped before,
        // so in that case we shouldn't report an error yet.
        if !(*this).has_compiled_module_bytes
            && Self::ok(this)
            && !DecodingState::dyn_is_finishing_allowed((*this).state.arrow())
        {
            Self::fail(this);
        }
        // Create a final copy of the overall wire bytes; this will finally be
        // transferred and stored in the NativeModule.
        rt::scoped!(UniqueArray<u8, *const u8>, bytes_copy = UniqueArray::<u8, *const u8>::new());
        let mut total_length: usize = 0;
        if !vector::<u8, allocator<u8>>::empty(VectorU8Vector::back_mut(&raw mut (*this).full_wire_bytes)) {
            for bytes in rt::each(
                VectorU8Vector::begin_mut(&raw mut (*this).full_wire_bytes).__i,
                VectorU8Vector::end_mut(&raw mut (*this).full_wire_bytes).__i,
            ) {
                total_length = total_length.wrapping_add(vector::<u8, allocator<u8>>::size(bytes));
            }
            if Self::ok(this) {
                // {DecodeSectionLength} enforces this with graceful error reporting.
                check_le!(total_length, max_module_size(), c"total_length <= max_module_size()");
            }
            let mut all_bytes = rt::room!(UniqueArray<u8>);
            <UniqueArray<u8>>::new_for_overwrite(&raw mut all_bytes, total_length);
            let _all_bytes = rt::guard(&raw mut all_bytes);
            let mut ptr = <UniqueArray<u8>>::begin(&raw const all_bytes);
            for bytes in rt::each(
                VectorU8Vector::begin_mut(&raw mut (*this).full_wire_bytes).__i,
                VectorU8Vector::end_mut(&raw mut (*this).full_wire_bytes).__i,
            ) {
                rt::memcpy(
                    ptr as *mut rt::c_void,
                    vector::<u8, allocator<u8>>::data_mut(bytes) as *const rt::c_void,
                    vector::<u8, allocator<u8>>::size(bytes),
                );
                ptr = ptr.add(vector::<u8, allocator<u8>>::size(bytes));
            }
            UniqueArray::<u8, *const u8>::assign_2(&raw mut bytes_copy, &raw mut all_bytes);
        }
        // If we have a caching callback, then get the serialized module now via the
        // callback and try to deserialize it.
        if Self::ok(this) && function::<*const __policy_storage, *mut ModuleCachingInterface>::to_bool(caching_callback)
        {
            // Check that the embedder did call `set_has_compiled_module_bytes` before.
            if !(*this).has_compiled_module_bytes {
                fatal!(c"When passing a caching callback, you should have called SetHasCompiledModuleBytes before to avoid compilation during streaming");
            }
            let mut caching_interface = CachingInterface::new(this, &raw mut bytes_copy, can_finish_synchronously);
            // Call the embedder.
            function::<*const __policy_storage, *mut ModuleCachingInterface>::call_2(
                caching_callback,
                &raw mut caching_interface.base,
            );
            if caching_interface.did_deserialize {
                return;
            }
            // If we did not deserialize then `wire_bytes` still holds our owned copy.
            // The embedder did not provide a cached module or deserialization failed.
            // Restart decoding using |bytes_copy|.
            // Reset {full_wire_bytes} to a single empty vector.
            VectorU8Vector::assign(
                &raw mut (*this).full_wire_bytes,
                initializer_list::<vector<u8, allocator<u8>>>::of(&rt::scoped([vector::<u8, allocator<u8>>::new()]).0),
            );
            (*this).has_compiled_module_bytes = false;
            Self::on_bytes_received(
                this,
                vector_of_ref::<UniqueArray<u8, *const u8>, ConstVector<u8>, *const u8>(&raw mut bytes_copy),
            );
            // The decoder has received all wire bytes; fall through and finish.
        }
        // Update the stream state now to disallow further calls to {Finish} or
        // {Abort}.
        let _cmp = cmp_eq_impl_stream_state(StreamState::ReceivingBytes, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        (*this).stream_state = StreamState::Finished;
        if Self::ok(this) && !DecodingState::dyn_is_finishing_allowed((*this).state.arrow()) {
            // The byte stream ended too early, we report an error.
            Self::fail(this);
        }
        // Reset the processor field before calling {on_finished_stream} so any
        // subsequent {Abort} while the foreground completion task is pending is a
        // no-op.
        let failed = !Self::ok(this);
        rt::scoped!(unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>, processor = unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new_move(if failed { &raw mut (*this).failed_processor } else { &raw mut (*this).processor }));
        {
            rt::temp!(t, UniqueArray<u8, *const u8>);
            StreamingProcessor::on_finished_stream(
                processor.arrow(),
                {
                    UniqueArray::<u8, *const u8>::construct(t.p(), &raw mut bytes_copy);
                    t.live()
                },
                failed,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachingInterface {
    pub base: ModuleCachingInterface,
    pub decoder: *mut StreamingDecoder,
    pub wire_bytes: *mut UniqueArray<u8, *const u8>,
    pub can_finish_synchronously: bool,
    pub did_try_deserialization: bool,
    pub did_deserialize: bool,
}

impl CachingInterface {
    #[inline]
    pub unsafe fn new(
        decoder: *mut StreamingDecoder,
        wire_bytes: *mut UniqueArray<u8, *const u8>,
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
        this.base.vptr = rt::table!(CACHING_INTERFACE_VTABLE);
        this
    }

    /// Public API:
    #[inline]
    pub unsafe fn get_wire_bytes(this: *const Self) -> span<u8, *const u8> {
        span::<u8, *const u8>::from_r_u8_unique_array((*this).wire_bytes)
    }

    #[inline]
    pub unsafe fn set_cached_compiled_module_bytes(this: *mut Self, module_bytes: span<u8, *const u8>) -> bool {
        if (*this).did_try_deserialization {
            fatal!(c"SetCachedCompiledModuleBytes can only be called once");
        }
        (*this).did_try_deserialization = true;
        let _cmp = cmp_eq_impl_stream_state(StreamState::ReceivingBytes, (*(*this).decoder).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == decoder->stream_state_");
        // Move {processor} to a local variable and mark the stream as
        // {Finished} before calling {Deserialize}. When
        // {can_finish_synchronously} is true, {Deserialize} can synchronously
        // finish compilation, invoke embedder callbacks (which may destroy the
        // embedder's {StreamingDecoder} reference), and destroy the
        // {AsyncCompileJob} (dropping its {StreamingDecoder} reference).
        (*(*this).decoder).stream_state = StreamState::Finished;
        rt::scoped!(unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>, processor = unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new_move(&raw mut (*(*this).decoder).processor));
        (*this).did_deserialize = StreamingProcessor::deserialize(
            processor.arrow(),
            vector_of_u8(module_bytes),
            (*this).wire_bytes,
            (*this).can_finish_synchronously,
        );
        if !(*this).did_deserialize {
            // Deserialization failed; restore {processor} and {stream_state}
            // so {Finish} can fall back to decoding and compiling the wire bytes.
            let _cmp = cmp_eq_impl_stream_state(StreamState::Finished, (*(*this).decoder).stream_state);
            rt::check!(_cmp, v8_fatal, c"StreamState::kFinished == decoder->stream_state_");
            unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::assign_move::<(), (), ()>(
                &raw mut (*(*this).decoder).processor,
                &raw mut processor,
            );
            (*(*this).decoder).stream_state = StreamState::ReceivingBytes;
        }
        (*this).did_deserialize
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachingInterfaceVtable {
    pub get_wire_bytes: unsafe fn(*const CachingInterface) -> span<u8, *const u8>,
    pub set_cached_compiled_module_bytes: unsafe fn(*mut CachingInterface, span<u8, *const u8>) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static CACHING_INTERFACE_VTABLE: rt::Const<(rt::VTable<CachingInterfaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CachingInterfaceVtable {
        get_wire_bytes: CachingInterface::get_wire_bytes,
        set_cached_compiled_module_bytes: CachingInterface::set_cached_compiled_module_bytes,
    },
},));

impl StreamingDecoder {
    pub unsafe fn abort(this: *mut Self) {
        trace_streaming!(c"Abort\n".as_ptr());
        // {Abort} is safe to happen in pretty much any state.
        (*this).stream_state = StreamState::Aborted;
        if !(*this).processor.to_bool() && !(*this).failed_processor.to_bool() {
            return;
        }
        Self::fail(this);
        StreamingProcessor::on_abort((*this).failed_processor.arrow());
        unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).failed_processor,
            std::ptr::null_mut::<StreamingProcessor>(),
        );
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

impl CallMoreFunctionsCanBeSerializedCallback {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const CallMoreFunctionsCanBeSerializedCallbackVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CALL_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_VTABLE);
        function::<*const __policy_storage, *const shared_ptr<NativeModule>>::destroy(&raw mut (*this).callback);
        weak_ptr::<NativeModule>::destroy(&raw mut (*this).native_module);
        CompilationEventCallback::destroy(this as *mut CompilationEventCallback);
    }
}

rt::forward!(CallMoreFunctionsCanBeSerializedCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallMoreFunctionsCanBeSerializedCallback {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut native_module: weak_ptr<NativeModule>,
        callback: *mut function<*const __policy_storage, *const shared_ptr<NativeModule>>,
    ) {
        let _native_module = rt::guard(&raw mut native_module);
        *(this as *mut CompilationEventCallback) = CompilationEventCallback::new();
        (*this).base.vptr = rt::table!(CALL_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_VTABLE);
        (*this).native_module = weak_ptr::<NativeModule>::new_move(&raw mut native_module);
        (*this).callback = function::<*const __policy_storage, *const shared_ptr<NativeModule>>::new_move(callback);
        (*this).cache_count = 0;
        // As a baseline we also count the modules that could be cached but
        // never reach the threshold.
        {
            rt::scoped!(
                shared_ptr<NativeModule>,
                module = weak_ptr::<NativeModule>::lock(&raw const (*this).native_module)
            );
            if module.to_bool() {
                DelayedCounterUpdates::add_sample(
                    NativeModule::counter_updates(module.arrow()),
                    rt::MemberFn::new(Counters::wasm_cache_count as unsafe fn(*mut Counters) -> *mut Histogram),
                    0,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, event: CompilationEvent) {
        if !matches!(event, CompilationEvent::FinishedCompilationChunk) {
            return;
        }
        // If the native module is still alive, get back a shared ptr and call the
        // callback.
        {
            rt::scoped!(
                shared_ptr<NativeModule>,
                native_module = weak_ptr::<NativeModule>::lock(&raw const (*this).native_module)
            );
            if native_module.to_bool() {
                DelayedCounterUpdates::add_sample(
                    NativeModule::counter_updates(native_module.arrow()),
                    rt::MemberFn::new(Counters::wasm_cache_count as unsafe fn(*mut Counters) -> *mut Histogram),
                    {
                        (*this).cache_count = (*this).cache_count.wrapping_add(1);
                        (*this).cache_count
                    },
                );
                function::<*const __policy_storage, *const shared_ptr<NativeModule>>::call_2(
                    &raw const (*this).callback,
                    &raw const native_module,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn release_after_final_event(this: *mut Self) -> ReleaseAfterFinalEvent {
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
    type_info: std::ptr::null(),
    slots: CallMoreFunctionsCanBeSerializedCallbackVtable {
        destroy: CallMoreFunctionsCanBeSerializedCallback::destroy,
        delete: |p0| unsafe {
            CallMoreFunctionsCanBeSerializedCallback::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        call: |p0, p1| unsafe { CallMoreFunctionsCanBeSerializedCallback::call(p0, CompilationEvent::from_raw(p1)) },
        release_after_final_event: |p0| unsafe {
            CallMoreFunctionsCanBeSerializedCallback::release_after_final_event(p0) as u8
        },
    },
},));

impl StreamingDecoder {
    pub unsafe fn notify_native_module_created(this: *mut Self, native_module: *const shared_ptr<NativeModule>) {
        if !function::<*const __policy_storage, *const shared_ptr<NativeModule>>::to_bool(
            &raw const (*this).more_functions_can_be_serialized_callback,
        ) {
            return;
        }
        let comp_state = NativeModule::compilation_state((*native_module).arrow());
        CompilationState::add_callback(
            comp_state,
            unique_ptr::<CompilationEventCallback, default_delete<CompilationEventCallback>>::from_unique_ptr::<
                unique_ptr<
                    CallMoreFunctionsCanBeSerializedCallback,
                    default_delete<CallMoreFunctionsCanBeSerializedCallback>,
                >,
                CallMoreFunctionsCanBeSerializedCallback,
            >(
                &mut rt::scoped(make_unique_call_more_functions_can_be_serialized_callback(
                    *native_module,
                    &raw mut (*this).more_functions_can_be_serialized_callback,
                ))
                .0,
            ),
        );
        function::<*const __policy_storage, *const shared_ptr<NativeModule>>::assign_mutrtcvoid(
            &raw mut (*this).more_functions_can_be_serialized_callback,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl DecodeVarInt32 {
    pub unsafe fn read_bytes(this: *mut Self, streaming: *mut StreamingDecoder, bytes: ConstVector<u8>) -> usize {
        let mut buf = Self::buffer(this);
        let remaining_buf = buf.add(DecodingState::offset(this as *const DecodingState));
        let mut new_bytes = bytes.size().min(remaining_buf.size());
        trace_streaming!(c"ReadBytes of a VarInt\n".as_ptr());
        rt::memcpy(remaining_buf.begin() as *mut rt::c_void, bytes.front() as *const rt::c_void, new_bytes);
        Vector::<u8>::truncate(
            &raw mut buf,
            DecodingState::offset(this as *const DecodingState).wrapping_add(new_bytes),
        );
        rt::scoped!(
            Decoder,
            decoder = Decoder::new(
                buf.to_u8_vector(),
                StreamingDecoder::module_offset(streaming)
                    .wrapping_sub(DecodingState::offset(this as *const DecodingState) as u32)
            )
        );
        (*this).value = Decoder::consume_u32v(&raw mut decoder, (*this).field_name) as usize;
        if Decoder::failed(&raw const decoder) {
            if new_bytes == remaining_buf.size() {
                // We only report an error if we read all bytes.
                StreamingDecoder::fail(streaming);
            }
            DecodingState::set_offset(
                this as *mut DecodingState,
                DecodingState::offset(this as *const DecodingState).wrapping_add(new_bytes),
            );
            return new_bytes;
        }
        // The number of bytes we actually needed to read.
        (*this).bytes_consumed = rt::ptr_diff(Decoder::pc(&raw const decoder), buf.begin()) as usize;
        trace_streaming!(c"  ==> %zu bytes consumed\n".as_ptr(), (*this).bytes_consumed);
        // We read all the bytes we needed.
        new_bytes = (*this).bytes_consumed.wrapping_sub(DecodingState::offset(this as *const DecodingState));
        // Set the offset to the buffer size to signal that we are at the end of this
        // section.
        DecodingState::set_offset(this as *mut DecodingState, Self::buffer(this).size());
        new_bytes
    }

    pub unsafe fn next(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if (*this).value > (*this).max_value {
            return StreamingDecoder::to_error_state(streaming);
        }
        Self::next_with_value(this, streaming)
    }
}

impl DecodeModuleHeader {
    pub unsafe fn next(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeModuleHeader\n".as_ptr());
        StreamingDecoder::process_module_header(streaming);
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
            unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>,
            DecodeSectionID,
        >(
            &mut rt::scoped(
                make_unique::<DecodeSectionID, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                    DecodeSectionID::new(StreamingDecoder::module_offset(streaming)),
                ),
            )
            .0,
        )
    }
}

impl DecodeSectionID {
    pub unsafe fn next(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        if FlagValues::TRACE_WASM_STREAMING.to_bool() {
            print_f(
                c"DecodeSectionID: %u (%s)\n".as_ptr(),
                rt::va!((*this).id as i32, section_name((*this).id as SectionCode)),
            );
        }
        if !is_valid_section_code((*this).id) {
            return StreamingDecoder::to_error_state(streaming);
        }
        if (*this).id as i32 == CODE_SECTION_CODE as i32 {
            // Explicitly check for multiple code sections as module decoder never
            // sees the code section and hence cannot track this section.
            if (*streaming).code_section_processed {
                return StreamingDecoder::to_error_state(streaming);
            }
            (*streaming).code_section_processed = true;
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr_decode_section_length(
            &mut rt::scoped(make_unique::<
                DecodeSectionLength,
                unique_ptr<DecodeSectionLength, default_delete<DecodeSectionLength>>,
            >(DecodeSectionLength::new((*this).id, (*this).module_offset)))
            .0,
        )
    }
}

impl DecodeSectionLength {
    pub unsafe fn next_with_value(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeSectionLength(%zu)\n".as_ptr(), (*this).base.value);
        // Check if this section fits into the overall module length limit.
        // Note: {this->module_offset_} is the position of the section ID byte,
        // {streaming->module_offset_} is the start of the section's payload (i.e.
        // right after the just-decoded section length varint).
        // The latter can already exceed the max module size, when the previous
        // section barely fit into it, and this new section's ID or length crossed
        // the threshold.
        let payload_start = StreamingDecoder::module_offset(streaming);
        let max_size = max_module_size();
        if payload_start as usize > max_size || max_size.wrapping_sub(payload_start as usize) < (*this).base.value {
            return StreamingDecoder::to_error_state(streaming);
        }
        let buf = StreamingDecoder::create_new_buffer(
            streaming,
            (*this).module_offset,
            (*this).section_id,
            (*this).base.value,
            DecodeVarInt32::buffer(this as *mut DecodeVarInt32)
                .sub_vector(0, (*this).base.bytes_consumed)
                .to_u8_vector(),
        );
        if (*this).base.value == 0 {
            if (*this).section_id as i32 == CODE_SECTION_CODE as i32 {
                return StreamingDecoder::to_error_state(streaming);
            }
            // Process section without payload as well, to enforce section order and
            // other feature checks specific to each individual section.
            StreamingDecoder::process_section(streaming, buf);
            if !StreamingDecoder::ok(streaming) {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            // There is no payload, we go to the next section immediately.
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
                unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>,
                DecodeSectionID,
            >(
                &mut rt::scoped(make_unique::<
                    DecodeSectionID,
                    unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>,
                >(DecodeSectionID::new((*streaming).module_offset)))
                .0,
            );
        }
        if (*this).section_id as i32 == CODE_SECTION_CODE as i32 {
            // We reached the code section. All functions of the code section are put
            // into the same SectionBuffer.
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr_decode_number_of_functions(&mut rt::scoped(make_unique::<DecodeNumberOfFunctions, unique_ptr<DecodeNumberOfFunctions, default_delete<DecodeNumberOfFunctions>>>(DecodeNumberOfFunctions::new(buf))).0);
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
            unique_ptr<DecodeSectionPayload, default_delete<DecodeSectionPayload>>,
            DecodeSectionPayload,
        >(
            &mut rt::scoped(make_unique::<
                DecodeSectionPayload,
                unique_ptr<DecodeSectionPayload, default_delete<DecodeSectionPayload>>,
            >(DecodeSectionPayload::new(buf)))
            .0,
        )
    }
}

impl DecodeSectionPayload {
    pub unsafe fn next(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeSectionPayload\n".as_ptr());
        StreamingDecoder::process_section(streaming, (*this).section_buffer);
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
            unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>,
            DecodeSectionID,
        >(
            &mut rt::scoped(
                make_unique::<DecodeSectionID, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                    DecodeSectionID::new(StreamingDecoder::module_offset(streaming)),
                ),
            )
            .0,
        )
    }
}

impl DecodeNumberOfFunctions {
    pub unsafe fn next_with_value(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeNumberOfFunctions(%zu)\n".as_ptr(), (*this).base.value);
        // Copy the bytes we read into the section buffer.
        let payload_buf = SectionBuffer::payload((*this).section_buffer);
        if payload_buf.size() < (*this).base.bytes_consumed {
            return StreamingDecoder::to_error_state(streaming);
        }
        rt::memcpy(
            payload_buf.begin() as *mut rt::c_void,
            DecodeVarInt32::buffer(this as *mut DecodeVarInt32).begin() as *const rt::c_void,
            (*this).base.bytes_consumed,
        );
        let code_section_start = (SectionBuffer::module_offset((*this).section_buffer) as usize)
            .wrapping_add(SectionBuffer::payload_offset((*this).section_buffer));
        let code_section_len = payload_buf.size();
        StreamingDecoder::start_code_section(
            streaming,
            (*this).base.value as i32,
            <shared_ptr<WireBytesStorage>>::from_shared_ptr_copy::<SectionBuffer>(*VectorSectionBuffer::back_mut(
                &raw mut (*streaming).section_buffers,
            )),
            code_section_start,
            code_section_len,
        );
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // {value} is the number of functions.
        if (*this).base.value == 0 {
            if payload_buf.size() != (*this).base.bytes_consumed {
                return StreamingDecoder::to_error_state(streaming);
            }
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
                unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>,
                DecodeSectionID,
            >(
                &mut rt::scoped(make_unique::<
                    DecodeSectionID,
                    unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>,
                >(DecodeSectionID::new(StreamingDecoder::module_offset(streaming))))
                .0,
            );
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
            unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>>,
            DecodeFunctionLength,
        >(
            &mut rt::scoped(make_unique_decode_function_length(
                (*this).section_buffer,
                SectionBuffer::payload_offset((*this).section_buffer).wrapping_add((*this).base.bytes_consumed),
                (*this).base.value,
            ))
            .0,
        )
    }
}

impl DecodeFunctionLength {
    pub unsafe fn next_with_value(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeFunctionLength(%zu)\n".as_ptr(), (*this).base.value);
        // Copy the bytes we consumed into the section buffer.
        let fun_length_buffer = SectionBuffer::bytes((*this).section_buffer).add((*this).buffer_offset);
        if fun_length_buffer.size() < (*this).base.bytes_consumed {
            return StreamingDecoder::to_error_state(streaming);
        }
        rt::memcpy(
            fun_length_buffer.begin() as *mut rt::c_void,
            DecodeVarInt32::buffer(this as *mut DecodeVarInt32).begin() as *const rt::c_void,
            (*this).base.bytes_consumed,
        );
        // {value} is the length of the function.
        if (*this).base.value == 0 {
            return StreamingDecoder::to_error_state(streaming);
        }
        if (*this).buffer_offset.wrapping_add((*this).base.bytes_consumed).wrapping_add((*this).base.value)
            > SectionBuffer::length((*this).section_buffer)
        {
            return StreamingDecoder::to_error_state(streaming);
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
            unique_ptr<DecodeFunctionBody, default_delete<DecodeFunctionBody>>,
            DecodeFunctionBody,
        >(
            &mut rt::scoped(make_unique::<
                DecodeFunctionBody,
                unique_ptr<DecodeFunctionBody, default_delete<DecodeFunctionBody>>,
            >(DecodeFunctionBody::new(
                (*this).section_buffer,
                (*this).buffer_offset.wrapping_add((*this).base.bytes_consumed),
                (*this).base.value,
                (*this).num_remaining_functions,
                StreamingDecoder::module_offset(streaming),
            )))
            .0,
        )
    }
}

impl DecodeFunctionBody {
    pub unsafe fn next(
        this: *mut Self,
        streaming: *mut StreamingDecoder,
    ) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        trace_streaming!(c"DecodeFunctionBody\n".as_ptr());
        StreamingDecoder::process_function_body(streaming, Self::buffer(this).to_u8_vector(), (*this).module_offset);
        if !StreamingDecoder::ok(streaming) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let end_offset = (*this).buffer_offset.wrapping_add((*this).function_body_length);
        if (*this).num_remaining_functions > 0 {
            return unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
                unique_ptr<DecodeFunctionLength, default_delete<DecodeFunctionLength>>,
                DecodeFunctionLength,
            >(
                &mut rt::scoped(make_unique_decode_function_length(
                    (*this).section_buffer,
                    end_offset,
                    (*this).num_remaining_functions,
                ))
                .0,
            );
        }
        // We just read the last function body. Continue with the next section.
        if end_offset != SectionBuffer::length((*this).section_buffer) {
            return StreamingDecoder::to_error_state(streaming);
        }
        unique_ptr::<DecodingState, default_delete<DecodingState>>::from_unique_ptr::<
            unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>,
            DecodeSectionID,
        >(
            &mut rt::scoped(
                make_unique::<DecodeSectionID, unique_ptr<DecodeSectionID, default_delete<DecodeSectionID>>>(
                    DecodeSectionID::new(StreamingDecoder::module_offset(streaming)),
                ),
            )
            .0,
        )
    }
}

impl StreamingDecoder {
    pub unsafe fn construct(
        this: *mut Self,
        mut processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>,
    ) {
        let _processor = rt::guard(&raw mut processor);
        (*this).vptr = rt::table!(STREAMING_DECODER_VTABLE);
        (*this).stream_state = StreamState::ReceivingBytes;
        (*this).processor =
            unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new_move(&raw mut processor);
        (*this).failed_processor = unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new();
        (*this).state = unique_ptr::<DecodingState, default_delete<DecodingState>>::with_p(rt::new_at(
            rt::operator_new(size_of::<DecodeModuleHeader>()) as *mut DecodeModuleHeader,
            DecodeModuleHeader::new(),
        )
            as *mut DecodingState);
        (*this).section_buffers = VectorSectionBuffer::new();
        (*this).code_section_processed = false;
        (*this).module_offset = 0;
        (*this).full_wire_bytes = {
            VectorU8Vector::from_initializer_list_u8(initializer_list::<vector<u8, allocator<u8>>>::of(
                &rt::scoped([vector::<u8, allocator<u8>>::new()]).0,
            ))
        };
        (*this).has_compiled_module_bytes = false;
        (*this).url = make_shared_2::<string>();
        (*this).more_functions_can_be_serialized_callback =
            function::<*const __policy_storage, *const shared_ptr<NativeModule>>::new();
    }
}

rt::forward!(StreamingDecoder as ConstructWithImpl<unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>>: construct(this: *mut Self, processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>) = Self::construct);

impl StreamingDecoder {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(STREAMING_DECODER_VTABLE);
        function::<*const __policy_storage, *const shared_ptr<NativeModule>>::destroy(
            &raw mut (*this).more_functions_can_be_serialized_callback,
        );
        <shared_ptr<string>>::destroy(&raw mut (*this).url);
        VectorU8Vector::destroy_2(&raw mut (*this).full_wire_bytes);
        VectorSectionBuffer::destroy_2(&raw mut (*this).section_buffers);
        unique_ptr::<DecodingState, default_delete<DecodingState>>::destroy::<(), (), ()>(&raw mut (*this).state);
        unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::destroy::<(), (), ()>(
            &raw mut (*this).failed_processor,
        );
        unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::destroy::<(), (), ()>(
            &raw mut (*this).processor,
        );
    }

    /// Initialize anything isolate-specific in this decoder. This can happen late
    /// (after passing in bytes already), but must happen before calling `finish`.
    pub unsafe fn initialize_isolate_specific_info(this: *mut Self, isolate: *mut Isolate) {
        let failed = !Self::ok(this);
        let processor: *mut StreamingProcessor =
            if failed { (*this).failed_processor.get() } else { (*this).processor.get() };
        StreamingProcessor::initialize_isolate_specific_info(processor, isolate);
    }

    pub unsafe fn set_has_compiled_module_bytes(this: *mut Self) {
        let has_wire_bytes = VectorU8Vector::size(&raw const (*this).full_wire_bytes) > 1
            || (VectorU8Vector::size(&raw const (*this).full_wire_bytes) == 1
                && !vector::<u8, allocator<u8>>::empty(VectorU8Vector::index_mut(&raw mut (*this).full_wire_bytes, 0)));
        if has_wire_bytes {
            fatal!(c"SetHasCompiledModuleBytes has to be called before OnBytesReceived");
        }
        (*this).has_compiled_module_bytes = true;
    }

    /// Creates a buffer for the next section of the module.
    pub unsafe fn create_new_buffer(
        this: *mut Self,
        module_offset: u32,
        section_id: u8,
        length: usize,
        length_bytes: ConstVector<u8>,
    ) -> *mut SectionBuffer {
        // Section buffers are allocated in the same order they appear in the module,
        // they will be processed and later on concatenated in that same order.
        VectorSectionBuffer::emplace_back_10::<*mut shared_ptr<SectionBuffer>>(
            &raw mut (*this).section_buffers,
            &mut rt::scoped(make_shared_3::<
                u32,
                u8,
                usize,
                ConstVector<u8>,
                SectionBuffer,
                u32,
                *mut u8,
                *mut usize,
                *mut ConstVector<u8>,
            >(module_offset, section_id, length, length_bytes))
            .0,
        );
        (*VectorSectionBuffer::back_mut(&raw mut (*this).section_buffers)).get()
    }

    pub unsafe fn to_error_state(this: *mut Self) -> unique_ptr<DecodingState, default_delete<DecodingState>> {
        Self::fail(this);
        unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    pub unsafe fn process_module_header(this: *mut Self) {
        if !Self::ok(this) {
            return;
        }
        if !StreamingProcessor::process_module_header(
            (*this).processor.arrow(),
            DecodingState::buffer((*this).state.arrow()).to_u8_vector(),
        ) {
            Self::fail(this);
        }
    }

    pub unsafe fn process_section(this: *mut Self, buffer: *mut SectionBuffer) {
        if !Self::ok(this) {
            return;
        }
        if !StreamingProcessor::process_section(
            (*this).processor.arrow(),
            SectionBuffer::section_code(buffer),
            SectionBuffer::payload(buffer).to_u8_vector(),
            SectionBuffer::module_offset(buffer).wrapping_add(SectionBuffer::payload_offset(buffer) as u32),
        ) {
            Self::fail(this);
        }
    }

    pub unsafe fn start_code_section(
        this: *mut Self,
        num_functions: i32,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        if !Self::ok(this) {
            return;
        }
        // The offset passed to {process_code_section_header} is an error offset and
        // not the start offset of a buffer. Therefore we need the -1 here.
        if !StreamingProcessor::process_code_section_header(
            (*this).processor.arrow(),
            num_functions,
            Self::module_offset(this).wrapping_sub(1),
            <shared_ptr<WireBytesStorage>>::new_move(&raw mut wire_bytes_storage),
            code_section_start,
            code_section_length,
        ) {
            Self::fail(this);
        }
    }

    pub unsafe fn process_function_body(this: *mut Self, bytes: ConstVector<u8>, module_offset: u32) {
        if !Self::ok(this) {
            return;
        }
        if !StreamingProcessor::process_function_body((*this).processor.arrow(), bytes, module_offset) {
            Self::fail(this);
        }
    }

    pub unsafe fn fail(this: *mut Self) {
        // {Fail} is called as part of {Finish} and {Abort}, so we can be in any
        // state. But we must still have a processor, i.e.  {Abort} or {Finish} have
        // not completed yet.
        if !eq_unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>(
            (*this).processor,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::assign_move::<(), (), ()>(
                &raw mut (*this).failed_processor,
                &raw mut (*this).processor,
            );
        }
    }

    /// Notify the StreamingDecoder that the job is finished and the
    /// StreamingProcessor should not be called anymore.
    pub unsafe fn notify_compilation_stopped(this: *mut Self) {
        // This is safe to happen in pretty much any state.
        // Update `ReceivingBytes` to `Discarded`, but keep `Aborted` or
        // `Finished`.
        if matches!((*this).stream_state, StreamState::ReceivingBytes) {
            (*this).stream_state = StreamState::Discarded;
        }
        let active_processor: *mut unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>> =
            if (*this).processor.to_bool() { &raw mut (*this).processor } else { &raw mut (*this).failed_processor };
        unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::reset_ptr::<(), (), ()>(
            active_processor,
            std::ptr::null_mut::<StreamingProcessor>(),
        );
    }

    pub unsafe fn create(
        mut processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _processor = rt::guard(&raw mut processor);
        make_unique_with_args_move_2::<unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>, Self>(
            &raw mut processor,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/streaming_decoder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
