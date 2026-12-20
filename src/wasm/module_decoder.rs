// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder.cc, src/wasm/module-decoder.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_metrics::WasmModuleDecoded;
use crate::include::v8_platform::{
    JobDelegate, JobDelegateVtable, JobHandleVtable, JobTask, JobTaskVtable, Platform, TaskPriority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseI32, AtomicBaseTrue, AtomicBaseWasmDetectedFeatures, AtomicI32, MEMORY_ORDER_RELAXED, atomic,
};
use crate::lib::functional::function_3;
use crate::lib::map::{MapI8UniqueArrayVector, __map_iterator};
use crate::lib::memory::{
    UniquePtrJobHandle, UniquePtrJobTask, UniquePtrModuleDecoderImpl, UniquePtrValidateFunctionsTask, shared_ptr,
};
use crate::lib::optional::{OptionalMoveBaseWasmModuleDecoded, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_92_VALUE, source_location};
use crate::lib::string::basic_string;
use crate::lib::tree::TreeIteratorI8UniqueArrayVector;
use crate::lib::utility::PairWasmModuleSignatureStorage;
use crate::lib::vector::{VectorCustomSectionOffset, VectorI8UniqueArrayAllocator, VectorWasmFunction};
use crate::opaque::EmptyNamesTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{UNIMPLEMENTED_CODE_MESSAGE, fatal_no_security_impact, unimplemented};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::{StrongAlias, eq};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::MAX_INT;
use crate::src::copies::lib::memory::{make_unique_module_decoder_impl, make_unique_validate_functions_task};
use crate::src::copies::lib::utility::make_pair_wasm_module_signature_storage;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::logging::metrics::Recorder;
use crate::src::objects::contexts::NativeContext;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::decoder::{Decoder, ITracer, NO_TRACE};
use crate::src::wasm::function_body_decoder::{FunctionBody, validate_function_body};
use crate::src::wasm::module_decoder_impl::{
    ModuleDecoderImpl, WasmSectionIterator, consume_string, identify_unknown_section_internal, validate_utf8,
};
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_constants::{
    BRANCH_HINTS_SECTION_CODE, BRANCH_HINTS_STRING, BUILD_ID_SECTION_CODE, BUILD_ID_STRING, CODE_SECTION_CODE,
    COMPILATION_PRIORITY_SECTION_CODE, COMPILATION_PRIORITY_STRING, DATA_COUNT_SECTION_CODE, DATA_SECTION_CODE,
    DEBUG_INFO_SECTION_CODE, DEBUG_INFO_STRING, ELEMENT_SECTION_CODE, EXPORT_SECTION_CODE,
    EXTERNAL_DEBUG_INFO_SECTION_CODE, EXTERNAL_DEBUG_INFO_STRING, FUNCTION_SECTION_CODE, GLOBAL_SECTION_CODE,
    IMPORT_SECTION_CODE, INST_TRACE_SECTION_CODE, INST_TRACE_STRING, LAST_KNOWN_MODULE_SECTION, MEMORY_SECTION_CODE,
    NAME_SECTION_CODE, NAME_STRING, NameSectionKindCode, SOURCE_MAPPING_URL_SECTION_CODE, SOURCE_MAPPING_URL_STRING,
    START_SECTION_CODE, STRING_REF_SECTION_CODE, SectionCode, TABLE_SECTION_CODE, TAG_SECTION_CODE, TYPE_SECTION_CODE,
    UNKNOWN_SECTION_CODE,
};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{V8_MAX_WASM_MODULE_SIZE, V8_MAX_WASM_TYPES};
use crate::src::wasm::wasm_module::{AdaptiveMap, MAX_KEY, ModuleWireBytes, TruncatedUserString, WasmModule, WireBytesRef};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::zone::zone::Zone;

