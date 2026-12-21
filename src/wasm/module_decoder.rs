// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder.cc, src/wasm/module-decoder.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_metrics::WasmModuleDecoded;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicWasmDetectedFeatures, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::functional::function_2;
use crate::lib::map::MapI8;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::OptionalWasmModuleDecoded;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_601_VALUE, source_location};
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::vector::{VectorI8UniqueArray, vector};
use crate::src::base::logging::unimplemented;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::{EmptyNames, eq};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::MAX_INT;
use crate::src::copies::lib::memory::{make_unique_module_decoder_impl, make_unique_validate_functions_task};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::decoder::{Decoder, ITracer, NO_TRACE};
use crate::src::wasm::function_body_decoder::{FunctionBody, validate_function_body};
use crate::src::wasm::module_decoder_impl::{
    ModuleDecoderImpl, WasmSectionIterator, consume_string, identify_unknown_section_internal, validate_utf8,
};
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
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{
    V8_MAX_WASM_DATA_SEGMENTS, V8_MAX_WASM_FUNCTION_LOCALS, V8_MAX_WASM_FUNCTION_SIZE, V8_MAX_WASM_GLOBALS,
    V8_MAX_WASM_MEMORIES, V8_MAX_WASM_MODULE_SIZE, V8_MAX_WASM_STRUCT_FIELDS, V8_MAX_WASM_TABLES,
    V8_MAX_WASM_TABLE_INIT_ENTRIES, V8_MAX_WASM_TAGS, V8_MAX_WASM_TYPES,
};
use crate::src::wasm::wasm_module::{
    IndirectNameMap, MAX_KEY, ModuleWireBytes, NameMap, TruncatedUserString, WasmModule, WasmModuleSignatureStorage,
    WireBytesRef,
};
use crate::src::wasm::wasm_result::{Result, VoidResult, WasmError};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn is_valid_section_code(byte: u8) -> bool {
    // Allow everything within [UNKNOWN_SECTION_CODE, LAST_KNOWN_MODULE_SECTION].
    const { assert!(UNKNOWN_SECTION_CODE as i32 == 0) };
    byte as i32 <= LAST_KNOWN_MODULE_SECTION as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodedNameSection {
    pub local_names: IndirectNameMap,
    pub label_names: IndirectNameMap,
    pub type_names: NameMap,
    pub table_names: NameMap,
    pub memory_names: NameMap,
    pub global_names: NameMap,
    pub element_segment_names: NameMap,
    pub data_segment_names: NameMap,
    pub field_names: IndirectNameMap,
    pub tag_names: NameMap,
}

impl DecodedNameSection {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.tag_names.destroy();
        self.field_names.destroy();
        self.data_segment_names.destroy();
        self.element_segment_names.destroy();
        self.global_names.destroy();
        self.memory_names.destroy();
        self.table_names.destroy();
        self.type_names.destroy();
        self.label_names.destroy();
        self.local_names.destroy();
    }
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
    pub impl_: unique_ptr<ModuleDecoderImpl, default_delete<ModuleDecoderImpl>>,
}

impl ModuleDecoder {
    #[inline]
    pub unsafe fn module(&self) -> Ptr<WasmModule> { self.shared_module().get() }
}

