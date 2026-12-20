// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder.cc, src/wasm/module-decoder.h

use crate::include::v8_metrics::WasmModuleDecoded;
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, JobTask_vtable, Platform, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_WasmDetectedFeatures_0,
    atomic_i32,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_JobTask_1a2db, unique_ptr_ModuleDecoderImpl};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_WasmModuleDecoded_1};
use crate::lib::__tree::__tree_iterator_8dfa;
use crate::lib::__utility::pair::pair_968c;
use crate::lib::__vector::vector::{vector_CustomSectionOffset, vector_UniqueArray_i8, vector_WasmFunction};
use crate::lib::map::{__map_iterator, map_u32_vector_UniqueArray_i8};
use crate::lib::source_location::{__Cr_source_location___impl_value_5fed2, source_location};
use crate::lib::string::basic_string;
use crate::opaque::EmptyNamesTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_b5b25};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_ModuleDecoderImpl_0, make_unique_ValidateFunctionsTask_0};
use crate::src::copies::lib::__utility::pair::make_pair_bf57;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::logging::metrics::Recorder;
use crate::src::objects::contexts::NativeContext;
use crate::src::strings::unicode::utf8_variant;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::decoder::{Decoder, ITracer, ITracer_NoTrace};
use crate::src::wasm::function_body_decoder::{FunctionBody, ValidateFunctionBody};
use crate::src::wasm::module_decoder_impl::{
    IdentifyUnknownSectionInternal, ModuleDecoderImpl, WasmSectionIterator, consume_string, validate_utf8,
};
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_constants::{
    SectionCode, kBranchHintsSectionCode, kBranchHintsString, kBuildIdSectionCode, kBuildIdString, kCodeSectionCode,
    kCompilationPrioritySectionCode, kCompilationPriorityString, kDataCountSectionCode, kDataSectionCode,
    kDataSegmentCode, kDebugInfoSectionCode, kDebugInfoString, kElementSectionCode, kElementSegmentCode,
    kExportSectionCode, kExternalDebugInfoSectionCode, kExternalDebugInfoString, kFieldCode, kFunctionCode,
    kFunctionSectionCode, kGlobalCode, kGlobalSectionCode, kImportSectionCode, kInstTraceSectionCode, kInstTraceString,
    kLabelCode, kLastKnownModuleSection, kLocalCode, kMemoryCode, kMemorySectionCode, kModuleCode, kNameSectionCode,
    kNameString, kSourceMappingURLSectionCode, kSourceMappingURLString, kStartSectionCode, kStringRefSectionCode,
    kTableCode, kTableSectionCode, kTagCode, kTagSectionCode, kTypeCode, kTypeSectionCode, kUnknownSectionCode,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{kV8MaxWasmModuleSize, kV8MaxWasmTypes};
use crate::src::wasm::wasm_module::{AdaptiveMap, ModuleWireBytes, TruncatedUserString, WasmModule, WireBytesRef, kMaxKey};
use crate::src::wasm::wasm_result::{Result_, WasmError};
use crate::src::zone::zone::Zone;

pub unsafe fn SectionName(code: SectionCode) -> *const i8 {
    match code {
        kUnknownSectionCode => c"Unknown".as_ptr(),
        kTypeSectionCode => c"Type".as_ptr(),
        kImportSectionCode => c"Import".as_ptr(),
        kFunctionSectionCode => c"Function".as_ptr(),
        kTableSectionCode => c"Table".as_ptr(),
        kMemorySectionCode => c"Memory".as_ptr(),
        kGlobalSectionCode => c"Global".as_ptr(),
        kExportSectionCode => c"Export".as_ptr(),
        kStartSectionCode => c"Start".as_ptr(),
        kCodeSectionCode => c"Code".as_ptr(),
        kElementSectionCode => c"Element".as_ptr(),
        kDataSectionCode => c"Data".as_ptr(),
        kTagSectionCode => c"Tag".as_ptr(),
        kStringRefSectionCode => c"StringRef".as_ptr(),
        kDataCountSectionCode => c"DataCount".as_ptr(),
        kNameSectionCode => kNameString.p() as *const i8,
        kSourceMappingURLSectionCode => kSourceMappingURLString.p() as *const i8,
        kDebugInfoSectionCode => kDebugInfoString.p() as *const i8,
        kExternalDebugInfoSectionCode => kExternalDebugInfoString.p() as *const i8,
        kBuildIdSectionCode => kBuildIdString.p() as *const i8,
        kInstTraceSectionCode => kInstTraceString.p() as *const i8,
        kBranchHintsSectionCode => kBranchHintsString.p() as *const i8,
        kCompilationPrioritySectionCode => kCompilationPriorityString.p() as *const i8,
        _ => c"<unknown>".as_ptr(),
    }
}

pub unsafe fn DecodeWasmModule_Isolate_ptr(
    ret: *mut Result_<shared_ptr<WasmModule>>,
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: base_Vector_d161b<u8>,
    validate_functions: bool,
    decoding_method: DecodingMethod,
    detected_features: *mut WasmDetectedFeatures,
) {
    rt::local!(delayed_counters, DelayedCounterUpdates);
    DelayedCounterUpdates::ctor(delayed_counters);
    let _delayed_counters = rt::guard(delayed_counters);
    let mut metrics_event =
        __Cr_optional_695cf::<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>::__Cr_new_9b70d();
    DecodeWasmModule_DelayedCounterUpdates_ptr(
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
    DelayedCounterUpdates::Publish(delayed_counters, isolate);
    Recorder::AddMainThreadEvent_WasmModuleDecoded(
        (*Isolate::metrics_recorder(isolate)).op_arrow(),
        __Cr_optional_695cf::<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>::__Cr_value_5a4c3(
            &raw mut metrics_event,
        ),
        Isolate::GetOrRegisterRecorderContextId(
            isolate,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        ),
    );
    core::mem::forget(_result);
}

pub unsafe fn DecodeWasmModule_DelayedCounterUpdates_ptr(
    ret: *mut Result_<shared_ptr<WasmModule>>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: base_Vector_d161b<u8>,
    validate_functions: bool,
    delayed_counters: *mut DelayedCounterUpdates,
    metrics_event: *mut __Cr_optional_695cf<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>,
    decoding_method: DecodingMethod,
    detected_features: *mut WasmDetectedFeatures,
) {
    let module_size_histogram: rt::MemberFn =
        rt::MemberFn::new(Counters::wasm_wasm_module_size_bytes as unsafe fn(*mut Counters) -> *mut Histogram);
    const { assert!(kV8MaxWasmModuleSize < kMaxInt as usize) };
    DelayedCounterUpdates::AddSample(delayed_counters, module_size_histogram, wire_bytes.size() as i32);
    let mut start = TimeTicks::new();
    if TimeTicks::IsHighResolution() {
        start = TimeTicks::Now();
    }
    DecodeWasmModule(ret, enabled_features, wire_bytes, validate_functions, detected_features);
    let _result = rt::guard(ret);
    if Result_::<shared_ptr<WasmModule>>::ok(ret) {
        let histogram: rt::MemberFn =
            rt::MemberFn::new(Counters::wasm_functions_per_wasm_module as unsafe fn(*mut Counters) -> *mut Histogram);
        DelayedCounterUpdates::AddSample(
            delayed_counters,
            histogram,
            (*(*Result_::<shared_ptr<WasmModule>>::value_const(ret)).op_arrow()).num_declared_functions as i32,
        );
    }
    // Record event metrics.
    __Cr_optional_695cf::<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>::__Cr_emplace_T_467_86e45(
        metrics_event,
        &mut WasmModuleDecoded {
            async_: decoding_method == decoding_method::kAsync || decoding_method == decoding_method::kAsyncStream,
            streamed: decoding_method == decoding_method::kSyncStream
                || decoding_method == decoding_method::kAsyncStream,
            success: Result_::<shared_ptr<WasmModule>>::ok(ret),
            module_size_in_bytes: wire_bytes.size(),
            function_count: if Result_::<shared_ptr<WasmModule>>::ok(ret) {
                (*(*Result_::<shared_ptr<WasmModule>>::value_const(ret)).op_arrow()).num_declared_functions
            } else {
                0u32
            } as usize,
            wall_clock_duration_in_us: -1,
        },
    );
    if !start.base.IsNull() {
        let duration = TimeTicks::Now().base.op_sub_TimeTicks(start);
        (*__Cr_optional_695cf::<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>::__Cr_op_arrow_27cff(
            metrics_event,
        ))
        .wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const duration);
    }
    core::mem::forget(_result);
}

pub unsafe fn DecodeWasmModule(
    ret: *mut Result_<shared_ptr<WasmModule>>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: base_Vector_d161b<u8>,
    validate_functions: bool,
    detected_features: *mut WasmDetectedFeatures,
) {
    rt::local!(decoder, ModuleDecoderImpl);
    ModuleDecoderImpl::ctor(decoder, enabled_features, wire_bytes, detected_features, *ITracer_NoTrace.p());
    let _decoder = rt::guard(decoder);
    ModuleDecoderImpl::DecodeModule(ret, decoder, validate_functions);
    let _result = rt::guard(ret);
    core::mem::forget(_result);
}

pub unsafe fn DecodeWasmModuleForDisassembler(
    ret: *mut Result_<shared_ptr<WasmModule>>,
    wire_bytes: base_Vector_d161b<u8>,
    tracer: *mut ITracer,
) {
    let kNoValidateFunctions = false;
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::local!(decoder, ModuleDecoderImpl);
    ModuleDecoderImpl::ctor(decoder, WasmEnabledFeatures::All(), wire_bytes, &raw mut unused_detected_features, tracer);
    let _decoder = rt::guard(decoder);
    ModuleDecoderImpl::DecodeModule(ret, decoder, kNoValidateFunctions);
}

impl ModuleDecoder {
    pub unsafe fn ctor(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: *mut WasmDetectedFeatures,
    ) {
        (*this).impl_ = make_unique_ModuleDecoderImpl_0(
            enabled_features,
            base_Vector_d161b::<u8>::new(),
            detected_features,
            *ITracer_NoTrace.p(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ModuleDecoderImpl::__Cr_dtor_ee88a(&raw mut (*this).impl_); }

    pub unsafe fn shared_module(this: *const Self) -> *const shared_ptr<WasmModule> {
        ModuleDecoderImpl::shared_module((*this).impl_.op_arrow())
    }

    pub unsafe fn DecodeModuleHeader(this: *mut Self, bytes: base_Vector_d161b<u8>) {
        ModuleDecoderImpl::DecodeModuleHeader((*this).impl_.op_arrow(), bytes);
    }

    pub unsafe fn DecodeSection(this: *mut Self, section_code: SectionCode, bytes: base_Vector_d161b<u8>, offset: u32) {
        ModuleDecoderImpl::DecodeSection((*this).impl_.op_arrow(), section_code, bytes, offset);
    }

    pub unsafe fn DecodeFunctionBody(this: *mut Self, index: u32, length: u32, offset: u32) {
        ModuleDecoderImpl::DecodeFunctionBody((*this).impl_.op_arrow(), index, length, offset);
    }

    pub unsafe fn StartCodeSection(this: *mut Self, section_bytes: WireBytesRef) {
        ModuleDecoderImpl::StartCodeSection((*this).impl_.op_arrow(), section_bytes);
    }

    pub unsafe fn CheckFunctionsCount(this: *mut Self, functions_count: u32, error_offset: u32) -> bool {
        ModuleDecoderImpl::CheckFunctionsCount((*this).impl_.op_arrow(), functions_count, error_offset)
    }

    pub unsafe fn FinishDecoding(ret: *mut Result_<shared_ptr<WasmModule>>, this: *mut Self) {
        ModuleDecoderImpl::FinishDecoding(ret, (*this).impl_.op_arrow());
    }

    /// Translates the unknown section that decoder is pointing to to an extended
    /// SectionCode if the unknown section is known to decoder.
    /// The decoder is expected to point after the section length and just before
    /// the identifier string of the unknown section.
    /// The return value is the number of bytes that were consumed.
    pub unsafe fn IdentifyUnknownSection(
        decoder: *mut Self,
        bytes: base_Vector_d161b<u8>,
        offset: u32,
        result: *mut SectionCode,
    ) -> usize {
        if !Self::ok(decoder) {
            return 0;
        }
        Decoder::Reset((*decoder).impl_.op_arrow() as *mut Decoder, bytes, offset);
        *result = IdentifyUnknownSectionInternal((*decoder).impl_.get() as *mut Decoder, *ITracer_NoTrace.p());
        rt::ptr_diff(Decoder::pc((*decoder).impl_.op_arrow() as *const Decoder), bytes.begin()) as usize
    }

    pub unsafe fn ok(this: *const Self) -> bool { Decoder::ok((*this).impl_.op_arrow() as *const Decoder) }
}

pub unsafe fn DecodeWasmSignatureForTesting(
    ret: *mut Result_<pair_968c>,
    enabled_features: WasmEnabledFeatures,
    bytes: base_Vector_d161b<u8>,
) {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::local!(decoder, ModuleDecoderImpl);
    ModuleDecoderImpl::ctor(decoder, enabled_features, bytes, &raw mut unused_detected_features, *ITracer_NoTrace.p());
    let _decoder = rt::guard(decoder);
    let mut sig = ModuleDecoderImpl::DecodeFunctionSignatureForTesting(decoder, bytes.begin());
    {
        rt::temp!(t_1, pair_968c);
        make_pair_bf57(
            t_1.p(),
            &raw mut (*(*ModuleDecoderImpl::shared_module(decoder)).op_arrow()).signature_storage,
            &raw mut sig,
        );
        Decoder::toResult_e2db(ret, decoder as *mut Decoder, t_1.live());
    }
}

pub unsafe fn DecodeCustomSections(ret: *mut vector_CustomSectionOffset, bytes: base_Vector_d161b<u8>) {
    rt::local!(decoder, Decoder);
    Decoder::ctor(decoder, bytes, 0);
    let _decoder = rt::guard(decoder);
    Decoder::consume_bytes(decoder, 4, c"wasm magic".as_ptr());
    Decoder::consume_bytes(decoder, 4, c"wasm version".as_ptr());
    *ret = vector_CustomSectionOffset::new();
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
            Decoder::error_i8_ptr(decoder, c"invalid section length".as_ptr());
            break;
        }
        let payload_length = section_length.wrapping_sub(payload_offset.wrapping_sub(section_start));
        Decoder::consume_bytes(decoder, payload_length, c"skip".as_ptr());
        if Decoder::failed(decoder) {
            break;
        }
        vector_CustomSectionOffset::__Cr_push_back_T_6da8b(
            ret,
            &mut CustomSectionOffset {
                section: WireBytesRef::new_u32(section_start, section_length),
                name: WireBytesRef::new_u32(name_offset, name_length),
                payload: WireBytesRef::new_u32(payload_offset, payload_length),
            },
        );
    }
    core::mem::forget(_result);
}

pub unsafe fn FindNameSection(decoder: *mut Decoder) -> bool {
    Decoder::consume_bytes(decoder, FindNameSection_kModuleHeaderSize as u32, c"module header".as_ptr());
    let mut section_iter = WasmSectionIterator::new(decoder, *ITracer_NoTrace.p());
    while Decoder::ok(decoder)
        && WasmSectionIterator::more(&raw const section_iter)
        && WasmSectionIterator::section_code(&raw const section_iter) != kNameSectionCode
    {
        WasmSectionIterator::advance(&raw mut section_iter, true);
    }
    if !WasmSectionIterator::more(&raw const section_iter) {
        return false;
    }
    // Reset the decoder to not read beyond the name section end.
    Decoder::Reset(decoder, WasmSectionIterator::payload(&raw const section_iter), Decoder::pc_offset(decoder));
    true
}

pub const FindNameSection_kModuleHeaderSize: i32 = 8;

pub const kAllowNames: StrongAlias<EmptyNamesTag, bool> =
    StrongAlias::<EmptyNamesTag, bool> { value_: true, _of: std::marker::PhantomData };

pub const kSkipNames: StrongAlias<EmptyNamesTag, bool> =
    StrongAlias::<EmptyNamesTag, bool> { value_: false, _of: std::marker::PhantomData };

pub unsafe fn DecodeNameMapInternal(
    target: *mut AdaptiveMap<WireBytesRef>,
    decoder: *mut Decoder,
    empty_names: StrongAlias<EmptyNamesTag, bool>,
) {
    let count = Decoder::consume_u32v(decoder, c"names count".as_ptr());
    for _ in 0..count {
        let index = Decoder::consume_u32v(decoder, c"index".as_ptr());
        let name = consume_string(decoder, utf8_variant::kLossyUtf8, c"name".as_ptr());
        if !Decoder::ok(decoder) {
            break;
        }
        if index > kMaxKey {
            continue;
        }
        if base_op_eq_T_T_b5b25::<EmptyNamesTag>(empty_names, kSkipNames) && name.is_empty() {
            continue;
        }
        if !validate_utf8(decoder, name) {
            continue;
        }
        AdaptiveMap::<WireBytesRef>::Put_WireBytesRef_ref(target, index, name);
    }
    AdaptiveMap::<WireBytesRef>::wasm_FinishInitialization_4462d(target);
}

pub unsafe fn DecodeNameMap(
    target: *mut AdaptiveMap<WireBytesRef>,
    decoder: *mut Decoder,
    subsection_payload_length: u32,
    empty_names: StrongAlias<EmptyNamesTag, bool>,
) {
    if AdaptiveMap::<WireBytesRef>::is_set(target) {
        Decoder::consume_bytes(decoder, subsection_payload_length, c"skip".as_ptr());
        return;
    }
    DecodeNameMapInternal(target, decoder, empty_names);
}

pub unsafe fn DecodeIndirectNameMap(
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
        if outer_index > kMaxKey {
            break;
        }
        let mut names = AdaptiveMap::<WireBytesRef>::new();
        let _names = rt::guard(&raw mut names);
        DecodeNameMapInternal(&raw mut names, decoder, kSkipNames);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::Put(target, outer_index, &raw mut names);
        if !Decoder::ok(decoder) {
            break;
        }
    }
    AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_FinishInitialization_44bfe(target);
}