#[inline]
pub unsafe fn is_valid_section_code(byte: u8) -> bool {
    // Allow everything within [UNKNOWN_SECTION_CODE, LAST_KNOWN_MODULE_SECTION].
    const { assert!(UNKNOWN_SECTION_CODE as i32 == 0) };
    byte as i32 <= LAST_KNOWN_MODULE_SECTION as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodedNameSection {
    pub local_names: AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    pub label_names: AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    pub type_names: AdaptiveMap<WireBytesRef>,
    pub table_names: AdaptiveMap<WireBytesRef>,
    pub memory_names: AdaptiveMap<WireBytesRef>,
    pub global_names: AdaptiveMap<WireBytesRef>,
    pub element_segment_names: AdaptiveMap<WireBytesRef>,
    pub data_segment_names: AdaptiveMap<WireBytesRef>,
    pub field_names: AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    pub tag_names: AdaptiveMap<WireBytesRef>,
}

impl DecodedNameSection {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).tag_names);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::destroy(&raw mut (*this).field_names);
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).data_segment_names);
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).element_segment_names);
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).global_names);
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).memory_names);
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).table_names);
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).type_names);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::destroy(&raw mut (*this).label_names);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::destroy(&raw mut (*this).local_names);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for DecodedNameSection {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DecodedNameSection::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DecodingMethod {
    Sync,
    Async,
    SyncStream,
    AsyncStream,
    Deserialize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSectionOffset {
    pub section: WireBytesRef,
    pub name: WireBytesRef,
    pub payload: WireBytesRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoder {
    pub impl_: UniquePtrModuleDecoderImpl,
}

impl ModuleDecoder {
    #[inline]
    pub unsafe fn module(this: *const Self) -> *mut WasmModule { (*Self::shared_module(this)).get() }
}

pub unsafe fn section_name(code: SectionCode) -> *const i8 {
    match code {
        UNKNOWN_SECTION_CODE => c"Unknown".as_ptr(),
        TYPE_SECTION_CODE => c"Type".as_ptr(),
        IMPORT_SECTION_CODE => c"Import".as_ptr(),
        FUNCTION_SECTION_CODE => c"Function".as_ptr(),
        TABLE_SECTION_CODE => c"Table".as_ptr(),
        MEMORY_SECTION_CODE => c"Memory".as_ptr(),
        GLOBAL_SECTION_CODE => c"Global".as_ptr(),
        EXPORT_SECTION_CODE => c"Export".as_ptr(),
        START_SECTION_CODE => c"Start".as_ptr(),
        CODE_SECTION_CODE => c"Code".as_ptr(),
        ELEMENT_SECTION_CODE => c"Element".as_ptr(),
        DATA_SECTION_CODE => c"Data".as_ptr(),
        TAG_SECTION_CODE => c"Tag".as_ptr(),
        STRING_REF_SECTION_CODE => c"StringRef".as_ptr(),
        DATA_COUNT_SECTION_CODE => c"DataCount".as_ptr(),
        NAME_SECTION_CODE => NAME_STRING.p() as *const i8,
        SOURCE_MAPPING_URL_SECTION_CODE => SOURCE_MAPPING_URL_STRING.p() as *const i8,
        DEBUG_INFO_SECTION_CODE => DEBUG_INFO_STRING.p() as *const i8,
        EXTERNAL_DEBUG_INFO_SECTION_CODE => EXTERNAL_DEBUG_INFO_STRING.p() as *const i8,
        BUILD_ID_SECTION_CODE => BUILD_ID_STRING.p() as *const i8,
        INST_TRACE_SECTION_CODE => INST_TRACE_STRING.p() as *const i8,
        BRANCH_HINTS_SECTION_CODE => BRANCH_HINTS_STRING.p() as *const i8,
        COMPILATION_PRIORITY_SECTION_CODE => COMPILATION_PRIORITY_STRING.p() as *const i8,
        _ => c"<unknown>".as_ptr(),
    }
}

pub unsafe fn decode_wasm_module_isolate(
    ret: *mut Result<shared_ptr<WasmModule>>,
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    validate_functions: bool,
    decoding_method: DecodingMethod,
    detected_features: *mut WasmDetectedFeatures,
) {
    rt::object!(delayed_counters = DelayedCounterUpdates::construct());
    let mut metrics_event = optional_2::<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>::new();
    decode_wasm_module_delayed_counter_updates(
        ret,
        enabled_features,
        wire_bytes,
        validate_functions,
        delayed_counters,
        &raw mut metrics_event,
        decoding_method,
        detected_features,
    );
    let _result = rt::guard(ret);
    DelayedCounterUpdates::publish(delayed_counters, isolate);
    Recorder::add_main_thread_event_wasm_module_decoded(
        (*Isolate::metrics_recorder(isolate)).arrow(),
        optional_2::<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>::value_mut_4(&raw mut metrics_event),
        Isolate::get_or_register_recorder_context_id(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        ),
    );
    core::mem::forget(_result);
}

pub unsafe fn decode_wasm_module_delayed_counter_updates(
    ret: *mut Result<shared_ptr<WasmModule>>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    validate_functions: bool,
    delayed_counters: *mut DelayedCounterUpdates,
    metrics_event: *mut optional_2<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>,
    decoding_method: DecodingMethod,
    detected_features: *mut WasmDetectedFeatures,
) {
    let module_size_histogram: rt::MemberFn =
        rt::MemberFn::new(Counters::wasm_wasm_module_size_bytes as unsafe fn(*mut Counters) -> *mut Histogram);
    const { assert!(V8_MAX_WASM_MODULE_SIZE < MAX_INT as usize) };
    DelayedCounterUpdates::add_sample(delayed_counters, module_size_histogram, wire_bytes.size() as i32);
    let mut start = TimeTicks::new();
    if TimeTicks::is_high_resolution() {
        start = TimeTicks::now();
    }
    decode_wasm_module(ret, enabled_features, wire_bytes, validate_functions, detected_features);
    let _result = rt::guard(ret);
    if Result::<shared_ptr<WasmModule>>::ok(ret) {
        let histogram: rt::MemberFn =
            rt::MemberFn::new(Counters::wasm_functions_per_wasm_module as unsafe fn(*mut Counters) -> *mut Histogram);
        DelayedCounterUpdates::add_sample(
            delayed_counters,
            histogram,
            (*(*Result::<shared_ptr<WasmModule>>::value(ret)).arrow()).num_declared_functions as i32,
        );
    }
    // Record event metrics.
    optional_2::<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>::emplace_move_3(
        metrics_event,
        &mut WasmModuleDecoded {
            async_: matches!(decoding_method, DecodingMethod::Async | DecodingMethod::AsyncStream),
            streamed: matches!(decoding_method, DecodingMethod::SyncStream | DecodingMethod::AsyncStream),
            success: Result::<shared_ptr<WasmModule>>::ok(ret),
            module_size_in_bytes: wire_bytes.size(),
            function_count: if Result::<shared_ptr<WasmModule>>::ok(ret) {
                (*(*Result::<shared_ptr<WasmModule>>::value(ret)).arrow()).num_declared_functions
            } else {
                0u32
            } as usize,
            wall_clock_duration_in_us: -1,
        },
    );
    if !start.base.is_null() {
        let duration = TimeTicks::now().base.sub(start);
        (*optional_2::<WasmModuleDecoded, OptionalMoveBaseWasmModuleDecoded>::arrow_mut_4(metrics_event))
            .wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
    }
    core::mem::forget(_result);
}

pub unsafe fn decode_wasm_module(
    ret: *mut Result<shared_ptr<WasmModule>>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    validate_functions: bool,
    detected_features: *mut WasmDetectedFeatures,
) {
    rt::object!(decoder = ModuleDecoderImpl::construct(enabled_features, wire_bytes, detected_features, *NO_TRACE.p()));
    ModuleDecoderImpl::decode_module(ret, decoder, validate_functions);
    let _result = rt::guard(ret);
    core::mem::forget(_result);
}

pub unsafe fn decode_wasm_module_for_disassembler(
    ret: *mut Result<shared_ptr<WasmModule>>,
    wire_bytes: ConstVector<u8>,
    tracer: *mut ITracer,
) {
    let no_validate_functions = false;
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(
        decoder = ModuleDecoderImpl::construct(
            WasmEnabledFeatures::all(),
            wire_bytes,
            &raw mut unused_detected_features,
            tracer
        )
    );
    ModuleDecoderImpl::decode_module(ret, decoder, no_validate_functions);
}

impl ModuleDecoder {
    pub unsafe fn construct(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: *mut WasmDetectedFeatures,
    ) {
        (*this).impl_ = make_unique_module_decoder_impl(
            enabled_features,
            ConstVector::<u8>::new(),
            detected_features,
            *NO_TRACE.p(),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrModuleDecoderImpl::destroy::<(), (), ()>(&raw mut (*this).impl_);
    }

    pub unsafe fn shared_module(this: *const Self) -> *const shared_ptr<WasmModule> {
        ModuleDecoderImpl::shared_module((*this).impl_.arrow())
    }

    pub unsafe fn decode_module_header(this: *mut Self, bytes: ConstVector<u8>) {
        ModuleDecoderImpl::decode_module_header((*this).impl_.arrow(), bytes);
    }

    pub unsafe fn decode_section(this: *mut Self, section_code: SectionCode, bytes: ConstVector<u8>, offset: u32) {
        ModuleDecoderImpl::decode_section((*this).impl_.arrow(), section_code, bytes, offset);
    }

    pub unsafe fn decode_function_body(this: *mut Self, index: u32, length: u32, offset: u32) {
        ModuleDecoderImpl::decode_function_body((*this).impl_.arrow(), index, length, offset);
    }

    pub unsafe fn start_code_section(this: *mut Self, section_bytes: WireBytesRef) {
        ModuleDecoderImpl::start_code_section((*this).impl_.arrow(), section_bytes);
    }

    pub unsafe fn check_functions_count(this: *mut Self, functions_count: u32, error_offset: u32) -> bool {
        ModuleDecoderImpl::check_functions_count((*this).impl_.arrow(), functions_count, error_offset)
    }

    pub unsafe fn finish_decoding(ret: *mut Result<shared_ptr<WasmModule>>, this: *mut Self) {
        ModuleDecoderImpl::finish_decoding(ret, (*this).impl_.arrow());
    }

    /// Translates the unknown section that decoder is pointing to to an extended
    /// SectionCode if the unknown section is known to decoder.
    /// The decoder is expected to point after the section length and just before
    /// the identifier string of the unknown section.
    /// The return value is the number of bytes that were consumed.
    pub unsafe fn identify_unknown_section(
        decoder: *mut Self,
        bytes: ConstVector<u8>,
        offset: u32,
        result: *mut SectionCode,
    ) -> usize {
        if !Self::ok(decoder) {
            return 0;
        }
        Decoder::reset((*decoder).impl_.arrow() as *mut Decoder, bytes, offset);
        *result = identify_unknown_section_internal((*decoder).impl_.get() as *mut Decoder, *NO_TRACE.p());
        rt::ptr_diff(Decoder::pc((*decoder).impl_.arrow() as *const Decoder), bytes.begin()) as usize
    }

    pub unsafe fn ok(this: *const Self) -> bool { Decoder::ok((*this).impl_.arrow() as *const Decoder) }
}

pub unsafe fn decode_wasm_signature_for_testing(
    ret: *mut Result<PairWasmModuleSignatureStorage>,
    enabled_features: WasmEnabledFeatures,
    bytes: ConstVector<u8>,
) {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(
        decoder =
            ModuleDecoderImpl::construct(enabled_features, bytes, &raw mut unused_detected_features, *NO_TRACE.p())
    );
    let mut sig = ModuleDecoderImpl::decode_function_signature_for_testing(decoder, bytes.begin());
    {
        rt::temp!(t, PairWasmModuleSignatureStorage);
        make_pair_wasm_module_signature_storage(
            t.p(),
            &raw mut (*(*ModuleDecoderImpl::shared_module(decoder)).arrow()).signature_storage,
            &raw mut sig,
        );
        Decoder::to_result::<PairWasmModuleSignatureStorage>(ret, decoder as *mut Decoder, t.live());
    }
}

pub unsafe fn decode_custom_sections(ret: *mut VectorCustomSectionOffset, bytes: ConstVector<u8>) {
    rt::object!(decoder = Decoder::construct(bytes, 0));
    Decoder::consume_bytes(decoder, 4, c"wasm magic".as_ptr());
    Decoder::consume_bytes(decoder, 4, c"wasm version".as_ptr());
    *ret = VectorCustomSectionOffset::new();
    let _result = rt::guard(ret);
    while Decoder::more(decoder) {
        let section_code = Decoder::consume_u8(decoder, c"section code".as_ptr());
        let section_length = Decoder::consume_u32v(decoder, c"section length".as_ptr());
        let section_start = Decoder::pc_offset(decoder);
        if section_code != 0 {
            // Skip known sections.
            Decoder::consume_bytes(decoder, section_length, c"section bytes".as_ptr());
            continue;
        }
        let name_length = Decoder::consume_u32v(decoder, c"name length".as_ptr());
        let name_offset = Decoder::pc_offset(decoder);
        Decoder::consume_bytes(decoder, name_length, c"section name".as_ptr());
        let payload_offset = Decoder::pc_offset(decoder);
        if section_length < payload_offset.wrapping_sub(section_start) {
            Decoder::error_with_msg(decoder, c"invalid section length".as_ptr());
            break;
        }
        let payload_length = section_length.wrapping_sub(payload_offset.wrapping_sub(section_start));
        Decoder::consume_bytes(decoder, payload_length, c"skip".as_ptr());
        if Decoder::failed(decoder) {
            break;
        }
        VectorCustomSectionOffset::push_back_move_move_2(
            ret,
            &mut CustomSectionOffset {
                section: WireBytesRef::with_offset(section_start, section_length),
                name: WireBytesRef::with_offset(name_offset, name_length),
                payload: WireBytesRef::with_offset(payload_offset, payload_length),
            },
        );
    }
    core::mem::forget(_result);
}

pub unsafe fn find_name_section(decoder: *mut Decoder) -> bool {
    Decoder::consume_bytes(decoder, MODULE_HEADER_SIZE as u32, c"module header".as_ptr());
    let mut section_iter = WasmSectionIterator::new(decoder, *NO_TRACE.p());
    while Decoder::ok(decoder)
        && WasmSectionIterator::more(&raw const section_iter)
        && WasmSectionIterator::section_code(&raw const section_iter) != NAME_SECTION_CODE
    {
        WasmSectionIterator::advance(&raw mut section_iter, true);
    }
    if !WasmSectionIterator::more(&raw const section_iter) {
        return false;
    }
    // Reset the decoder to not read beyond the name section end.
    Decoder::reset(decoder, WasmSectionIterator::payload(&raw const section_iter), Decoder::pc_offset(decoder));
    true
}

pub const MODULE_HEADER_SIZE: i32 = 8;

pub const ALLOW_NAMES: StrongAlias<EmptyNamesTag, bool> =
    StrongAlias::<EmptyNamesTag, bool> { value: true, _of: std::marker::PhantomData };

pub const SKIP_NAMES: StrongAlias<EmptyNamesTag, bool> =
    StrongAlias::<EmptyNamesTag, bool> { value: false, _of: std::marker::PhantomData };

pub unsafe fn decode_name_map_internal(
    target: *mut AdaptiveMap<WireBytesRef>,
    decoder: *mut Decoder,
    empty_names: StrongAlias<EmptyNamesTag, bool>,
) {
    let count = Decoder::consume_u32v(decoder, c"names count".as_ptr());
    for _ in 0..count {
        let index = Decoder::consume_u32v(decoder, c"index".as_ptr());
        let name = consume_string(decoder, Utf8Variant::LossyUtf8, c"name".as_ptr());
        if !Decoder::ok(decoder) {
            break;
        }
        if index > MAX_KEY {
            continue;
        }
        if eq::<EmptyNamesTag>(empty_names, SKIP_NAMES) && name.is_empty() {
            continue;
        }
        if !validate_utf8(decoder, name) {
            continue;
        }
        AdaptiveMap::<WireBytesRef>::put(target, index, name);
    }
    AdaptiveMap::<WireBytesRef>::finish_initialization(target);
}

pub unsafe fn decode_name_map(
    target: *mut AdaptiveMap<WireBytesRef>,
    decoder: *mut Decoder,
    subsection_payload_length: u32,
    empty_names: StrongAlias<EmptyNamesTag, bool>,
) {
    if AdaptiveMap::<WireBytesRef>::is_set(target) {
        Decoder::consume_bytes(decoder, subsection_payload_length, c"skip".as_ptr());
        return;
    }
    decode_name_map_internal(target, decoder, empty_names);
}

pub unsafe fn decode_indirect_name_map(
    target: *mut AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    decoder: *mut Decoder,
    subsection_payload_length: u32,
) {
    if AdaptiveMap::<AdaptiveMap<WireBytesRef>>::is_set(target) {
        Decoder::consume_bytes(decoder, subsection_payload_length, c"skip".as_ptr());
        return;
    }
    let outer_count = Decoder::consume_u32v(decoder, c"outer count".as_ptr());
    for _ in 0..outer_count {
        let outer_index = Decoder::consume_u32v(decoder, c"outer index".as_ptr());
        // TODO(jkummerow): Should we try to skip only the invalid entry?
        if outer_index > MAX_KEY {
            break;
        }
        rt::scoped!(AdaptiveMap<WireBytesRef>, names = AdaptiveMap::<WireBytesRef>::new());
        decode_name_map_internal(&raw mut names, decoder, SKIP_NAMES);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::put_name_map(target, outer_index, &raw mut names);
        if !Decoder::ok(decoder) {
            break;
        }
    }
    AdaptiveMap::<AdaptiveMap<WireBytesRef>>::finish_initialization(target);
}

/// Decode the function names from the name section. Returns the result as an
/// unordered map. Only names with valid utf8 encoding are stored and conflicts
/// are resolved by choosing the last name read.
pub unsafe fn decode_function_names(wire_bytes: ConstVector<u8>, names: *mut AdaptiveMap<WireBytesRef>) {
    rt::object!(decoder = Decoder::construct(wire_bytes, 0));
    if !find_name_section(decoder) {
        return;
    }
    while Decoder::ok(decoder) && Decoder::more(decoder) {
        let name_type = Decoder::consume_u8(decoder, c"name type".as_ptr());
        if (name_type & 0x80) != 0 {
            // no varuint7
            break;
        }
        let name_payload_len = Decoder::consume_u32v(decoder, c"name payload length".as_ptr());
        if !Decoder::check_available(decoder, name_payload_len) {
            break;
        }
        if name_type as i32 != NameSectionKindCode::FunctionCode as i32 {
            Decoder::consume_bytes(decoder, name_payload_len, c"name subsection payload".as_ptr());
            continue;
        }
        // We need to allow empty function names for spec-conformant stack traces.
        decode_name_map_internal(names, decoder, ALLOW_NAMES);
        // The spec allows only one occurrence of each subsection. We could be
        // more permissive and allow repeated subsections; in that case we'd
        // have to delay calling {target.finish_initialization()} on the function
        // names map until we've seen them all.
        // For now, we stop decoding after finding the first function names
        // subsection.
        return;
    }
}

/// Decode the type names from the type section, store them in the provided
/// vector/map indexed by *canonical* index.
/// The vector {typenames} must have sufficient size.
/// Existing non-empty names won't be overwritten.
/// The number of allocated characters will be added to {total_allocated_size}.
/// This follows the decoding logic of DecodeNameMap/DecodeIndirectNameMap, but
/// processes the results differently, according to the needs of canonical
/// type names:
/// - all type indices are canonicalized.
/// - multiple modules' name sections are merged into the output data structures
///   {typenames} and {fieldnames}; existing entries are not overwritten.
/// - all name payloads are copied out of the wire bytes.
pub unsafe fn decode_canonical_type_names(
    wire_bytes: ConstVector<u8>,
    module: *const WasmModule,
    typenames: *mut VectorI8UniqueArrayAllocator,
    fieldnames: *mut MapI8UniqueArrayVector,
    total_allocated_size: *mut usize,
) {
    let mut types_done = false;
    let mut fields_done = false;
    rt::object!(decoder = Decoder::construct(wire_bytes, 0));
    if !find_name_section(decoder) {
        return;
    }
    let base = wire_bytes.begin() as *const i8;
    while Decoder::ok(decoder) && Decoder::more(decoder) {
        let name_type = Decoder::consume_u8(decoder, c"name type".as_ptr());
        if (name_type & 0x80) != 0 {
            // no varuint7
            break;
        }
        let name_payload_len = Decoder::consume_u32v(decoder, c"name payload length".as_ptr());
        if !Decoder::check_available(decoder, name_payload_len) {
            break;
        }
        if name_type as i32 == NameSectionKindCode::TypeCode as i32 {
            if types_done {
                Decoder::consume_bytes(decoder, name_payload_len, c"name subsection payload".as_ptr());
                // The spec allows only one occurrence.
                continue;
            }
            types_done = true;
            let count = Decoder::consume_u32v(decoder, c"names count".as_ptr());
            for _ in 0..count {
                let module_index =
                    ModuleTypeIndex { base: TypeIndex { index: Decoder::consume_u32v(decoder, c"index".as_ptr()) } };
                let name = consume_string(decoder, Utf8Variant::LossyUtf8, c"name".as_ptr());
                if !Decoder::ok(decoder) {
                    break;
                }
                if !WasmModule::has_type(module, module_index) {
                    continue;
                }
                if name.is_empty() {
                    continue;
                }
                let canonical_index = WasmModule::canonical_type_id(module, module_index);
                let index = canonical_index.base.index;
                // Callers should have pre-sized the target vector appropriately.
                // TODO(jkummerow): Consider implementing a more refined strategy
                // for conflict resolution than "first definition wins", if we
                // encounter that situation in practice. Note that we'll also have
                // to deal with multiple field names then (in the loop below).
                if !<UniqueArray<i8>>::empty(VectorI8UniqueArrayAllocator::index(typenames, index as usize)) {
                    // We already have a name.
                    continue;
                }
                if !validate_utf8(decoder, name) {
                    continue;
                }
                let length = name.length();
                {
                    rt::temp!(t, UniqueArray<i8>);
                    <UniqueArray<i8>>::copied_from_data(t.p(), base.offset(name.offset() as isize), length as usize);
                    let a = t.live();
                    <UniqueArray<i8>>::assign(VectorI8UniqueArrayAllocator::index(typenames, index as usize), a);
                }
                *total_allocated_size = (*total_allocated_size).wrapping_add(length as usize);
            }
        } else if name_type as i32 == NameSectionKindCode::FieldCode as i32 {
            if fields_done {
                Decoder::consume_bytes(decoder, name_payload_len, c"name subsection payload".as_ptr());
                // The spec allows only one occurrence.
                continue;
            }
            fields_done = true;
            let types_count = Decoder::consume_u32v(decoder, c"types count".as_ptr());
            for _ in 0..types_count {
                let module_index = ModuleTypeIndex {
                    base: TypeIndex { index: Decoder::consume_u32v(decoder, c"type index".as_ptr()) },
                };
                // TODO(jkummerow): Should we try to skip only the invalid entry?
                if !WasmModule::has_struct(module, module_index) {
                    return;
                }
                let canonical_index = WasmModule::canonical_type_id(module, module_index);
                let struct_index = canonical_index.base.index;
                if struct_index as usize >= VectorI8UniqueArrayAllocator::size(typenames) {
                    return;
                }
                // Due to {module->has_struct()}, this is guaranteed to succeed.
                let struct_type = TypeCanonicalizer::lookup_struct(get_type_canonicalizer(), canonical_index);
                let entry = MapI8UniqueArrayVector::try_emplace::<usize>(
                    fieldnames,
                    &raw const struct_index,
                    &mut (StructTypeBase::field_count(struct_type as *const StructTypeBase) as usize),
                );
                let field_names =
                    &raw mut (*__map_iterator::<TreeIteratorI8UniqueArrayVector>::arrow(&raw const entry.first)).second;
                let fields_count = Decoder::consume_u32v(decoder, c"fields count".as_ptr());
                for _ in 0..fields_count {
                    let field_index = Decoder::consume_u32v(decoder, c"field index".as_ptr());
                    let name = consume_string(decoder, Utf8Variant::LossyUtf8, c"field name".as_ptr());
                    if !Decoder::ok(decoder) {
                        break;
                    }
                    if field_index as usize >= VectorI8UniqueArrayAllocator::size(field_names) {
                        continue;
                    }
                    if !<UniqueArray<i8>>::empty(VectorI8UniqueArrayAllocator::index(field_names, field_index as usize))
                    {
                        continue;
                    }
                    if !validate_utf8(decoder, name) {
                        continue;
                    }
                    let length = name.length();
                    {
                        rt::temp!(t, UniqueArray<i8>);
                        <UniqueArray<i8>>::copied_from_data(
                            t.p(),
                            base.offset(name.offset() as isize),
                            length as usize,
                        );
                        let a = t.live();
                        <UniqueArray<i8>>::assign(
                            VectorI8UniqueArrayAllocator::index(field_names, field_index as usize),
                            a,
                        );
                    }
                    *total_allocated_size = (*total_allocated_size).wrapping_add(length as usize);
                }
                if !Decoder::ok(decoder) {
                    break;
                }
            }
        } else {
            // We don't care about this subsection here.
            Decoder::consume_bytes(decoder, name_payload_len, c"name subsection payload".as_ptr());
        }
    }
}

/// A task that validates multiple functions in parallel, storing the earliest
/// validation error in {this} decoder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsTask {
    pub base: JobTask,
    pub wire_bytes: ConstVector<u8>,
    pub module: *const WasmModule,
    pub enabled_features: WasmEnabledFeatures,
    pub filter: function_3<i32>,
    pub next_function: AtomicI32,
    pub after_last_function: i32,
    pub set_error_mutex: Mutex,
    pub error_out: *mut WasmError,
    pub detected_features: *mut atomic<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>,
}

impl ValidateFunctionsTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const VALIDATE_FUNCTIONS_TASK_VTABLE.0.0.slots as *const rt::Table;
        Mutex::destroy(&raw mut (*this).set_error_mutex);
        <function_3<i32>>::destroy(&raw mut (*this).filter);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        wire_bytes: ConstVector<u8>,
        module: *const WasmModule,
        enabled_features: WasmEnabledFeatures,
        error_out: *mut WasmError,
        detected_features: *mut atomic<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const VALIDATE_FUNCTIONS_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).wire_bytes = wire_bytes;
        (*this).module = module;
        (*this).enabled_features = enabled_features;
        (*this).filter = <function_3<i32>>::new();
        (*this).next_function = AtomicI32::from_d((*module).num_imported_functions as i32);
        (*this).after_last_function = AtomicBaseI32::to_i32(&raw const (*this).next_function.base.base)
            .wrapping_add((*module).num_declared_functions as i32);
        Mutex::construct(&raw mut (*this).set_error_mutex);
        (*this).error_out = error_out;
        (*this).detected_features = detected_features;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let mut detected_features = WasmDetectedFeatures::new();
        rt::object!(
            zone = Zone::construct(WasmEngine::allocator(get_wasm_engine()), c"Wasm ValidateFunctionsTask".as_ptr())
        );
        loop {
            // Get the index of the next function to validate.
            // {fetch_add} might overrun {after_last_function} by a bit. Since the
            // number of functions is limited to a value much smaller than the
            // integer range, overflow is near impossible to happen.
            let func_index =
                AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).next_function.base, 1, MEMORY_ORDER_RELAXED);
            if func_index >= (*this).after_last_function {
                Self::update_detected_features(this, detected_features);
                return;
            }
            Zone::reset(zone);
            if !Self::validate_function(this, func_index, zone, &raw mut detected_features) {
                // No need to validate any more functions.
                AtomicBaseI32::store(
                    &raw mut (*this).next_function.base.base,
                    (*this).after_last_function,
                    MEMORY_ORDER_RELAXED,
                );
                return;
            }
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                break;
            }
        }
        Self::update_detected_features(this, detected_features);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize {
        let next_func = AtomicBaseI32::load(&raw const (*this).next_function.base.base, MEMORY_ORDER_RELAXED);
        (*this).after_last_function.wrapping_sub(next_func).max(0) as usize
    }

    #[inline]
    pub unsafe fn validate_function(
        this: *mut Self,
        func_index: i32,
        zone: *mut Zone,
        detected_features: *mut WasmDetectedFeatures,
    ) -> bool {
        let function = VectorWasmFunction::index_const(&raw const (*(*this).module).functions, func_index as usize);
        let body = FunctionBody::new(
            (*function).sig,
            (*function).code.offset(),
            (*this).wire_bytes.begin().offset((*function).code.offset() as isize),
            (*this).wire_bytes.begin().offset((*function).code.end_offset() as isize),
        );
        rt::object!(
            Result<*mut rt::c_void>,
            validation_result = validate_function_body(
                zone,
                (*this).enabled_features,
                (*this).module,
                detected_features,
                &raw const body
            )
        );
        if Result::<*mut rt::c_void>::failed(validation_result) {
            {
                rt::temp!(t, WasmError);
                WasmError::construct_move(t.p(), Result::<*mut rt::c_void>::error_mut(validation_result));
                Self::set_error(this, func_index, t.live());
            }
            return false;
        }
        true
    }

    /// Set the error from the argument if it's earlier than the error we already
    /// have (or if we have none yet). Thread-safe.
    #[inline]
    pub unsafe fn set_error(this: *mut Self, func_index: i32, error: *mut WasmError) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).set_error_mutex));
        if WasmError::has_error((*this).error_out) && WasmError::offset((*this).error_out) <= WasmError::offset(error) {
            return;
        }
        {
            rt::temp!(t, WasmError);
            rt::temp!(t_2, WasmError);
            WasmError::assign_move((*this).error_out, {
                get_wasm_error_with_name(t_2.p(), (*this).wire_bytes, func_index, (*this).module, {
                    WasmError::construct_copy(t.p(), error);
                    t.live()
                });
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn update_detected_features(this: *mut Self, detected_features: WasmDetectedFeatures) {
        let mut old_features = AtomicBaseWasmDetectedFeatures::load(
            (*this).detected_features as *const AtomicBaseWasmDetectedFeatures,
            MEMORY_ORDER_RELAXED,
        );
        while !AtomicBaseWasmDetectedFeatures::compare_exchange_weak(
            (*this).detected_features as *mut AtomicBaseWasmDetectedFeatures,
            &raw mut old_features,
            WasmDetectedFeatures::from_wasm_detected_feature(old_features.base.bitor_enum_set(detected_features.base)),
            MEMORY_ORDER_RELAXED,
        ) {
            // Retry with updated {old_features}.
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsTaskVtable {
    pub destroy: unsafe fn(*mut ValidateFunctionsTask),
    pub delete: unsafe fn(*mut ValidateFunctionsTask),
    pub run: unsafe fn(*mut ValidateFunctionsTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ValidateFunctionsTask, usize) -> usize,
}

pub static VALIDATE_FUNCTIONS_TASK_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidateFunctionsTaskVtable {
            destroy: ValidateFunctionsTask::destroy,
            delete: |p0| unsafe {
                ValidateFunctionsTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ValidateFunctionsTask::run,
            get_max_concurrency: ValidateFunctionsTask::get_max_concurrency,
        },
    },));

pub unsafe fn validate_functions(
    ret: *mut WasmError,
    module: *const WasmModule,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    detected_features_out: *mut WasmDetectedFeatures,
) {
    // Create a {ValidateFunctionsTask} to validate all functions. The earliest
    // error found will be set on this decoder.
    WasmError::construct(ret);
    let _validation_error = rt::guard(ret);
    let mut detected_features = atomic::<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>::new();
    rt::scoped!(
        UniquePtrJobTask,
        validate_job = UniquePtrJobTask::from_unique_ptr::<UniquePtrValidateFunctionsTask, ValidateFunctionsTask>(
            &mut rt::scoped(make_unique_validate_functions_task(
                wire_bytes,
                module,
                enabled_features,
                ret,
                &raw mut detected_features
            ))
            .0
        )
    );
    if (*V8_FLAGS.p()).single_threaded.to_bool() {
        // In single-threaded mode, run the {ValidateFunctionsTask} synchronously.
        let mut delegate = NeverYieldDelegate::new();
        let object = validate_job.arrow();
        ((**(object as *const *const JobTaskVtable)).run)(object, &raw mut delegate as *mut JobDelegate);
    } else {
        // Spawn the task and join it.
        rt::scoped!(
            UniquePtrJobHandle,
            job_handle = Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                UniquePtrJobTask::new_move(&raw mut validate_job),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_92_VALUE.p() })
            )
        );
        let object = job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
    }
    EnumSet::<WasmDetectedFeature, usize>::bitor_assign(
        detected_features_out as *mut EnumSet<WasmDetectedFeature, usize>,
        AtomicBaseWasmDetectedFeatures::load(&raw const detected_features.base, MEMORY_ORDER_RELAXED).base,
    );
    core::mem::forget(_validation_error);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverYieldDelegate {
    pub base: JobDelegate,
}

impl NeverYieldDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobDelegate::new() };
        this.base.vptr = &raw const NEVER_YIELD_DELEGATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn should_yield(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn is_joining_thread(this: *const Self) -> bool { unimplemented!() }

    #[inline]
    pub unsafe fn notify_concurrency_increase(this: *mut Self) { unimplemented!() }

    #[inline]
    pub unsafe fn get_task_id(this: *mut Self) -> u8 {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverYieldDelegateVtable {
    pub should_yield: unsafe fn(*mut NeverYieldDelegate) -> bool,
    pub notify_concurrency_increase: unsafe fn(*mut NeverYieldDelegate),
    pub get_task_id: unsafe fn(*mut NeverYieldDelegate) -> u8,
    pub is_joining_thread: unsafe fn(*const NeverYieldDelegate) -> bool,
}

pub static NEVER_YIELD_DELEGATE_VTABLE: rt::Const<(rt::VTable<NeverYieldDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NeverYieldDelegateVtable {
            should_yield: NeverYieldDelegate::should_yield,
            notify_concurrency_increase: NeverYieldDelegate::notify_concurrency_increase,
            get_task_id: NeverYieldDelegate::get_task_id,
            is_joining_thread: NeverYieldDelegate::is_joining_thread,
        },
    },));