pub unsafe fn section_name(code: SectionCode) -> Ptr<i8> {
    match code {
        UNKNOWN_SECTION_CODE => c"Unknown".p(),
        TYPE_SECTION_CODE => c"Type".p(),
        IMPORT_SECTION_CODE => c"Import".p(),
        FUNCTION_SECTION_CODE => c"Function".p(),
        TABLE_SECTION_CODE => c"Table".p(),
        MEMORY_SECTION_CODE => c"Memory".p(),
        GLOBAL_SECTION_CODE => c"Global".p(),
        EXPORT_SECTION_CODE => c"Export".p(),
        START_SECTION_CODE => c"Start".p(),
        CODE_SECTION_CODE => c"Code".p(),
        ELEMENT_SECTION_CODE => c"Element".p(),
        DATA_SECTION_CODE => c"Data".p(),
        TAG_SECTION_CODE => c"Tag".p(),
        STRING_REF_SECTION_CODE => c"StringRef".p(),
        DATA_COUNT_SECTION_CODE => c"DataCount".p(),
        NAME_SECTION_CODE => NAME_STRING.p().cast(),
        SOURCE_MAPPING_URL_SECTION_CODE => SOURCE_MAPPING_URL_STRING.p().cast(),
        DEBUG_INFO_SECTION_CODE => DEBUG_INFO_STRING.p().cast(),
        EXTERNAL_DEBUG_INFO_SECTION_CODE => EXTERNAL_DEBUG_INFO_STRING.p().cast(),
        BUILD_ID_SECTION_CODE => BUILD_ID_STRING.p().cast(),
        INST_TRACE_SECTION_CODE => INST_TRACE_STRING.p().cast(),
        BRANCH_HINTS_SECTION_CODE => BRANCH_HINTS_STRING.p().cast(),
        COMPILATION_PRIORITY_SECTION_CODE => COMPILATION_PRIORITY_STRING.p().cast(),
        _ => c"<unknown>".p(),
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn decode_wasm_module_isolate(
    ret: Ptr<Result<shared_ptr<WasmModule>>>,
    isolate: Ptr<Isolate>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: Vector<u8>,
    validate_functions: bool,
    decoding_method: DecodingMethod,
    detected_features: Ptr<WasmDetectedFeatures>,
) {
    rt::object!(delayed_counters = DelayedCounterUpdates::construct());
    let mut metrics_event = OptionalWasmModuleDecoded::new();
    decode_wasm_module_delayed_counter_updates(
        ret,
        enabled_features,
        wire_bytes,
        validate_functions,
        delayed_counters,
        metrics_event.p(),
        decoding_method,
        detected_features,
    );
    let _result = rt::guard(ret);
    delayed_counters.publish(isolate);
    isolate.metrics_recorder().add_main_thread_event(
        metrics_event.value_mut(),
        isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context())),
    );
    core::mem::forget(_result);
}

pub unsafe fn decode_wasm_module_delayed_counter_updates(
    ret: Ptr<Result<shared_ptr<WasmModule>>>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: Vector<u8>,
    validate_functions: bool,
    delayed_counters: Ptr<DelayedCounterUpdates>,
    metrics_event: Ptr<OptionalWasmModuleDecoded>,
    decoding_method: DecodingMethod,
    detected_features: Ptr<WasmDetectedFeatures>,
) {
    let module_size_histogram: rt::MemberFn =
        rt::MemberFn::new(Counters::wasm_wasm_module_size_bytes_plain as unsafe fn(*mut Counters) -> *mut Histogram);
    const { assert!(V8_MAX_WASM_MODULE_SIZE < MAX_INT as usize) };
    delayed_counters.add_sample(module_size_histogram, wire_bytes.size() as i32);
    let mut start = TimeTicks::new();
    if TimeTicks::is_high_resolution() {
        start = TimeTicks::now();
    }
    decode_wasm_module(ret, enabled_features, wire_bytes, validate_functions, detected_features);
    let _result = rt::guard(ret);
    if ret.ok() {
        let histogram: rt::MemberFn = rt::MemberFn::new(
            Counters::wasm_functions_per_wasm_module_plain as unsafe fn(*mut Counters) -> *mut Histogram,
        );
        delayed_counters.add_sample(histogram, ret.value().num_declared_functions as i32);
    }
    // Record event metrics.
    // DCHECK(!metrics_event->has_value());
    metrics_event.emplace_with_arg::<WasmModuleDecoded, _>(Ptr::to(&mut WasmModuleDecoded {
        async_: matches!(decoding_method, DecodingMethod::Async | DecodingMethod::AsyncStream),
        streamed: matches!(decoding_method, DecodingMethod::SyncStream | DecodingMethod::AsyncStream),
        success: ret.ok(),
        module_size_in_bytes: wire_bytes.size(),
        function_count: if ret.ok() { ret.value().num_declared_functions } else { 0u32 } as usize,
        wall_clock_duration_in_us: -1,
    }));
    if !start.is_null() {
        let duration = TimeTicks::now().sub(start);
        metrics_event.arrow_mut().m().wall_clock_duration_in_us = duration.in_microseconds();
    }
    core::mem::forget(_result);
}

pub unsafe fn decode_wasm_module(
    ret: Ptr<Result<shared_ptr<WasmModule>>>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: Vector<u8>,
    validate_functions: bool,
    detected_features: Ptr<WasmDetectedFeatures>,
) {
    rt::object!(decoder = ModuleDecoderImpl::construct(enabled_features, wire_bytes, detected_features, *NO_TRACE.p()));
    decoder.decode_module(ret, validate_functions);
    let _result = rt::guard(ret);
    core::mem::forget(_result);
}