/// Decode the function names from the name section. Returns the result as an
/// unordered map. Only names with valid utf8 encoding are stored and conflicts
/// are resolved by choosing the last name read.
pub unsafe fn DecodeFunctionNames(wire_bytes: base_Vector_d161b<u8>, names: *mut AdaptiveMap<WireBytesRef>) {
    rt::local!(decoder, Decoder);
    Decoder::ctor(decoder, wire_bytes, 0);
    let _decoder = rt::guard(decoder);
    if !FindNameSection(decoder) {
        return;
    }
    while Decoder::ok(decoder) && Decoder::more(decoder) {
        let name_type = Decoder::consume_u8(decoder, c"name type".as_ptr());
        if (name_type & 0x80) != 0 {
            // no varuint7
            break;
        }
        let name_payload_len = Decoder::consume_u32v(decoder, c"name payload length".as_ptr());
        if !Decoder::checkAvailable(decoder, name_payload_len) {
            break;
        }
        if name_type != kFunctionCode {
            Decoder::consume_bytes(decoder, name_payload_len, c"name subsection payload".as_ptr());
            continue;
        }
        // We need to allow empty function names for spec-conformant stack traces.
        DecodeNameMapInternal(names, decoder, kAllowNames);
        // The spec allows only one occurrence of each subsection. We could be
        // more permissive and allow repeated subsections; in that case we'd
        // have to delay calling {target.FinishInitialization()} on the function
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
pub unsafe fn DecodeCanonicalTypeNames(
    wire_bytes: base_Vector_d161b<u8>,
    module: *const WasmModule,
    typenames: *mut vector_UniqueArray_i8,
    fieldnames: *mut map_u32_vector_UniqueArray_i8,
    total_allocated_size: *mut usize,
) {
    let mut types_done = false;
    let mut fields_done = false;
    rt::local!(decoder, Decoder);
    Decoder::ctor(decoder, wire_bytes, 0);
    let _decoder = rt::guard(decoder);
    if !FindNameSection(decoder) {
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
        if !Decoder::checkAvailable(decoder, name_payload_len) {
            break;
        }
        if name_type == kTypeCode {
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
                let name = consume_string(decoder, utf8_variant::kLossyUtf8, c"name".as_ptr());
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
                if !<UniqueArray<i8>>::empty(vector_UniqueArray_i8::op_index(typenames, index as usize)) {
                    // We already have a name.
                    continue;
                }
                if !validate_utf8(decoder, name) {
                    continue;
                }
                let length = name.length();
                {
                    rt::temp!(t_1, UniqueArray<i8>);
                    <UniqueArray<i8>>::base_CopiedFrom_T_usize_1ef89(
                        t_1.p(),
                        base.offset(name.offset() as isize),
                        length as usize,
                    );
                    let a_2 = t_1.live();
                    <UniqueArray<i8>>::base_op_assign_T_85_a9415(
                        vector_UniqueArray_i8::op_index(typenames, index as usize),
                        a_2,
                    );
                }
                *total_allocated_size = (*total_allocated_size).wrapping_add(length as usize);
            }
        } else if name_type == kFieldCode {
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
                if struct_index as usize >= vector_UniqueArray_i8::size(typenames) {
                    return;
                }
                // Due to {module->has_struct()}, this is guaranteed to succeed.
                let struct_type = TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), canonical_index);
                let entry = map_u32_vector_UniqueArray_i8::try_emplace_usize(
                    fieldnames,
                    &raw const struct_index,
                    &mut (StructTypeBase::field_count(struct_type as *const StructTypeBase) as usize),
                );
                let field_names = &raw mut (*__map_iterator::<__tree_iterator_8dfa>::__Cr_op_arrow_const_f7497(
                    &raw const entry.first,
                ))
                .second;
                let fields_count = Decoder::consume_u32v(decoder, c"fields count".as_ptr());
                for _ in 0..fields_count {
                    let field_index = Decoder::consume_u32v(decoder, c"field index".as_ptr());
                    let name = consume_string(decoder, utf8_variant::kLossyUtf8, c"field name".as_ptr());
                    if !Decoder::ok(decoder) {
                        break;
                    }
                    if field_index as usize >= vector_UniqueArray_i8::size(field_names) {
                        continue;
                    }
                    if !<UniqueArray<i8>>::empty(vector_UniqueArray_i8::op_index(field_names, field_index as usize)) {
                        continue;
                    }
                    if !validate_utf8(decoder, name) {
                        continue;
                    }
                    let length = name.length();
                    {
                        rt::temp!(t_3, UniqueArray<i8>);
                        <UniqueArray<i8>>::base_CopiedFrom_T_usize_1ef89(
                            t_3.p(),
                            base.offset(name.offset() as isize),
                            length as usize,
                        );
                        let a_4 = t_3.live();
                        <UniqueArray<i8>>::base_op_assign_T_85_a9415(
                            vector_UniqueArray_i8::op_index(field_names, field_index as usize),
                            a_4,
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
    pub wire_bytes_: base_Vector_d161b<u8>,
    pub module_: *const WasmModule,
    pub enabled_features_: WasmEnabledFeatures,
    pub filter_: __Cr_function_8eaa9<i32>,
    pub next_function_: atomic_i32,
    pub after_last_function_: i32,
    pub set_error_mutex_: Mutex,
    pub error_out_: *mut WasmError,
    pub detected_features_: *mut __Cr_atomic_d82f7<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsTask_vtable {
    pub destroy: unsafe fn(*mut ValidateFunctionsTask),
    pub delete: unsafe fn(*mut ValidateFunctionsTask),
    pub Run: unsafe fn(*mut ValidateFunctionsTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ValidateFunctionsTask, usize) -> usize,
}

pub static ValidateFunctionsTask_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidateFunctionsTask_vtable {
            destroy: ValidateFunctionsTask::dtor,
            delete: |p0| unsafe {
                ValidateFunctionsTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ValidateFunctionsTask::Run,
            GetMaxConcurrency: ValidateFunctionsTask::GetMaxConcurrency,
        },
    },));

impl ValidateFunctionsTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ValidateFunctionsTask_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).set_error_mutex_);
        <__Cr_function_8eaa9<i32>>::__Cr_dtor_d0243(&raw mut (*this).filter_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wire_bytes: base_Vector_d161b<u8>,
        module: *const WasmModule,
        enabled_features: WasmEnabledFeatures,
        error_out: *mut WasmError,
        detected_features: *mut __Cr_atomic_d82f7<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const ValidateFunctionsTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).wire_bytes_ = wire_bytes;
        (*this).module_ = module;
        (*this).enabled_features_ = enabled_features;
        (*this).filter_ = <__Cr_function_8eaa9<i32>>::__Cr_new_31f15();
        (*this).next_function_ = atomic_i32::__Cr_new_T_c444d((*module).num_imported_functions as i32);
        (*this).after_last_function_ =
            <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const (*this).next_function_.base.base)
                .wrapping_add((*module).num_declared_functions as i32);
        Mutex::ctor(&raw mut (*this).set_error_mutex_);
        (*this).error_out_ = error_out;
        (*this).detected_features_ = detected_features;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let mut detected_features = WasmDetectedFeatures::new();
        rt::local!(zone, Zone);
        Zone::ctor(zone, WasmEngine::allocator(GetWasmEngine()), c"Wasm ValidateFunctionsTask".as_ptr());
        let _zone = rt::guard(zone);
        loop {
            // Get the index of the next function to validate.
            // {fetch_add} might overrun {after_last_function_} by a bit. Since the
            // number of functions is limited to a value much smaller than the
            // integer range, overflow is near impossible to happen.
            let func_index = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
                &raw mut (*this).next_function_.base,
                1,
                memory_order_relaxed,
            );
            if func_index >= (*this).after_last_function_ {
                Self::UpdateDetectedFeatures(this, detected_features);
                return;
            }
            Zone::Reset(zone);
            if !Self::ValidateFunction(this, func_index, zone, &raw mut detected_features) {
                // No need to validate any more functions.
                <__Cr___atomic_base_65f19<i32>>::store(
                    &raw mut (*this).next_function_.base.base,
                    (*this).after_last_function_,
                    memory_order_relaxed,
                );
                return;
            }
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                break;
            }
        }
        Self::UpdateDetectedFeatures(this, detected_features);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize {
        let next_func = <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).next_function_.base.base,
            memory_order_relaxed,
        );
        (*this).after_last_function_.wrapping_sub(next_func).max(0) as usize
    }

    #[inline]
    pub unsafe fn ValidateFunction(
        this: *mut Self,
        func_index: i32,
        zone: *mut Zone,
        detected_features: *mut WasmDetectedFeatures,
    ) -> bool {
        let function =
            vector_WasmFunction::op_index_const(&raw const (*(*this).module_).functions, func_index as usize);
        let body = FunctionBody::new(
            (*function).sig,
            (*function).code.offset(),
            (*this).wire_bytes_.begin().offset((*function).code.offset() as isize),
            (*this).wire_bytes_.begin().offset((*function).code.end_offset() as isize),
        );
        rt::local!(validation_result, Result_<*mut rt::c_void>);
        ValidateFunctionBody(
            validation_result,
            zone,
            (*this).enabled_features_,
            (*this).module_,
            detected_features,
            &raw const body,
        );
        let _validation_result = rt::guard(validation_result);
        if Result_::<*mut rt::c_void>::failed(validation_result) {
            {
                rt::temp!(t_1, WasmError);
                WasmError::wasm_ctor_WasmError_ref_44398(t_1.p(), Result_::<*mut rt::c_void>::error(validation_result));
                Self::SetError(this, func_index, t_1.live());
            }
            return false;
        }
        true
    }

    /// Set the error from the argument if it's earlier than the error we already
    /// have (or if we have none yet). Thread-safe.
    #[inline]
    pub unsafe fn SetError(this: *mut Self, func_index: i32, error: *mut WasmError) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).set_error_mutex_));
        if WasmError::has_error((*this).error_out_) && WasmError::offset((*this).error_out_) <= WasmError::offset(error)
        {
            return;
        }
        {
            rt::temp!(t_2, WasmError);
            rt::temp!(t_1, WasmError);
            WasmError::op_assign((*this).error_out_, {
                GetWasmErrorWithName(t_1.p(), (*this).wire_bytes_, func_index, (*this).module_, {
                    WasmError::wasm_ctor_WasmError_ref_ad0c7(t_2.p(), error);
                    t_2.live()
                });
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn UpdateDetectedFeatures(this: *mut Self, detected_features: WasmDetectedFeatures) {
        let mut old_features = __atomic_base_WasmDetectedFeatures_0::__Cr_load_memory_order_const_a0a8f(
            (*this).detected_features_ as *const __atomic_base_WasmDetectedFeatures_0,
            memory_order_relaxed,
        );
        while !__atomic_base_WasmDetectedFeatures_0::compare_exchange_weak(
            (*this).detected_features_ as *mut __atomic_base_WasmDetectedFeatures_0,
            &raw mut old_features,
            WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(
                old_features.base.base_op_or_T_const_10227(detected_features.base),
            ),
            memory_order_relaxed,
        ) {
            // Retry with updated {old_features}.
        }
    }
}

pub unsafe fn ValidateFunctions(
    ret: *mut WasmError,
    module: *const WasmModule,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: base_Vector_d161b<u8>,
    detected_features_out: *mut WasmDetectedFeatures,
) {
    // Create a {ValidateFunctionsTask} to validate all functions. The earliest
    // error found will be set on this decoder.
    WasmError::ctor(ret);
    let _validation_error = rt::guard(ret);
    let mut detected_features =
        __Cr_atomic_d82f7::<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>::__Cr_new_8403e();
    let mut validate_job = __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ValidateFunctionsTask>(
        &mut rt::scoped(make_unique_ValidateFunctionsTask_0(
            wire_bytes,
            module,
            enabled_features,
            ret,
            &raw mut detected_features,
        ))
        .0,
    );
    let _validate_job = rt::guard(&raw mut validate_job);
    if (*v8_flags.p()).single_threaded.to_bool() {
        // In single-threaded mode, run the {ValidateFunctionsTask} synchronously.
        let mut delegate = ValidateFunctions_NeverYieldDelegate::new();
        let this_1 = validate_job.op_arrow();
        ((**(this_1 as *const *const JobTask_vtable)).Run)(this_1, &raw mut delegate as *mut JobDelegate);
    } else {
        // Spawn the task and join it.
        let mut job_handle = Platform::CreateJob(
            V8::GetCurrentPlatform(),
            task_priority::kUserVisible,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut validate_job),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5fed2.p() }),
        );
        let _job_handle = rt::guard(&raw mut job_handle);
        let this_2 = job_handle.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
    }
    EnumSet::<WasmDetectedFeature, usize>::op_or_assign(
        detected_features_out as *mut EnumSet<WasmDetectedFeature, usize>,
        __atomic_base_WasmDetectedFeatures_0::__Cr_load_memory_order_const_a0a8f(
            &raw const detected_features.base,
            memory_order_relaxed,
        )
        .base,
    );
    core::mem::forget(_validation_error);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctions_NeverYieldDelegate_vtable {
    pub ShouldYield: unsafe fn(*mut ValidateFunctions_NeverYieldDelegate) -> bool,
    pub NotifyConcurrencyIncrease: unsafe fn(*mut ValidateFunctions_NeverYieldDelegate),
    pub GetTaskId: unsafe fn(*mut ValidateFunctions_NeverYieldDelegate) -> u8,
    pub IsJoiningThread: unsafe fn(*const ValidateFunctions_NeverYieldDelegate) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctions_NeverYieldDelegate {
    pub base: JobDelegate,
}

pub static ValidateFunctions_NeverYieldDelegate_VTABLE: rt::Const<(
    rt::VTable<ValidateFunctions_NeverYieldDelegate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValidateFunctions_NeverYieldDelegate_vtable {
        ShouldYield: ValidateFunctions_NeverYieldDelegate::ShouldYield,
        NotifyConcurrencyIncrease: ValidateFunctions_NeverYieldDelegate::NotifyConcurrencyIncrease,
        GetTaskId: ValidateFunctions_NeverYieldDelegate::GetTaskId,
        IsJoiningThread: ValidateFunctions_NeverYieldDelegate::IsJoiningThread,
    },
},));