pub unsafe fn get_wasm_error_with_name(
    ret: *mut WasmError,
    wire_bytes: ConstVector<u8>,
    func_index: i32,
    module: *const WasmModule,
    error: *mut WasmError,
) {
    let name = ModuleWireBytes::get_name_or_null_i32(&ModuleWireBytes::new(wire_bytes), func_index, module);
    if name.begin().is_null() {
        WasmError::construct_with_offset_and_format(
            ret,
            WasmError::offset(error),
            c"Compiling function #%d failed: %s".as_ptr(),
            rt::va!(func_index, <basic_string<i8>>::c_str(WasmError::message(error))),
        );
    } else {
        rt::local!(truncated_name = TruncatedUserString::construct(name));
        WasmError::construct_with_offset_and_format(
            ret,
            WasmError::offset(error),
            c"Compiling function #%d:\"%.*s\" failed: %s".as_ptr(),
            rt::va!(
                func_index,
                TruncatedUserString::length(truncated_name),
                TruncatedUserString::start(truncated_name),
                <basic_string<i8>>::c_str(WasmError::message(error))
            ),
        );
    }
}

impl DecodedNameSection {
    pub unsafe fn construct(this: *mut Self, wire_bytes: ConstVector<u8>, name_section: WireBytesRef) {
        (*this).local_names = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::new();
        (*this).label_names = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::new();
        (*this).type_names = AdaptiveMap::<WireBytesRef>::new();
        (*this).table_names = AdaptiveMap::<WireBytesRef>::new();
        (*this).memory_names = AdaptiveMap::<WireBytesRef>::new();
        (*this).global_names = AdaptiveMap::<WireBytesRef>::new();
        (*this).element_segment_names = AdaptiveMap::<WireBytesRef>::new();
        (*this).data_segment_names = AdaptiveMap::<WireBytesRef>::new();
        (*this).field_names = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::new();
        (*this).tag_names = AdaptiveMap::<WireBytesRef>::new();
        if name_section.is_empty() {
            // No name section.
            return;
        }
        rt::object!(
            decoder = Decoder::construct_with_start(
                wire_bytes.begin().offset(name_section.offset() as isize),
                wire_bytes.begin().offset(name_section.end_offset() as isize),
                name_section.offset()
            )
        );
        while Decoder::ok(decoder) && Decoder::more(decoder) {
            let name_type = Decoder::consume_u8(decoder, c"name type".as_ptr());
            if (name_type & 0x80) != 0 {
                // no varuint7
                break;
            }
            let name_payload_len = Decoder::consume_u32v(decoder, c"name payload length".as_ptr());
            if !Decoder::check_available(decoder, name_payload_len) {
                break;
            }
            match name_type {
                0 /* kModuleCode */ | 1 /* kFunctionCode */ => {
                    // Already handled elsewhere.
                    Decoder::consume_bytes(decoder, name_payload_len, c"skip".as_ptr());
                }
                2 /* kLocalCode */ => {
                    decode_indirect_name_map(&raw mut (*this).local_names, decoder, name_payload_len);
                }
                3 /* kLabelCode */ => {
                    decode_indirect_name_map(&raw mut (*this).label_names, decoder, name_payload_len);
                }
                4 /* kTypeCode */ => {
                    decode_name_map(&raw mut (*this).type_names, decoder, name_payload_len, SKIP_NAMES);
                }
                5 /* kTableCode */ => {
                    decode_name_map(&raw mut (*this).table_names, decoder, name_payload_len, SKIP_NAMES);
                }
                6 /* kMemoryCode */ => {
                    decode_name_map(&raw mut (*this).memory_names, decoder, name_payload_len, SKIP_NAMES);
                }
                7 /* kGlobalCode */ => {
                    decode_name_map(&raw mut (*this).global_names, decoder, name_payload_len, SKIP_NAMES);
                }
                8 /* kElementSegmentCode */ => {
                    decode_name_map(&raw mut (*this).element_segment_names, decoder, name_payload_len, SKIP_NAMES);
                }
                9 /* kDataSegmentCode */ => {
                    decode_name_map(&raw mut (*this).data_segment_names, decoder, name_payload_len, SKIP_NAMES);
                }
                10 /* kFieldCode */ => {
                    const { assert!(V8_MAX_WASM_TYPES <= MAX_KEY as usize) };
                    decode_indirect_name_map(&raw mut (*this).field_names, decoder, name_payload_len);
                }
                11 /* kTagCode */ => {
                    decode_name_map(&raw mut (*this).tag_names, decoder, name_payload_len, SKIP_NAMES);
                }
                _ => {}
            }
        }
    }
}