pub unsafe fn decode_wasm_module_for_disassembler(
    ret: Ptr<Result<shared_ptr<WasmModule>>>,
    wire_bytes: Vector<u8>,
    tracer: Ptr<ITracer>,
) {
    let no_validate_functions = false;
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(
        decoder =
            ModuleDecoderImpl::construct(WasmEnabledFeatures::all(), wire_bytes, unused_detected_features.p(), tracer)
    );
    decoder.decode_module(ret, no_validate_functions);
}

impl ModuleDecoder {
    pub unsafe fn construct(
        &self,
        enabled_features: WasmEnabledFeatures,
        detected_features: Ptr<WasmDetectedFeatures>,
    ) {
        self.m().impl_ =
            make_unique_module_decoder_impl(enabled_features, Vector::new(), detected_features, *NO_TRACE.p());
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    pub unsafe fn shared_module(&self) -> Ptr<shared_ptr<WasmModule>> { self.impl_.shared_module() }

    pub unsafe fn decode_module_header(&self, bytes: Vector<u8>) { self.impl_.decode_module_header(bytes); }

    pub unsafe fn decode_section(&self, section_code: SectionCode, bytes: Vector<u8>, offset: u32) {
        self.impl_.decode_section(section_code, bytes, offset);
    }

    pub unsafe fn decode_function_body(&self, index: u32, length: u32, offset: u32) {
        self.impl_.decode_function_body(index, length, offset);
    }

    pub unsafe fn start_code_section(&self, section_bytes: WireBytesRef) {
        self.impl_.start_code_section(section_bytes);
    }

    pub unsafe fn check_functions_count(&self, functions_count: u32, error_offset: u32) -> bool {
        self.impl_.check_functions_count(functions_count, error_offset)
    }

    pub unsafe fn finish_decoding(&self, ret: Ptr<Result<shared_ptr<WasmModule>>>) { self.impl_.finish_decoding(ret); }

    /// Translates the unknown section that decoder is pointing to to an extended
    /// SectionCode if the unknown section is known to decoder.
    /// The decoder is expected to point after the section length and just before
    /// the identifier string of the unknown section.
    /// The return value is the number of bytes that were consumed.
    pub unsafe fn identify_unknown_section(
        decoder: Ptr<Self>,
        bytes: Vector<u8>,
        offset: u32,
        result: Ptr<SectionCode>,
    ) -> usize {
        if !decoder.ok() {
            return 0;
        }
        Decoder::reset(&decoder.impl_, bytes, offset);
        *result.m() = identify_unknown_section_internal(decoder.impl_.get().cast(), *NO_TRACE.p());
        rt::ptr_diff(decoder.impl_.pc(), bytes.begin()) as usize
    }

    pub unsafe fn ok(&self) -> bool { self.impl_.ok() }
}

pub unsafe fn decode_wasm_signature_for_testing(
    ret: Ptr<Result<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>>>,
    enabled_features: WasmEnabledFeatures,
    bytes: Vector<u8>,
) {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(
        decoder = ModuleDecoderImpl::construct(enabled_features, bytes, unused_detected_features.p(), *NO_TRACE.p())
    );
    let mut sig = decoder.decode_function_signature_for_testing(bytes.begin());
    rt::object!(pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>, t = make_pair_2::<WasmModuleSignatureStorage, Ptr<Ptr<FunctionSig>>, WasmModuleSignatureStorage, Ptr<FunctionSig>, Ptr<WasmModuleSignatureStorage>>(decoder.shared_module().signature_storage.p(), sig.p()));
    decoder.to_result::<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>>(ret, t);
}

pub unsafe fn decode_custom_sections(
    ret: Ptr<vector<CustomSectionOffset, allocator<CustomSectionOffset>>>,
    bytes: Vector<u8>,
) {
    rt::scoped!(Decoder, decoder = Decoder::new(bytes, 0));
    decoder.consume_bytes(4, c"wasm magic".p());
    decoder.consume_bytes(4, c"wasm version".p());
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    while decoder.more() {
        let section_code = decoder.consume_u8(c"section code".p());
        let section_length = decoder.consume_u32v(c"section length".p());
        let section_start = decoder.pc_offset();
        if section_code != 0 {
            // Skip known sections.
            decoder.consume_bytes(section_length, c"section bytes".p());
            continue;
        }
        let name_length = decoder.consume_u32v(c"name length".p());
        let name_offset = decoder.pc_offset();
        decoder.consume_bytes(name_length, c"section name".p());
        let payload_offset = decoder.pc_offset();
        if section_length < payload_offset.wrapping_sub(section_start) {
            decoder.error_with_msg(c"invalid section length".p());
            break;
        }
        let payload_length = section_length.wrapping_sub(payload_offset.wrapping_sub(section_start));
        decoder.consume_bytes(payload_length, c"skip".p());
        if decoder.failed() {
            break;
        }
        ret.push_back(Ptr::to(&mut CustomSectionOffset {
            section: WireBytesRef::with_offset(section_start, section_length),
            name: WireBytesRef::with_offset(name_offset, name_length),
            payload: WireBytesRef::with_offset(payload_offset, payload_length),
        }));
    }
    core::mem::forget(_result);
}

pub unsafe fn find_name_section(decoder: Ptr<Decoder>) -> bool {
    decoder.consume_bytes(MODULE_HEADER_SIZE as u32, c"module header".p());
    let section_iter = WasmSectionIterator::new(decoder, *NO_TRACE.p());
    while decoder.ok() && section_iter.more() && section_iter.section_code() != NAME_SECTION_CODE {
        section_iter.advance(true);
    }
    if !section_iter.more() {
        return false;
    }
    // Reset the decoder to not read beyond the name section end.
    decoder.reset(section_iter.payload(), decoder.pc_offset());
    true
}

pub const MODULE_HEADER_SIZE: i32 = 8;

pub const ALLOW_NAMES: EmptyNames = EmptyNames { value: true, _of: PhantomData };

pub const SKIP_NAMES: EmptyNames = EmptyNames { value: false, _of: PhantomData };

pub unsafe fn decode_name_map_internal(target: Ptr<NameMap>, decoder: Ptr<Decoder>, empty_names: EmptyNames) {
    let count = decoder.consume_u32v(c"names count".p());
    for _ in 0..count {
        let index = decoder.consume_u32v(c"index".p());
        let name = consume_string(decoder, Utf8Variant::LossyUtf8, c"name".p());
        if !decoder.ok() {
            break;
        }
        if index > MAX_KEY {
            continue;
        }
        if eq(empty_names, SKIP_NAMES) && name.is_empty() {
            continue;
        }
        if !validate_utf8(decoder, name) {
            continue;
        }
        target.put(index, name);
    }
    target.finish_initialization();
}

pub unsafe fn decode_name_map(
    target: Ptr<NameMap>,
    decoder: Ptr<Decoder>,
    subsection_payload_length: u32,
    empty_names: EmptyNames,
) {
    if target.is_set() {
        decoder.consume_bytes(subsection_payload_length, c"skip".p());
        return;
    }
    decode_name_map_internal(target, decoder, empty_names);
}

pub unsafe fn decode_indirect_name_map(
    target: Ptr<IndirectNameMap>,
    decoder: Ptr<Decoder>,
    subsection_payload_length: u32,
) {
    if target.is_set() {
        decoder.consume_bytes(subsection_payload_length, c"skip".p());
        return;
    }
    let outer_count = decoder.consume_u32v(c"outer count".p());
    for _ in 0..outer_count {
        let outer_index = decoder.consume_u32v(c"outer index".p());
        // TODO(jkummerow): Should we try to skip only the invalid entry?
        if outer_index > MAX_KEY {
            break;
        }
        rt::scoped!(NameMap, names = NameMap::new());
        decode_name_map_internal(names.p(), decoder, SKIP_NAMES);
        target.put_name_map(outer_index, names.p());
        if !decoder.ok() {
            break;
        }
    }
    target.finish_initialization();
}

/// Decode the function names from the name section. Returns the result as an
/// unordered map. Only names with valid utf8 encoding are stored and conflicts
/// are resolved by choosing the last name read.
pub unsafe fn decode_function_names(wire_bytes: Vector<u8>, names: Ptr<NameMap>) {
    rt::scoped!(Decoder, decoder = Decoder::new(wire_bytes, 0));
    if !find_name_section(decoder.p()) {
        return;
    }
    while decoder.ok() && decoder.more() {
        let name_type = decoder.consume_u8(c"name type".p());
        if (name_type & 0x80) != 0 {
            // no varuint7
            break;
        }
        let name_payload_len = decoder.consume_u32v(c"name payload length".p());
        if !decoder.check_available(name_payload_len) {
            break;
        }
        if name_type as i32 != NameSectionKindCode::FunctionCode as i32 {
            decoder.consume_bytes(name_payload_len, c"name subsection payload".p());
            continue;
        }
        // We need to allow empty function names for spec-conformant stack traces.
        decode_name_map_internal(names, decoder.p(), ALLOW_NAMES);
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
    wire_bytes: Vector<u8>,
    module: Ptr<WasmModule>,
    typenames: Ptr<VectorI8UniqueArray>,
    fieldnames: Ptr<MapI8>,
    total_allocated_size: Ptr<usize>,
) {
    let mut types_done = false;
    let mut fields_done = false;
    rt::scoped!(Decoder, decoder = Decoder::new(wire_bytes, 0));
    if !find_name_section(decoder.p()) {
        return;
    }
    let base = wire_bytes.begin().cast::<i8>();
    while decoder.ok() && decoder.more() {
        let name_type = decoder.consume_u8(c"name type".p());
        if (name_type & 0x80) != 0 {
            // no varuint7
            break;
        }
        let name_payload_len = decoder.consume_u32v(c"name payload length".p());
        if !decoder.check_available(name_payload_len) {
            break;
        }
        if name_type as i32 == NameSectionKindCode::TypeCode as i32 {
            if types_done {
                decoder.consume_bytes(name_payload_len, c"name subsection payload".p());
                // The spec allows only one occurrence.
                continue;
            }
            types_done = true;
            let count = decoder.consume_u32v(c"names count".p());
            for _ in 0..count {
                let module_index = ModuleTypeIndex { base: TypeIndex { index: decoder.consume_u32v(c"index".p()) } };
                let name = consume_string(decoder.p(), Utf8Variant::LossyUtf8, c"name".p());
                if !decoder.ok() {
                    break;
                }
                if !module.has_type(module_index) {
                    continue;
                }
                if name.is_empty() {
                    continue;
                }
                let canonical_index = module.canonical_type_id(module_index);
                let index = canonical_index.index;
                // Callers should have pre-sized the target vector appropriately.
                // DCHECK_LT(index, typenames.size());
                // TODO(jkummerow): Consider implementing a more refined strategy
                // for conflict resolution than "first definition wins", if we
                // encounter that situation in practice. Note that we'll also have
                // to deal with multiple field names then (in the loop below).
                if !typenames.index_mut(index as usize).empty() {
                    // We already have a name.
                    continue;
                }
                if !validate_utf8(decoder.p(), name) {
                    continue;
                }
                let length = name.length();
                {
                    rt::object!(
                        t = UniqueArray::<i8>::copied_from_data(base.offset(name.offset() as isize), length as usize)
                    );
                    typenames.index_mut(index as usize).assign(t);
                }
                *total_allocated_size.m() = (*total_allocated_size).wrapping_add(length as usize);
            }
        } else if name_type as i32 == NameSectionKindCode::FieldCode as i32 {
            if fields_done {
                decoder.consume_bytes(name_payload_len, c"name subsection payload".p());
                // The spec allows only one occurrence.
                continue;
            }
            fields_done = true;
            let types_count = decoder.consume_u32v(c"types count".p());
            for _ in 0..types_count {
                let module_index =
                    ModuleTypeIndex { base: TypeIndex { index: decoder.consume_u32v(c"type index".p()) } };
                // TODO(jkummerow): Should we try to skip only the invalid entry?
                if !module.has_struct(module_index) {
                    return;
                }
                let canonical_index = module.canonical_type_id(module_index);
                let struct_index = canonical_index.index;
                if struct_index as usize >= typenames.size() {
                    return;
                }
                // Due to {module->has_struct()}, this is guaranteed to succeed.
                let struct_type = get_type_canonicalizer().lookup_struct(canonical_index);
                let entry = fieldnames
                    .try_emplace_copy::<usize>(struct_index.p(), Ptr::to(&mut (struct_type.field_count() as usize)));
                let field_names = entry.first.arrow().second.p();
                let fields_count = decoder.consume_u32v(c"fields count".p());
                for _ in 0..fields_count {
                    let field_index = decoder.consume_u32v(c"field index".p());
                    let name = consume_string(decoder.p(), Utf8Variant::LossyUtf8, c"field name".p());
                    if !decoder.ok() {
                        break;
                    }
                    if field_index as usize >= field_names.size() {
                        continue;
                    }
                    if !field_names.index_mut(field_index as usize).empty() {
                        continue;
                    }
                    if !validate_utf8(decoder.p(), name) {
                        continue;
                    }
                    let length = name.length();
                    {
                        rt::object!(
                            t = UniqueArray::<i8>::copied_from_data(
                                base.offset(name.offset() as isize),
                                length as usize
                            )
                        );
                        field_names.index_mut(field_index as usize).assign(t);
                    }
                    *total_allocated_size.m() = (*total_allocated_size).wrapping_add(length as usize);
                }
                if !decoder.ok() {
                    break;
                }
            }
        } else {
            // We don't care about this subsection here.
            decoder.consume_bytes(name_payload_len, c"name subsection payload".p());
        }
    }
}

/// A task that validates multiple functions in parallel, storing the earliest
/// validation error in {this} decoder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsTask {
    pub base: JobTask,
    pub wire_bytes: Vector<u8>,
    pub module: Ptr<WasmModule>,
    pub enabled_features: WasmEnabledFeatures,
    pub filter: function_2<i32>,
    pub next_function: atomic<i32, __atomic_base<i32>>,
    pub after_last_function: i32,
    pub set_error_mutex: Mutex,
    pub error_out: Ptr<WasmError>,
    pub detected_features: Ptr<AtomicWasmDetectedFeatures>,
}

rt::derives!(ValidateFunctionsTask, base: JobTask);

impl ValidateFunctionsTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ValidateFunctionsTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALIDATE_FUNCTIONS_TASK_VTABLE));
        self.set_error_mutex.destroy();
        self.filter.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        wire_bytes: Vector<u8>,
        module: Ptr<WasmModule>,
        enabled_features: WasmEnabledFeatures,
        error_out: Ptr<WasmError>,
        detected_features: Ptr<AtomicWasmDetectedFeatures>,
    ) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(VALIDATE_FUNCTIONS_TASK_VTABLE));
        self.m().wire_bytes = wire_bytes;
        self.m().module = module;
        self.m().enabled_features = enabled_features;
        self.m().filter = <function_2<i32>>::new();
        self.m().next_function = atomic::<i32, __atomic_base<i32>>::from_value(module.num_imported_functions as i32);
        self.m().after_last_function = self.next_function.to_value().wrapping_add(module.num_declared_functions as i32);
        self.set_error_mutex.construct();
        self.m().error_out = error_out;
        self.m().detected_features = detected_features;
        rt::dcheck!(!error_out.has_error());
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let mut detected_features = WasmDetectedFeatures::new();
        rt::object!(zone = Zone::construct(get_wasm_engine().allocator(), c"Wasm ValidateFunctionsTask".p()));
        loop {
            // Get the index of the next function to validate.
            // {fetch_add} might overrun {after_last_function} by a bit. Since the
            // number of functions is limited to a value much smaller than the
            // integer range, overflow is near impossible to happen.
            let func_index = self.next_function.fetch_add(1, MEMORY_ORDER_RELAXED);
            if func_index >= self.after_last_function {
                self.update_detected_features(detected_features);
                return;
            }
            rt::dcheck!(0 <= func_index);
            zone.reset();
            if !self.validate_function(func_index, zone, detected_features.p()) {
                // No need to validate any more functions.
                self.next_function.store(self.after_last_function, MEMORY_ORDER_RELAXED);
                return;
            }
            if delegate.should_yield() {
                break;
            }
        }
        self.update_detected_features(detected_features);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize {
        let next_func = self.next_function.load(MEMORY_ORDER_RELAXED);
        self.after_last_function.wrapping_sub(next_func).max(0) as usize
    }

    #[inline]
    pub unsafe fn validate_function(
        &self,
        func_index: i32,
        zone: Ptr<Zone>,
        detected_features: Ptr<WasmDetectedFeatures>,
    ) -> bool {
        let function = self.module.functions.index(func_index as usize);
        rt::dcheck!(0 < function.code.offset());
        let body = FunctionBody::new(
            function.sig,
            function.code.offset(),
            self.wire_bytes.begin().offset(function.code.offset() as isize),
            self.wire_bytes.begin().offset(function.code.end_offset() as isize),
        );
        rt::object!(
            VoidResult,
            validation_result =
                validate_function_body(zone, self.enabled_features, self.module, detected_features, body.p())
        );
        if validation_result.failed() {
            self.set_error(func_index, Ptr::to(&mut rt::scoped(WasmError::new_move(validation_result.error_move())).0));
            return false;
        }
        true
    }

    /// Set the error from the argument if it's earlier than the error we already
    /// have (or if we have none yet). Thread-safe.
    #[inline]
    pub unsafe fn set_error(&self, func_index: i32, error: Ptr<WasmError>) {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.set_error_mutex.p()));
        if self.error_out.has_error() && (*self.error_out).offset() <= (*error).offset() {
            return;
        }
        rt::temp!(t, WasmError);
        rt::temp!(t_2, WasmError);
        self.error_out.assign_move({
            let wire_bytes = self.wire_bytes;
            let module = self.module;
            *t.p().m() = WasmError::new_copy(error);
            get_wasm_error_with_name(t_2.p(), wire_bytes, func_index, module, t.live());
            t_2.live()
        });
    }

    #[inline]
    pub unsafe fn update_detected_features(&self, detected_features: WasmDetectedFeatures) {
        let mut old_features =
            AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
                &*self.detected_features,
                MEMORY_ORDER_RELAXED,
            );
        while !AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::compare_exchange_weak(&*self.detected_features, old_features.p(), WasmDetectedFeatures::from_wasm_detected_feature(old_features.bitor(detected_features.base)), MEMORY_ORDER_RELAXED) {
            // Retry with updated {old_features}.
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsTaskVtable {
    pub destroy: unsafe fn(*mut ValidateFunctionsTask),
    pub delete: unsafe fn(*mut ValidateFunctionsTask),
    pub run: unsafe fn(*mut ValidateFunctionsTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ValidateFunctionsTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static VALIDATE_FUNCTIONS_TASK_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValidateFunctionsTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn validate_functions(
    ret: Ptr<WasmError>,
    module: Ptr<WasmModule>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: Vector<u8>,
    detected_features_out: Ptr<WasmDetectedFeatures>,
) {
    // Create a {ValidateFunctionsTask} to validate all functions. The earliest
    // error found will be set on this decoder.
    *ret.m() = WasmError::new();
    let _validation_error = rt::guard(ret);
    let mut detected_features = AtomicWasmDetectedFeatures::new();
    rt::scoped!(unique_ptr<JobTask, default_delete<JobTask>>, validate_job = unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique_validate_functions_task(wire_bytes, module, enabled_features, ret, detected_features.p())).0)));
    if V8_FLAGS.single_threaded.to_value() {
        // In single-threaded mode, run the {ValidateFunctionsTask} synchronously.
        let mut delegate = NeverYieldDelegate::new();
        validate_job.run(delegate.p().cast());
    } else {
        // Spawn the task and join it.
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = V8::get_current_platform().create_job(TaskPriority::UserVisible, unique_ptr::new_move(validate_job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_601_VALUE.p() })));
        job_handle.join();
    }
    detected_features_out.bitor_assign(
        AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
            &detected_features,
            MEMORY_ORDER_RELAXED,
        )
        .base,
    );
    core::mem::forget(_validation_error);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverYieldDelegate {
    pub base: JobDelegate,
}