impl ValidateFunctions_NeverYieldDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobDelegate::new() };
        this.base.vptr = &raw const ValidateFunctions_NeverYieldDelegate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ShouldYield(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn IsJoiningThread(this: *const Self) -> bool {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn GetTaskId(this: *mut Self) -> u8 { FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()) }
}

pub unsafe fn GetWasmErrorWithName(
    ret: *mut WasmError,
    wire_bytes: base_Vector_d161b<u8>,
    func_index: i32,
    module: *const WasmModule,
    error: *mut WasmError,
) {
    let name = ModuleWireBytes::GetNameOrNull_i32(&ModuleWireBytes::new(wire_bytes), func_index, module);
    if name.begin().is_null() {
        WasmError::ctor_u32_i8_ptr(
            ret,
            WasmError::offset(error),
            c"Compiling function #%d failed: %s".as_ptr(),
            rt::va!(func_index, <basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(error))),
        );
    } else {
        rt::local!(truncated_name, TruncatedUserString);
        TruncatedUserString::ctor_const_i8(truncated_name, name);
        WasmError::ctor_u32_i8_ptr(
            ret,
            WasmError::offset(error),
            c"Compiling function #%d:\"%.*s\" failed: %s".as_ptr(),
            rt::va!(
                func_index,
                TruncatedUserString::length(truncated_name),
                TruncatedUserString::start(truncated_name),
                <basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(error))
            ),
        );
    }
}

impl DecodedNameSection {
    pub unsafe fn ctor(this: *mut Self, wire_bytes: base_Vector_d161b<u8>, name_section: WireBytesRef) {
        (*this).local_names_ = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::new();
        (*this).label_names_ = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::new();
        (*this).type_names_ = AdaptiveMap::<WireBytesRef>::new();
        (*this).table_names_ = AdaptiveMap::<WireBytesRef>::new();
        (*this).memory_names_ = AdaptiveMap::<WireBytesRef>::new();
        (*this).global_names_ = AdaptiveMap::<WireBytesRef>::new();
        (*this).element_segment_names_ = AdaptiveMap::<WireBytesRef>::new();
        (*this).data_segment_names_ = AdaptiveMap::<WireBytesRef>::new();
        (*this).field_names_ = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::new();
        (*this).tag_names_ = AdaptiveMap::<WireBytesRef>::new();
        if name_section.is_empty() {
            // No name section.
            return;
        }
        rt::local!(decoder, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u32(
            decoder,
            wire_bytes.begin().offset(name_section.offset() as isize),
            wire_bytes.begin().offset(name_section.end_offset() as isize),
            name_section.offset(),
        );
        let _decoder = rt::guard(decoder);
        while Decoder::ok(decoder) && Decoder::more(decoder) {
            let name_type = Decoder::consume_u8(decoder, c"name type".as_ptr());
            if (name_type & 0x80) != 0 {
                // no varuint7
                break;
            }
            let name_payload_len = Decoder::consume_u32v(decoder, c"name payload length".as_ptr());
            if !Decoder::checkAvailable(decoder, name_payload_len) {
                break;
            }
            match name_type {
                kModuleCode | kFunctionCode => {
                    // Already handled elsewhere.
                    Decoder::consume_bytes(decoder, name_payload_len, c"skip".as_ptr());
                }
                kLocalCode => {
                    DecodeIndirectNameMap(&raw mut (*this).local_names_, decoder, name_payload_len);
                }
                kLabelCode => {
                    DecodeIndirectNameMap(&raw mut (*this).label_names_, decoder, name_payload_len);
                }
                kTypeCode => {
                    DecodeNameMap(&raw mut (*this).type_names_, decoder, name_payload_len, kSkipNames);
                }
                kTableCode => {
                    DecodeNameMap(&raw mut (*this).table_names_, decoder, name_payload_len, kSkipNames);
                }
                kMemoryCode => {
                    DecodeNameMap(&raw mut (*this).memory_names_, decoder, name_payload_len, kSkipNames);
                }
                kGlobalCode => {
                    DecodeNameMap(&raw mut (*this).global_names_, decoder, name_payload_len, kSkipNames);
                }
                kElementSegmentCode => {
                    DecodeNameMap(&raw mut (*this).element_segment_names_, decoder, name_payload_len, kSkipNames);
                }
                kDataSegmentCode => {
                    DecodeNameMap(&raw mut (*this).data_segment_names_, decoder, name_payload_len, kSkipNames);
                }
                kFieldCode => {
                    const { assert!(kV8MaxWasmTypes <= kMaxKey as usize) };
                    DecodeIndirectNameMap(&raw mut (*this).field_names_, decoder, name_payload_len);
                }
                kTagCode => {
                    DecodeNameMap(&raw mut (*this).tag_names_, decoder, name_payload_len, kSkipNames);
                }
                _ => {}
            }
        }
    }
}

#[inline]
pub unsafe fn IsValidSectionCode(byte: u8) -> bool {
    // Allow everything within [kUnknownSectionCode, kLastKnownModuleSection].
    const { assert!(kUnknownSectionCode as i32 == 0) };
    byte as i32 <= kLastKnownModuleSection as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodedNameSection {
    pub local_names_: AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    pub label_names_: AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    pub type_names_: AdaptiveMap<WireBytesRef>,
    pub table_names_: AdaptiveMap<WireBytesRef>,
    pub memory_names_: AdaptiveMap<WireBytesRef>,
    pub global_names_: AdaptiveMap<WireBytesRef>,
    pub element_segment_names_: AdaptiveMap<WireBytesRef>,
    pub data_segment_names_: AdaptiveMap<WireBytesRef>,
    pub field_names_: AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    pub tag_names_: AdaptiveMap<WireBytesRef>,
}

impl DecodedNameSection {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).tag_names_);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_dtor_6e88b(&raw mut (*this).field_names_);
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).data_segment_names_);
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).element_segment_names_);
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).global_names_);
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).memory_names_);
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).table_names_);
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).type_names_);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_dtor_6e88b(&raw mut (*this).label_names_);
        AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_dtor_6e88b(&raw mut (*this).local_names_);
    }
}

pub type DecodingMethod = i32;
pub mod decoding_method {
    pub const kSync: i32 = 0;
    pub const kAsync: i32 = 1;
    pub const kSyncStream: i32 = 2;
    pub const kAsyncStream: i32 = 3;
    pub const kDeserialize: i32 = 4;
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
    pub impl_: unique_ptr_ModuleDecoderImpl,
}

impl ModuleDecoder {
    #[inline]
    pub unsafe fn module(this: *const Self) -> *mut WasmModule { (*Self::shared_module(this)).get() }
}