rt::derives!(NeverYieldDelegate, base: JobDelegate);

impl NeverYieldDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobDelegate::new() };
        this.vptr = Ptr::new(rt::table!(NEVER_YIELD_DELEGATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn should_yield(&self) -> bool { false }

    #[inline]
    pub unsafe fn is_joining_thread(&self) -> bool { unimplemented!() }

    #[inline]
    pub unsafe fn notify_concurrency_increase(&self) { unimplemented!() }

    #[inline]
    pub unsafe fn get_task_id(&self) -> u8 { unimplemented!() }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverYieldDelegateVtable {
    pub should_yield: unsafe fn(*mut NeverYieldDelegate) -> bool,
    pub notify_concurrency_increase: unsafe fn(*mut NeverYieldDelegate),
    pub get_task_id: unsafe fn(*mut NeverYieldDelegate) -> u8,
    pub is_joining_thread: unsafe fn(*const NeverYieldDelegate) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static NEVER_YIELD_DELEGATE_VTABLE: rt::Const<(rt::VTable<NeverYieldDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NeverYieldDelegateVtable {
            should_yield: |p0| unsafe { (*p0).should_yield() },
            notify_concurrency_increase: |p0| unsafe { (*p0).notify_concurrency_increase() },
            get_task_id: |p0| unsafe { (*p0).get_task_id() },
            is_joining_thread: |p0| unsafe { (*p0).is_joining_thread() },
        },
    },));

pub unsafe fn get_wasm_error_with_name(
    ret: Ptr<WasmError>,
    wire_bytes: Vector<u8>,
    func_index: i32,
    module: Ptr<WasmModule>,
    error: Ptr<WasmError>,
) {
    let name = ModuleWireBytes::new(wire_bytes).get_name_or_null_i32(func_index, module);
    if name.begin().is_null() {
        *ret.m() = WasmError::with_offset_and_format(
            (*error).offset(),
            c"Compiling function #%d failed: %s".p(),
            rt::va!(func_index, error.message().c_str()),
        );
    } else {
        rt::local!(truncated_name = TruncatedUserString::construct(name));
        *ret.m() = WasmError::with_offset_and_format(
            (*error).offset(),
            c"Compiling function #%d:\"%.*s\" failed: %s".p(),
            rt::va!(func_index, truncated_name.length(), truncated_name.start(), error.message().c_str()),
        );
    }
}

impl DecodedNameSection {
    pub unsafe fn construct(&self, wire_bytes: Vector<u8>, name_section: WireBytesRef) {
        self.m().local_names = IndirectNameMap::new();
        self.m().label_names = IndirectNameMap::new();
        self.m().type_names = NameMap::new();
        self.m().table_names = NameMap::new();
        self.m().memory_names = NameMap::new();
        self.m().global_names = NameMap::new();
        self.m().element_segment_names = NameMap::new();
        self.m().data_segment_names = NameMap::new();
        self.m().field_names = IndirectNameMap::new();
        self.m().tag_names = NameMap::new();
        if name_section.is_empty() {
            // No name section.
            return;
        }
        rt::scoped!(
            Decoder,
            decoder = Decoder::with_start(
                wire_bytes.begin().offset(name_section.offset() as isize),
                wire_bytes.begin().offset(name_section.end_offset() as isize),
                name_section.offset()
            )
        );
        while decoder.ok() && decoder.more() {
            let name_type = decoder.consume_u8(c"name type".p());
            if (name_type & 0x80) != 0 {
                // no varuint7
                break;
            }
            let name_payload_len = decoder.consume_u32v(c"name payload length".p());
            if !decoder.check_available(name_payload_len) {
                break;
            }
            match NameSectionKindCode::try_from_raw(name_type) {
                Some(NameSectionKindCode::ModuleCode | NameSectionKindCode::FunctionCode) => {
                    // Already handled elsewhere.
                    decoder.consume_bytes(name_payload_len, c"skip".p());
                }
                Some(NameSectionKindCode::LocalCode) => {
                    const { assert!(V8_MAX_WASM_FUNCTION_LOCALS <= MAX_KEY as usize) };
                    decode_indirect_name_map(self.local_names.p(), decoder.p(), name_payload_len);
                }
                Some(NameSectionKindCode::LabelCode) => {
                    const { assert!(V8_MAX_WASM_FUNCTION_SIZE <= MAX_KEY as usize) };
                    decode_indirect_name_map(self.label_names.p(), decoder.p(), name_payload_len);
                }
                Some(NameSectionKindCode::TypeCode) => {
                    const { assert!(V8_MAX_WASM_TYPES <= MAX_KEY as usize) };
                    decode_name_map(self.type_names.p(), decoder.p(), name_payload_len, SKIP_NAMES);
                }
                Some(NameSectionKindCode::TableCode) => {
                    const { assert!(V8_MAX_WASM_TABLES <= MAX_KEY as usize) };
                    decode_name_map(self.table_names.p(), decoder.p(), name_payload_len, SKIP_NAMES);
                }
                Some(NameSectionKindCode::MemoryCode) => {
                    const { assert!(V8_MAX_WASM_MEMORIES <= MAX_KEY as usize) };
                    decode_name_map(self.memory_names.p(), decoder.p(), name_payload_len, SKIP_NAMES);
                }
                Some(NameSectionKindCode::GlobalCode) => {
                    const { assert!(V8_MAX_WASM_GLOBALS <= MAX_KEY as usize) };
                    decode_name_map(self.global_names.p(), decoder.p(), name_payload_len, SKIP_NAMES);
                }
                Some(NameSectionKindCode::ElementSegmentCode) => {
                    const { assert!(V8_MAX_WASM_TABLE_INIT_ENTRIES <= MAX_KEY as usize) };
                    decode_name_map(self.element_segment_names.p(), decoder.p(), name_payload_len, SKIP_NAMES);
                }
                Some(NameSectionKindCode::DataSegmentCode) => {
                    const { assert!(V8_MAX_WASM_DATA_SEGMENTS <= MAX_KEY as usize) };
                    decode_name_map(self.data_segment_names.p(), decoder.p(), name_payload_len, SKIP_NAMES);
                }
                Some(NameSectionKindCode::FieldCode) => {
                    const { assert!(V8_MAX_WASM_TYPES <= MAX_KEY as usize) };
                    const { assert!(V8_MAX_WASM_STRUCT_FIELDS <= MAX_KEY as usize) };
                    decode_indirect_name_map(self.field_names.p(), decoder.p(), name_payload_len);
                }
                Some(NameSectionKindCode::TagCode) => {
                    const { assert!(V8_MAX_WASM_TAGS <= MAX_KEY as usize) };
                    decode_name_map(self.tag_names.p(), decoder.p(), name_payload_len, SKIP_NAMES);
                }
                _ => {}
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/module_decoder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
