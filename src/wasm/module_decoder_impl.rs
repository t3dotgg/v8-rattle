// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder-impl.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{fwrite, stderr};
use crate::lib::__algorithm::stable_sort::stable_sort_5a10;
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair, pair_bool_SharedFlag, pair_string_view_SectionCode,
};
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_CanonicalTypeIndex, vector_TypeDefinition, vector_WasmDataSegment,
    vector_WasmElemSegment, vector_WasmExport, vector_WasmFunction, vector_WasmGlobal, vector_WasmImport,
    vector_WasmMemory, vector_WasmStringRefLiteral, vector_WasmTable, vector_WasmTag, vector_pair_u32_CallTargetVector,
    vector_pair_u32_u32, vector_pair_u32_u8, vector_tuple_u32_u32_u32,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{CompilationPriorities, map_u32_8547, map_u32_vector_pair_u32_u8};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::tuple::tuple_u32_u32_u32;
use crate::lib::unordered_map::BranchHintInfo;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::small_vector::{CallTargetVector, SmallVector_ValueType_8, base_kInlineSize_b0ac7};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_b5b25};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType_1, Signature, SignatureBuilder_FunctionSig_ValueType,
    internal_FixedSizeSignature_bf14f,
};
use crate::src::common::globals::{BranchHint, branch_hint, kBitsPerByte, kMaxUInt32, kMaxUInt64};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_WasmModule_0;
use crate::src::copies::lib::tuple::{get_0_u32_u32_u32, get_1_u32_u32_u32, get_2_u32_u32_u32};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::strings::unicode::{Utf8, Utf8Variant, Wtf8, utf8_variant};
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface;
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag, ITracer, ITracer_NoTrace, ITracer_vtable};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::{
    Populate, Populate_ValueType_ptr, ValidateHeapType, ValidateValueType, WasmFullDecoder_a2bc,
    read_heap_type_FullValidationTag, read_value_type_FullValidationTag,
};
use crate::src::wasm::module_decoder::{IsValidSectionCode, SectionName, ValidateFunctions};
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    HeapType, ModuleTypeIndex, TypeIndex, ValueType, ValueTypeBase, kExact, kNoSuperType, kWasmBottom, kWasmFuncRef,
    kWasmI16, kWasmI32, kWasmI32_, kWasmI64, kWasmI8, ref_type_kind,
};
use crate::src::wasm::wasm_constants::{
    ImportExportKindCode, SectionCode, kActiveNoIndex, kActiveWithIndex, kBranchHintsSectionCode, kBranchHintsString,
    kBuildIdSectionCode, kBuildIdString, kCallTargetsSectionCode, kCallTargetsString, kCodeSectionCode,
    kCompactImportByModule, kCompactImportByModuleAndType, kCompilationPrioritySectionCode, kCompilationPriorityString,
    kDataCountSectionCode, kDataSectionCode, kDebugInfoSectionCode, kDebugInfoString, kElementSectionCode,
    kExceptionAttribute, kExportSectionCode, kExternalDebugInfoSectionCode, kExternalDebugInfoString,
    kExternalExactFunction, kExternalFunction, kExternalGlobal, kExternalMemory, kExternalTable, kExternalTag,
    kFirstSectionInModule, kFirstUnorderedSection, kFunctionSectionCode, kGlobalSectionCode, kI16Code, kI8Code,
    kImportSectionCode, kInstFrequenciesSectionCode, kInstTraceSectionCode, kInstTraceString,
    kInstructionFrequenciesString, kLastKnownModuleSection, kMemorySectionCode, kModuleCode, kNameSectionCode,
    kNameString, kOptimizationPriorityExecutedOnceSentinel, kOptimizationPriorityNotSpecifiedSentinel, kPassive,
    kSharedFlagCode, kSourceMappingURLSectionCode, kSourceMappingURLString, kStartSectionCode, kStringRefSectionCode,
    kTableSectionCode, kTagSectionCode, kTypeSectionCode, kUnknownSectionCode, kWasmArrayTypeCode, kWasmContTypeCode,
    kWasmDescribesCode, kWasmDescriptorCode, kWasmFunctionTypeCode, kWasmMagic, kWasmRecursiveTypeGroupCode,
    kWasmStructTypeCode, kWasmSubtypeCode, kWasmSubtypeFinalCode, kWasmVersion,
};
use crate::src::wasm::wasm_engine::{max_module_size, max_table_init_entries, max_table_size};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{
    kSpecMaxMemory32Pages, kSpecMaxMemory64Pages, kV8MaxRttSubtypingDepth, kV8MaxWasmDataSegments, kV8MaxWasmExports,
    kV8MaxWasmFunctionParams, kV8MaxWasmFunctionReturns, kV8MaxWasmFunctionSize, kV8MaxWasmGlobals, kV8MaxWasmImports,
    kV8MaxWasmMemories, kV8MaxWasmStringLength, kV8MaxWasmStringLiterals, kV8MaxWasmStructFields, kV8MaxWasmTables,
    kV8MaxWasmTags, kV8MaxWasmTypes,
};
use crate::src::wasm::wasm_module::{
    AddressType, CompilationPriority, GetWireBytesHash, TruncatedUserString, TypeDefinition, UpdateComputedInformation,
    WasmDebugSymbols, WasmElemSegment, WasmElemSegment_ElementType, WasmElemSegment_Status, WasmExport, WasmFunction,
    WasmGlobal, WasmImport, WasmMemory, WasmModule, WasmModuleSignatureStorage, WasmTable, WasmTag, WireBytesRef,
    address_type,
};
use crate::src::wasm::wasm_opcodes::{WasmOpcode, kExprEnd, kExprI32Const, kExprRefFunc, kExprRefNull};
use crate::src::wasm::wasm_result::{Result_, WasmError};
use crate::src::wasm::wasm_subtyping::{IsSubtypeOf_ValueType_ValueType_WasmModule_ptr, ValidSubtypeDefinition};
use crate::src::wasm::well_known_imports::WellKnownImportsList;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[inline]
pub unsafe fn ExternalKindName(kind: ImportExportKindCode) -> *const i8 {
    match kind {
        kExternalFunction => return c"function".as_ptr(),
        kExternalTable => return c"table".as_ptr(),
        kExternalMemory => return c"memory".as_ptr(),
        kExternalGlobal => return c"global".as_ptr(),
        kExternalTag => return c"tag".as_ptr(),
        kExternalExactFunction => return c"exact function".as_ptr(),
        _ => {}
    }
    c"unknown".as_ptr()
}

#[inline]
pub unsafe fn validate_utf8(decoder: *mut Decoder, string: WireBytesRef) -> bool {
    // All callers call `consume_string()` first, which checks the length.
    Utf8::ValidateEncoding(
        Decoder::start(decoder).offset(Decoder::GetBufferRelativeOffset(decoder, string.offset()) as isize),
        string.length() as usize,
    )
}

/// Reads a length-prefixed string, checking that it is within bounds. Returns
/// the offset of the string, and the length as an out parameter.
#[inline]
pub unsafe fn consume_string_ITracer_ptr(
    decoder: *mut Decoder,
    grammar: Utf8Variant,
    name: *const i8,
    tracer: *mut ITracer,
) -> WireBytesRef {
    if !tracer.is_null() {
        ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, name);
        ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, c" ".as_ptr());
    }
    let length_start = Decoder::pc(decoder);
    let length = Decoder::consume_u32v_ITracer_ptr(decoder, c"length".as_ptr(), tracer);
    if !tracer.is_null() {
        ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, c": ".as_ptr());
        ((**(tracer as *const *const ITracer_vtable)).Description_3)(tracer, length);
        ((**(tracer as *const *const ITracer_vtable)).NextLine)(tracer);
    }
    if length as usize > kV8MaxWasmStringLength {
        Decoder::errorf_u32_usize_u8_ptr(
            decoder,
            length_start,
            c"Invalid string length %d, must be less than %d\n".as_ptr(),
            length,
            kV8MaxWasmStringLength,
        );
    }
    let offset = Decoder::pc_offset(decoder);
    let string_start = Decoder::pc(decoder);
    // Consume bytes before validation to guarantee that the string is not oob.
    if length > 0 {
        if !tracer.is_null() {
            ((**(tracer as *const *const ITracer_vtable)).Bytes)(tracer, Decoder::pc(decoder), length);
            ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, name);
            ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, c": ".as_ptr());
            ((**(tracer as *const *const ITracer_vtable)).Description_2)(
                tracer,
                Decoder::pc(decoder) as *const i8,
                length as usize,
            );
            ((**(tracer as *const *const ITracer_vtable)).NextLine)(tracer);
        }
        Decoder::consume_bytes(decoder, length, name);
        if Decoder::ok(decoder) {
            match grammar {
                utf8_variant::kLossyUtf8 => {}
                utf8_variant::kUtf8 => {
                    if !Utf8::ValidateEncoding(string_start, length as usize) {
                        Decoder::errorf_const_i8_ptr_u8_ptr(
                            decoder,
                            string_start,
                            c"%s: no valid UTF-8 string".as_ptr(),
                            name,
                        );
                    }
                }
                utf8_variant::kWtf8 => {
                    if !Wtf8::ValidateEncoding(string_start, length as usize) {
                        Decoder::errorf_const_i8_ptr_u8_ptr(
                            decoder,
                            string_start,
                            c"%s: no valid WTF-8 string".as_ptr(),
                            name,
                        );
                    }
                }
                utf8_variant::kUtf8NoTrap => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
    }
    WireBytesRef::new_u32(offset, if Decoder::failed(decoder) { 0 } else { length })
}

#[inline]
pub unsafe fn consume_string(decoder: *mut Decoder, grammar: Utf8Variant, name: *const i8) -> WireBytesRef {
    consume_string_ITracer_ptr(decoder, grammar, name, *ITracer_NoTrace.p())
}

#[inline]
pub unsafe fn consume_utf8_string(decoder: *mut Decoder, name: *const i8, tracer: *mut ITracer) -> WireBytesRef {
    consume_string_ITracer_ptr(decoder, utf8_variant::kUtf8, name, tracer)
}

#[inline]
pub unsafe fn IdentifyUnknownSectionInternal(decoder: *mut Decoder, tracer: *mut ITracer) -> SectionCode {
    let string = consume_utf8_string(decoder, c"section name".as_ptr(), tracer);
    if Decoder::failed(decoder) {
        return kUnknownSectionCode;
    }
    let section_name_start =
        Decoder::start(decoder).offset(Decoder::GetBufferRelativeOffset(decoder, string.offset()) as isize);
    if FlagValues::trace_wasm_decoder.to_bool() {
        PrintF(
            c"  +%d  section name        : \"%.*s\"\n".as_ptr(),
            rt::va!(
                rt::ptr_diff(section_name_start, Decoder::start(decoder)) as i32,
                if string.length() < 20 { string.length() } else { 20u32 },
                section_name_start
            ),
        );
    }
    let name_vec =
        basic_string_view::<i8, char_traits_i8>::new_T(section_name_start as *const i8, string.length() as usize);
    for special_section in rt::each_in(IdentifyUnknownSectionInternal_kSpecialSections.p()) {
        if op_eq_i8_char_traits_i8_1(name_vec, (*special_section).first) {
            return (*special_section).second;
        }
    }
    kUnknownSectionCode
}

pub static IdentifyUnknownSectionInternal_kSpecialSections: rt::Const<[pair_string_view_SectionCode; 10]> =
    rt::Const::new([
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kNameString.p() as *const i8,
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            second: kNameSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kSourceMappingURLString.p() as *const i8,
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            second: kSourceMappingURLSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kInstTraceString.p() as *const i8,
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            second: kInstTraceSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kBranchHintsString.p() as *const i8,
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            second: kBranchHintsSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kCompilationPriorityString.p() as *const i8,
                __size_: 34,
                _of: std::marker::PhantomData,
            },
            second: kCompilationPrioritySectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kInstructionFrequenciesString.p() as *const i8,
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            second: kInstFrequenciesSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kCallTargetsString.p() as *const i8,
                __size_: 26,
                _of: std::marker::PhantomData,
            },
            second: kCallTargetsSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kDebugInfoString.p() as *const i8,
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            second: kDebugInfoSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kExternalDebugInfoString.p() as *const i8,
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            second: kExternalDebugInfoSectionCode,
        },
        pair_string_view_SectionCode {
            first: basic_string_view::<i8, char_traits_i8> {
                __data_: kBuildIdString.p() as *const i8,
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            second: kBuildIdSectionCode,
        },
    ]);

/// An iterator over the sections in a wasm binary module.
/// Automatically skips all unknown sections.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSectionIterator {
    pub decoder_: *mut Decoder,
    pub tracer_: *mut ITracer,
    pub section_code_: SectionCode,
    pub section_start_: *const u8,
    pub payload_start_: *const u8,
    pub section_end_: *const u8,
}

impl WasmSectionIterator {
    #[inline]
    pub unsafe fn new(decoder: *mut Decoder, tracer: *mut ITracer) -> Self {
        let mut this = Self {
            decoder_: decoder,
            tracer_: tracer,
            section_code_: kUnknownSectionCode,
            section_start_: Decoder::pc(decoder),
            payload_start_: std::ptr::null::<u8>(),
            section_end_: Decoder::pc(decoder),
        };
        Self::next(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn more(this: *const Self) -> bool { Decoder::ok((*this).decoder_) && Decoder::more((*this).decoder_) }

    #[inline]
    pub unsafe fn section_code(this: *const Self) -> SectionCode { (*this).section_code_ }

    #[inline]
    pub unsafe fn section_start(this: *const Self) -> *const u8 { (*this).section_start_ }

    #[inline]
    pub unsafe fn section_length(this: *const Self) -> u32 {
        rt::ptr_diff((*this).section_end_, (*this).section_start_) as u32
    }

    #[inline]
    pub unsafe fn payload(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize((*this).payload_start_, Self::payload_length(this) as usize)
    }

    #[inline]
    pub unsafe fn payload_length(this: *const Self) -> u32 {
        rt::ptr_diff((*this).section_end_, (*this).payload_start_) as u32
    }

    /// Advances to the next section, checking that decoding the current section
    /// stopped at {section_end_}.
    #[inline]
    pub unsafe fn advance(this: *mut Self, move_to_section_end: bool) {
        if move_to_section_end && Decoder::pc((*this).decoder_) < (*this).section_end_ {
            Decoder::consume_bytes(
                (*this).decoder_,
                rt::ptr_diff((*this).section_end_, Decoder::pc((*this).decoder_)) as u32,
                c"skip".as_ptr(),
            );
        }
        if Decoder::pc((*this).decoder_) != (*this).section_end_ {
            let msg: *const i8 = if Decoder::pc((*this).decoder_) < (*this).section_end_ {
                c"shorter".as_ptr()
            } else {
                c"longer".as_ptr()
            };
            Decoder::errorf_const_i8_ptr_u32_usize_u8_ptr(
                (*this).decoder_,
                Decoder::pc((*this).decoder_),
                c"section was %s than expected size (%u bytes expected, %zu decoded)".as_ptr(),
                msg,
                Self::section_length(this),
                rt::ptr_diff(Decoder::pc((*this).decoder_), (*this).section_start_) as usize,
            );
        }
        Self::next(this);
    }

    /// Reads the section code/name at the current position and sets up
    /// the embedder fields.
    #[inline]
    pub unsafe fn next(this: *mut Self) {
        if !Decoder::more((*this).decoder_) {
            (*this).section_code_ = kUnknownSectionCode;
            return;
        }
        (*this).section_start_ = Decoder::pc((*this).decoder_);
        // Empty line before next section.
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        let mut section_code =
            Decoder::consume_u8_ITracer_ptr((*this).decoder_, c"section kind".as_ptr(), (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                SectionName(section_code as SectionCode),
            );
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        // Read and check the section size.
        let section_length =
            Decoder::consume_u32v_ITracer_ptr((*this).decoder_, c"section length".as_ptr(), (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, section_length);
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        (*this).payload_start_ = Decoder::pc((*this).decoder_);
        (*this).section_end_ = (*this).payload_start_.offset(section_length as isize);
        if section_length > Decoder::available_bytes((*this).decoder_) {
            Decoder::errorf_u8_const_i8_ptr_u32_u32_u8_ptr(
                (*this).decoder_,
                (*this).section_start_,
                c"section (code %u, \"%s\") extends past end of the module (length %u, remaining bytes %u)".as_ptr(),
                section_code,
                SectionName(section_code as SectionCode),
                section_length,
                Decoder::available_bytes((*this).decoder_),
            );
            (*this).section_end_ = (*this).payload_start_;
        }
        if section_code as i32 == kUnknownSectionCode as i32 {
            // Check for known custom sections.
            // To identify the unknown section we set the end of the decoder bytes to
            // the end of the custom section, so that we do not read the section name
            // beyond the end of the section.
            let module_end = Decoder::end((*this).decoder_);
            Decoder::set_end((*this).decoder_, (*this).section_end_);
            section_code = IdentifyUnknownSectionInternal((*this).decoder_, (*this).tracer_) as u8;
            if Decoder::ok((*this).decoder_) {
                Decoder::set_end((*this).decoder_, module_end);
            }
            // As a side effect, the above function will forward the decoder to after
            // the identifier string.
            (*this).payload_start_ = Decoder::pc((*this).decoder_);
        } else if !IsValidSectionCode(section_code) {
            Decoder::errorf_u8_ptr_i8_ptr_T_330(
                (*this).decoder_,
                Decoder::pc((*this).decoder_),
                c"unknown section code #0x%02x".as_ptr(),
                section_code,
            );
        }
        (*this).section_code_ =
            if Decoder::failed((*this).decoder_) { kUnknownSectionCode } else { section_code as SectionCode };
        if (*this).section_code_ == kUnknownSectionCode && (*this).section_end_ > Decoder::pc((*this).decoder_) {
            // Skip to the end of the unknown section.
            let remaining = rt::ptr_diff((*this).section_end_, Decoder::pc((*this).decoder_)) as u32;
            Decoder::consume_bytes_ITracer_ptr(
                (*this).decoder_,
                remaining,
                c"section payload".as_ptr(),
                (*this).tracer_,
            );
        }
    }
}

#[inline]
pub unsafe fn DumpModule(module_bytes: base_Vector_d161b<u8>, ok: bool) {
    rt::local!(path, basic_string<i8>);
    <basic_string<i8>>::ctor(path);
    let _path = rt::guard(path);
    if !(*v8_flags.p()).dump_wasm_module_path.to_i8_ptr().is_null() {
        <basic_string<i8>>::op_assign_i8_ptr(path, (*v8_flags.p()).dump_wasm_module_path.to_i8_ptr());
        if <basic_string<i8>>::__Cr_size_const_a6eef(path) != 0
            && !OS::isDirectorySeparator(*<basic_string<i8>>::__Cr_op_index_usize_7901d(
                path,
                <basic_string<i8>>::__Cr_size_const_a6eef(path).wrapping_sub(1),
            ))
        {
            <basic_string<i8>>::op_add_assign(path, OS::DirectorySeparator());
        }
    }
    // File are named `<hash>.{ok,failed}.wasm`.
    // Limit the hash to 8 characters (32 bits).
    let hash = GetWireBytesHash(module_bytes) as u32;
    rt::local!(buf, __Cr_array_b7f31<i8, 32>);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<32>(buf),
        c"%08x.%s.wasm".as_ptr(),
        rt::va!(hash, if ok { c"ok".as_ptr() } else { c"failed".as_ptr() }),
    );
    <basic_string<i8>>::op_add_assign_i8_ptr(path, __Cr_array_b7f31::<i8, 32>::data(buf));
    let mut rv: usize = 0;
    let file = OS::FOpen(<basic_string<i8>>::__Cr_c_str_const_e0295(path), c"wb".as_ptr());
    if !file.is_null() {
        rv = fwrite(module_bytes.begin() as *const rt::c_void, module_bytes.size(), 1, file);
        Fclose(file);
    }
    if rv != 1 {
        rt::local!(os, OFStream);
        OFStream::ctor(os, *stderr.p());
        let _os = rt::guard(os);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Error while dumping wasm file to ".as_ptr()),
                path,
            ),
            Some(endl_i8_char_traits_i8),
        );
    }
}

/// The main logic for decoding the bytes of a module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl {
    pub base: Decoder,
    pub enabled_features_: WasmEnabledFeatures,
    pub detected_features_: *mut WasmDetectedFeatures,
    pub module_: shared_ptr<WasmModule>,
    pub module_start_: *const u8,
    pub module_end_: *const u8,
    pub tracer_: *mut ITracer,
    /// The type section is the first section in a module.
    pub next_ordered_section_: u8,
    pub seen_unordered_sections_: u32,
    pub allocator_: AccountingAllocator,
    /// We pass this {Zone} to the temporary {WasmFullDecoder} we allocate during
    /// each call to {consume_init_expr}, and reset it after each such call. This
    /// has been found to improve performance a bit over allocating a new {Zone}
    /// each time.
    pub init_expr_zone_: Zone,
    /// Instruction traces are decoded in DecodeInstTraceSection as a 3-tuple
    /// of the function index, function offset, and mark_id. In DecodeCodeSection,
    /// after the functions have been decoded this is translated to pairs of module
    /// offsets and mark ids.
    pub inst_traces_: vector_tuple_u32_u32_u32,
}
// We store next_ordered_section_ as uint8_t instead of SectionCode so that
// we can increment it. This static_assert should make sure that SectionCode
// does not get bigger than uint8_t accidentally.
const _: () = assert!(size_of::<u8>() == size_of::<SectionCode>(), "type mismatch");
const _: () = assert!(kBitsPerByte as usize * size_of::<u32>() > kLastKnownModuleSection as usize, "not enough bits");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl_vtable {
    pub destroy: unsafe fn(*mut ModuleDecoderImpl),
    pub delete: unsafe fn(*mut ModuleDecoderImpl),
    pub onFirstError: unsafe fn(*mut ModuleDecoderImpl),
}

impl rt::Destroy for ModuleDecoderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleDecoderImpl) { ModuleDecoderImpl::dtor(this) }
}

pub static ModuleDecoderImpl_VTABLE: rt::Const<(rt::VTable<ModuleDecoderImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleDecoderImpl_vtable {
            destroy: ModuleDecoderImpl::dtor,
            delete: |p0| unsafe {
                ModuleDecoderImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: ModuleDecoderImpl::onFirstError,
        },
    },));

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ModuleDecoderImpl_VTABLE.0.0.slots as *const rt::Table;
        vector_tuple_u32_u32_u32::__Cr_dtor_6810b(&raw mut (*this).inst_traces_);
        Zone::dtor(&raw mut (*this).init_expr_zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        <shared_ptr<WasmModule>>::dtor(&raw mut (*this).module_);
        Decoder::dtor(this as *mut Decoder);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        wire_bytes: base_Vector_d161b<u8>,
        detected_features: *mut WasmDetectedFeatures,
        tracer: *mut ITracer,
    ) {
        Decoder::ctor(this as *mut Decoder, wire_bytes, 0);
        (*this).base.vptr = &raw const ModuleDecoderImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).enabled_features_ = enabled_features;
        (*this).detected_features_ = detected_features;
        (*this).module_ = make_shared_WasmModule_0();
        (*this).module_start_ = wire_bytes.begin();
        (*this).module_end_ = wire_bytes.end();
        (*this).tracer_ = tracer;
        (*this).next_ordered_section_ = kFirstSectionInModule as u8;
        (*this).seen_unordered_sections_ = 0;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).init_expr_zone_, &raw mut (*this).allocator_, c"constant expr. zone".as_ptr());
        (*this).inst_traces_ = vector_tuple_u32_u32_u32::new();
    }

    #[inline]
    pub unsafe fn onFirstError(this: *mut Self) {
        (*this).base.pc_ = (*this).base.end_; // On error, terminate section decoding loop.
    }

    #[inline]
    pub unsafe fn DecodeModuleHeader(this: *mut Self, bytes: base_Vector_d161b<u8>) {
        if Decoder::failed(this as *const Decoder) {
            return;
        }
        Decoder::Reset(this as *mut Decoder, bytes, 0);
        let mut pos = (*this).base.pc_;
        let magic_word = Decoder::consume_u32(this as *mut Decoder, c"wasm magic".as_ptr(), (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        if magic_word != kWasmMagic {
            Decoder::errorf_u32_u32_u32_u32_u32_u32_u32_u32_u8_ptr(
                this as *mut Decoder,
                pos,
                c"expected magic word %02x %02x %02x %02x, found %02x %02x %02x %02x".as_ptr(),
                kWasmMagic & 0xFF,
                (kWasmMagic >> 8) & 0xFF,
                (kWasmMagic >> 16) & 0xFF,
                (kWasmMagic >> 24) & 0xFF,
                magic_word & 0xFF,
                (magic_word >> 8) & 0xFF,
                (magic_word >> 16) & 0xFF,
                (magic_word >> 24) & 0xFF,
            );
        }
        pos = (*this).base.pc_;
        let magic_version = Decoder::consume_u32(this as *mut Decoder, c"wasm version".as_ptr(), (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        if magic_version != kWasmVersion {
            Decoder::errorf_u32_u32_u32_u32_u32_u32_u32_u32_u8_ptr(
                this as *mut Decoder,
                pos,
                c"expected version %02x %02x %02x %02x, found %02x %02x %02x %02x".as_ptr(),
                kWasmVersion & 0xFF,
                (kWasmVersion >> 8) & 0xFF,
                (kWasmVersion >> 16) & 0xFF,
                (kWasmVersion >> 24) & 0xFF,
                magic_version & 0xFF,
                (magic_version >> 8) & 0xFF,
                (magic_version >> 16) & 0xFF,
                (magic_version >> 24) & 0xFF,
            );
        }
    }

    #[inline]
    pub unsafe fn CheckSectionOrder(this: *mut Self, section_code: SectionCode) -> bool {
        // Check the order of ordered sections.
        if section_code >= kFirstSectionInModule && section_code < kFirstUnorderedSection {
            if (section_code as i32) < (*this).next_ordered_section_ as i32 {
                Decoder::errorf_const_i8_ptr_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"unexpected section <%s>".as_ptr(),
                    SectionName(section_code),
                );
                return false;
            }
            (*this).next_ordered_section_ = (section_code as u8).wrapping_add(1);
            return true;
        }
        // Ignore ordering problems in unknown / custom sections. Even allow them to
        // appear multiple times. As optional sections we use them on a "best
        // effort" basis.
        if section_code == kUnknownSectionCode {
            return true;
        }
        if section_code > kLastKnownModuleSection {
            return true;
        }
        // The rest is standardized unordered sections; they are checked more
        // thoroughly..
        // Check that unordered sections don't appear multiple times.
        if Self::has_seen_unordered_section(this, section_code) {
            Decoder::errorf_const_i8_ptr_u8_ptr(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"Multiple %s sections not allowed".as_ptr(),
                SectionName(section_code),
            );
            return false;
        }
        Self::set_seen_unordered_section(this, section_code);
        // Define a helper to ensure that sections <= {before} appear before the
        // current unordered section, and everything >= {after} appears after it.
        let check_order = ModuleDecoderImpl_CheckSectionOrder_Lambda { this_: this, section_code };
        // Now check the ordering constraints of specific unordered sections.
        match section_code {
            kDataCountSectionCode => ModuleDecoderImpl_CheckSectionOrder_Lambda::call(
                &raw const check_order,
                kElementSectionCode,
                kCodeSectionCode,
            ),
            kTagSectionCode => ModuleDecoderImpl_CheckSectionOrder_Lambda::call(
                &raw const check_order,
                kMemorySectionCode,
                kGlobalSectionCode,
            ),
            kStringRefSectionCode => {
                // TODO(12868): If there's a tag section, assert that we're after the
                // tag section.
                ModuleDecoderImpl_CheckSectionOrder_Lambda::call(
                    &raw const check_order,
                    kMemorySectionCode,
                    kGlobalSectionCode,
                )
            }
            _ => true,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl_CheckSectionOrder_Lambda {
    pub this_: *mut ModuleDecoderImpl,
    pub section_code: SectionCode,
}

impl ModuleDecoderImpl_CheckSectionOrder_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, before: SectionCode, after: SectionCode) -> bool {
        if (*(*this).this_).next_ordered_section_ as i32 > after as i32 {
            Decoder::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                (*this).this_ as *mut Decoder,
                Decoder::pc((*this).this_ as *const Decoder),
                c"The %s section must appear before the %s section".as_ptr(),
                SectionName((*this).section_code),
                SectionName(after),
            );
            return false;
        }
        if (*(*this).this_).next_ordered_section_ as i32 <= before as i32 {
            (*(*this).this_).next_ordered_section_ = (before as u8).wrapping_add(1);
        }
        true
    }
}

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn DecodeSection(this: *mut Self, section_code: SectionCode, bytes: base_Vector_d161b<u8>, offset: u32) {
        if Decoder::failed(this as *const Decoder) {
            return;
        }
        Decoder::Reset(this as *mut Decoder, bytes, offset);
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"Section: %s\n".as_ptr(), rt::va!(SectionName(section_code)));
        }
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"Decode Section %p - %p\n".as_ptr(), rt::va!(bytes.begin(), bytes.end()));
        }
        if !Self::CheckSectionOrder(this, section_code) {
            return;
        }
        match section_code {
            kUnknownSectionCode => {}
            kTypeSectionCode => {
                Self::DecodeTypeSection(this);
            }
            kImportSectionCode => {
                Self::DecodeImportSection(this);
            }
            kFunctionSectionCode => {
                Self::DecodeFunctionSection(this);
            }
            kTableSectionCode => {
                Self::DecodeTableSection(this);
            }
            kMemorySectionCode => {
                Self::DecodeMemorySection(this);
            }
            kGlobalSectionCode => {
                Self::DecodeGlobalSection(this);
            }
            kExportSectionCode => {
                Self::DecodeExportSection(this);
            }
            kStartSectionCode => {
                Self::DecodeStartSection(this);
            }
            kCodeSectionCode => {
                Self::DecodeCodeSection(this);
            }
            kElementSectionCode => {
                Self::DecodeElementSection(this);
            }
            kDataSectionCode => {
                Self::DecodeDataSection(this);
            }
            kNameSectionCode => {
                Self::DecodeNameSection(this);
            }
            kSourceMappingURLSectionCode => {
                Self::DecodeSourceMappingURLSection(this);
            }
            kDebugInfoSectionCode => {
                *__Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index(
                    &raw mut (*(*this).module_.op_arrow()).debug_symbols,
                    WasmDebugSymbols::EmbeddedDWARF as usize,
                ) = WasmDebugSymbols { type_: WasmDebugSymbols::EmbeddedDWARF, external_url: WireBytesRef::new() };
                Decoder::consume_bytes(
                    this as *mut Decoder,
                    rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
                    c".debug_info".as_ptr(),
                );
            }
            kExternalDebugInfoSectionCode => {
                Self::DecodeExternalDebugInfoSection(this);
            }
            kBuildIdSectionCode => {
                Self::DecodeBuildIdSection(this);
            }
            kInstTraceSectionCode => {
                if (*this).enabled_features_.has_instruction_tracing() {
                    Self::DecodeInstTraceSection(this);
                } else {
                    // Ignore this section when feature is disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            kBranchHintsSectionCode => {
                Self::DecodeBranchHintsSection(this);
            }
            kCompilationPrioritySectionCode => {
                if (*this).enabled_features_.has_compilation_hints() {
                    Self::DecodeCompilationPrioritySection(this);
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            kInstFrequenciesSectionCode => {
                if (*this).enabled_features_.has_compilation_hints() {
                    Self::DecodeInstructionFrequenciesSection(this);
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            kCallTargetsSectionCode => {
                if (*this).enabled_features_.has_compilation_hints() {
                    Self::DecodeCallTargetsSection(this);
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            kDataCountSectionCode => {
                Self::DecodeDataCountSection(this);
            }
            kTagSectionCode => {
                Self::DecodeTagSection(this);
            }
            kStringRefSectionCode => {
                if (*this).enabled_features_.has_stringref() {
                    Self::DecodeStringRefSection(this);
                } else {
                    Decoder::errorf_const_i8_ptr_u8_ptr(
                        this as *mut Decoder,
                        Decoder::pc(this as *const Decoder),
                        c"unexpected section <%s> (enable with --wasm-stringref)".as_ptr(),
                        SectionName(section_code),
                    );
                }
            }
            _ => {
                Decoder::errorf_const_i8_ptr_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"unexpected section <%s>".as_ptr(),
                    SectionName(section_code),
                );
                return;
            }
        }
        if Decoder::pc(this as *const Decoder) != bytes.end() {
            let msg: *const i8 = if Decoder::pc(this as *const Decoder) < bytes.end() {
                c"shorter".as_ptr()
            } else {
                c"longer".as_ptr()
            };
            Decoder::errorf_const_i8_ptr_usize_usize_u8_ptr(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"section was %s than expected size (%zu bytes expected, %zu decoded)".as_ptr(),
                msg,
                bytes.size(),
                rt::ptr_diff(Decoder::pc(this as *const Decoder), bytes.begin()) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn TypeKindName(kind: u8) -> *const i8 {
        match kind {
            // clang-format off
            kWasmFunctionTypeCode => c"func".as_ptr(),
            kWasmStructTypeCode => c"struct".as_ptr(),
            kWasmArrayTypeCode => c"array".as_ptr(),
            kWasmContTypeCode => c"cont".as_ptr(),
            _ => c"unknown".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn consume_base_type_definition(
        this: *mut Self,
        is_descriptor: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> TypeDefinition {
        let is_final = true;
        let kind = Decoder::consume_u8_ITracer_ptr(this as *mut Decoder, c" kind".as_ptr(), (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                Self::TypeKindName(kind),
            );
        }
        match kind {
            kWasmFunctionTypeCode => {
                let sig = Self::consume_sig(this);
                if sig.is_null() {
                    rt::check!(!Decoder::ok(this as *const Decoder), V8_Fatal, c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::new_FunctionSig_ptr(sig, kNoSuperType, is_final, is_shared)
            }
            kWasmStructTypeCode => {
                (*(*this).module_.op_arrow()).is_wasm_gc = true;
                let type_ = Self::consume_struct(this, is_descriptor, is_shared);
                if type_.is_null() {
                    rt::check!(!Decoder::ok(this as *const Decoder), V8_Fatal, c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::new_StructType_ptr(type_, kNoSuperType, is_final, is_shared)
            }
            kWasmArrayTypeCode => {
                (*(*this).module_.op_arrow()).is_wasm_gc = true;
                let type_ = Self::consume_array(this, is_shared);
                if type_.is_null() {
                    rt::check!(!Decoder::ok(this as *const Decoder), V8_Fatal, c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::new_ArrayType_ptr(type_, kNoSuperType, is_final, is_shared)
            }
            kWasmContTypeCode => {
                if !(*this).enabled_features_.has_wasmfx() {
                    Decoder::error_u8_ptr(
                        this as *mut Decoder,
                        Decoder::pc(this as *const Decoder).sub(1),
                        c"core stack switching not enabled (enable with --wasm-wasmfx)".as_ptr(),
                    );
                    return TypeDefinition::new();
                }
                // TODO(clemensb): Clarify whether cont types take a heaptype (s33) or a
                // typeidx (u32v); see
                // https://github.com/WebAssembly/stack-switching/issues/157.
                let pos = Decoder::pc(this as *const Decoder);
                let hp = Self::consume_heap_type(this);
                if !hp.base.has_index() || hp.base.is_exact() {
                    Decoder::error_u8_ptr(
                        this as *mut Decoder,
                        pos,
                        c"cont type must refer to a signature index".as_ptr(),
                    );
                    return TypeDefinition::new();
                }
                let type_ = WasmModuleSignatureStorage::New(
                    &raw mut (*(*this).module_.op_arrow()).signature_storage,
                    &mut hp.ref_index(),
                );
                TypeDefinition::new_ContType_ptr(type_, kNoSuperType, is_final, is_shared)
            }
            _ => {
                if !(*this).tracer_.is_null() {
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
                }
                Decoder::errorf_u8_ptr_i8_ptr_T_330(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"unknown type form: %d".as_ptr(),
                    kind,
                );
                TypeDefinition::new()
            }
        }
    }

    #[inline]
    pub unsafe fn consume_described_type(
        this: *mut Self,
        is_descriptor: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> TypeDefinition {
        let kind = Decoder::read_u8_FullValidationTag(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == kWasmDescriptorCode {
            if !(*this).enabled_features_.has_custom_descriptors() {
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"descriptor types need --wasm-custom-descriptors".as_ptr(),
                );
                return TypeDefinition::new();
            }
            WasmDetectedFeatures::add_custom_descriptors((*this).detected_features_);
            Decoder::consume_bytes_ITracer_ptr(this as *mut Decoder, 1, rt::EMPTY.as_ptr(), (*this).tracer_);
            let pos = Decoder::pc(this as *const Decoder);
            let descriptor =
                Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c" descriptor".as_ptr(), (*this).tracer_);
            if descriptor as usize >= vector_TypeDefinition::size(&raw const (*(*this).module_.op_arrow()).types) {
                Decoder::errorf_u32_u8_ptr(
                    this as *mut Decoder,
                    pos,
                    c"descriptor type index %u is out of bounds".as_ptr(),
                    descriptor,
                );
                return TypeDefinition::new();
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, descriptor);
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            let mut type_ = Self::consume_base_type_definition(this, is_descriptor, is_shared);
            if type_.kind != TypeDefinition::kStruct {
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    pos.sub(1),
                    c"'descriptor' may only be used with structs".as_ptr(),
                );
                return TypeDefinition::new();
            }
            type_.descriptor = ModuleTypeIndex { base: TypeIndex { index: descriptor } };
            type_
        } else {
            Self::consume_base_type_definition(this, is_descriptor, is_shared)
        }
    }

    #[inline]
    pub unsafe fn consume_describing_type(
        this: *mut Self,
        current_type_index: usize,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> TypeDefinition {
        let kind = Decoder::read_u8_FullValidationTag(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == kWasmDescribesCode {
            if !(*this).enabled_features_.has_custom_descriptors() {
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"descriptor types need --wasm-custom-descriptors".as_ptr(),
                );
                return TypeDefinition::new();
            }
            WasmDetectedFeatures::add_custom_descriptors((*this).detected_features_);
            Decoder::consume_bytes_ITracer_ptr(this as *mut Decoder, 1, rt::EMPTY.as_ptr(), (*this).tracer_);
            let pos = Decoder::pc(this as *const Decoder);
            let describes =
                Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c" describes".as_ptr(), (*this).tracer_);
            if describes as usize >= current_type_index {
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    pos,
                    c"types can only describe previously-declared types".as_ptr(),
                );
                return TypeDefinition::new();
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, describes);
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            let mut type_ = Self::consume_described_type(this, true, is_shared);
            if type_.kind != TypeDefinition::kStruct {
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    pos.sub(1),
                    c"'describes' may only be used with structs".as_ptr(),
                );
                return TypeDefinition::new();
            }
            type_.describes = ModuleTypeIndex { base: TypeIndex { index: describes } };
            type_
        } else {
            Self::consume_described_type(this, false, is_shared)
        }
    }

    #[inline]
    pub unsafe fn consume_shared_type(this: *mut Self, current_type_index: usize) -> TypeDefinition {
        let kind = Decoder::read_u8_FullValidationTag(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == kSharedFlagCode {
            if !(*this).enabled_features_.has_shared() {
                Decoder::errorf_u8_ptr_i8_ptr_T_330(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"unknown type form: %d, enable with --wasm-shared".as_ptr(),
                    kind,
                );
                return TypeDefinition::new();
            }
            (*(*this).module_.op_arrow()).has_shared_part = true;
            Decoder::consume_bytes_ITracer_ptr(this as *mut Decoder, 1, c" shared".as_ptr(), (*this).tracer_);
            let type_ = Self::consume_describing_type(
                this,
                current_type_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
            );
            if type_.kind == TypeDefinition::kFunction || type_.kind == TypeDefinition::kCont {
                // TODO(42204563): Support shared functions/continuations.
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"shared functions/continuations are not supported yet".as_ptr(),
                );
                return TypeDefinition::new();
            }
            type_
        } else {
            Self::consume_describing_type(
                this,
                current_type_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            )
        }
    }

    /// {current_type_index} is the index of the type that's being decoded.
    /// Any supertype must have a lower index.
    #[inline]
    pub unsafe fn consume_subtype_definition(this: *mut Self, current_type_index: usize) -> TypeDefinition {
        let kind = Decoder::read_u8_FullValidationTag(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == kWasmSubtypeCode || kind == kWasmSubtypeFinalCode {
            (*(*this).module_.op_arrow()).is_wasm_gc = true;
            let is_final = kind == kWasmSubtypeFinalCode;
            Decoder::consume_bytes_ITracer_ptr(
                this as *mut Decoder,
                1,
                if is_final { c" subtype final, ".as_ptr() } else { c" subtype extensible, ".as_ptr() },
                (*this).tracer_,
            );
            let kMaximumSupertypes: u32 = 1;
            let supertype_count = Self::consume_count(this, c"supertype count".as_ptr(), kMaximumSupertypes as usize);
            let mut supertype = kNoSuperType.base.index;
            if supertype_count == 1 {
                supertype =
                    Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"supertype".as_ptr(), (*this).tracer_);
                if supertype as usize >= current_type_index {
                    Decoder::errorf_usize_u32(
                        this as *mut Decoder,
                        c"type %u: invalid supertype %u".as_ptr(),
                        current_type_index,
                        supertype,
                    );
                    return TypeDefinition::new();
                }
                if !(*this).tracer_.is_null() {
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, supertype);
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
                }
            }
            let mut type_ = Self::consume_shared_type(this, current_type_index);
            type_.supertype = ModuleTypeIndex { base: TypeIndex { index: supertype } };
            type_.is_final = is_final;
            type_
        } else {
            Self::consume_shared_type(this, current_type_index)
        }
    }

    #[inline]
    pub unsafe fn DecodeTypeSection(this: *mut Self) {
        let type_canon = GetTypeCanonicalizer();
        let types_count = Self::consume_count(this, c"types count".as_ptr(), kV8MaxWasmTypes);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < types_count {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeType[%d] module+%d\n".as_ptr(),
                    rt::va!(i, rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
                );
            }
            let kind = Decoder::read_u8_FullValidationTag(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"type kind".as_ptr(),
            );
            let initial_size = vector_TypeDefinition::size(&raw const (*(*this).module_.op_arrow()).types);
            let mut group_size: u32 = 1;
            if kind == kWasmRecursiveTypeGroupCode {
                (*(*this).module_.op_arrow()).is_wasm_gc = true;
                let rec_group_offset = Decoder::pc_offset(this as *const Decoder);
                Decoder::consume_bytes_ITracer_ptr(
                    this as *mut Decoder,
                    1,
                    c"rec. group definition".as_ptr(),
                    (*this).tracer_,
                );
                if !(*this).tracer_.is_null() {
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
                }
                group_size = Self::consume_count(this, c"recursive group size".as_ptr(), kV8MaxWasmTypes);
                if !(*this).tracer_.is_null() {
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).RecGroupOffset)(
                        (*this).tracer_,
                        rec_group_offset,
                        group_size,
                    );
                }
            }
            if initial_size.wrapping_add(group_size as usize) > kV8MaxWasmTypes {
                Decoder::errorf_usize_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"Type definition count exceeds maximum %zu".as_ptr(),
                    kV8MaxWasmTypes,
                );
                return;
            }
            // We need to resize types before decoding the type definitions in this
            // group, so that the correct type size is visible to type definitions.
            vector_TypeDefinition::__Cr_resize_usize_7daa4(
                &raw mut (*(*this).module_.op_arrow()).types,
                initial_size.wrapping_add(group_size as usize),
            );
            for j in 0..group_size {
                if !(*this).tracer_.is_null() {
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).TypeOffset)(
                        (*this).tracer_,
                        Decoder::pc_offset(this as *const Decoder),
                    );
                }
                let type_ = Self::consume_subtype_definition(this, initial_size.wrapping_add(j as usize));
                if Decoder::failed(this as *const Decoder) {
                    return;
                }
                *vector_TypeDefinition::op_index(
                    &raw mut (*(*this).module_.op_arrow()).types,
                    initial_size.wrapping_add(j as usize),
                ) = type_;
            }
            Self::FinalizeRecgroup(this, group_size, type_canon);
            if kind == kWasmRecursiveTypeGroupCode && !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c"end of rec. group".as_ptr(),
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FinalizeRecgroup(this: *mut Self, group_size: u32, type_canon: *mut TypeCanonicalizer) {
        // Now that we have decoded the entire recgroup, check its validity,
        // initialize additional data, and canonicalize it:
        // - check supertype validity
        // - propagate subtyping depths
        // - validate is_shared bits and set up RefTypeKind fields
        let module = (*this).module_.get();
        let end_index = vector_TypeDefinition::size(&raw const (*module).types) as u32;
        let start_index = end_index.wrapping_sub(group_size);
        let mut i = start_index;
        while Decoder::ok(this as *const Decoder) && i < end_index {
            let type_def = vector_TypeDefinition::op_index(&raw mut (*(*this).module_.op_arrow()).types, i as usize);
            let is_shared = (*type_def).is_shared;
            match (*type_def).kind {
                TypeDefinition::kFunction => {
                    let all = Signature::<ValueType>::all((*type_def).function_sig);
                    let count = all.size();
                    let storage = all.begin() as *mut ValueType;
                    let mut j: u32 = 0;
                    while (j as usize) < count {
                        Populate_ValueType_ptr(storage.offset(j as isize), module);
                        let type_ = *storage.offset(j as isize);
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
                            && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared())
                        {
                            let retcount = Signature::<ValueType>::return_count((*type_def).function_sig) as u32;
                            let param_or_return: *const i8 =
                                if j < retcount { c"return".as_ptr() } else { c"parameter".as_ptr() };
                            let index: u32 = if j < retcount { j } else { j.wrapping_sub(retcount) };
                            // {pc_} isn't very accurate, it's pointing at the end of the
                            // recgroup. So to ease debugging, we print the type's index.
                            {
                                rt::temp!(t_1, basic_string<i8>);
                                Decoder::errorf_u32_const_i8_ptr_604b(
                                    this as *mut Decoder,
                                    (*this).base.pc_,
                                    c"Type %u: shared signature must have shared %s types, actual type for %s %d is %s"
                                        .as_ptr(),
                                    i,
                                    param_or_return,
                                    param_or_return,
                                    index,
                                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                                        ValueTypeBase::name(t_1.p(), &raw const type_.base);
                                        t_1.live()
                                    }),
                                );
                            }
                            return;
                        }
                        j = j.wrapping_add(1);
                    }
                }
                TypeDefinition::kStruct => {
                    let count =
                        StructTypeBase::field_count(*(*type_def).struct_type() as *const StructTypeBase) as usize;
                    let storage =
                        StructType::fields(*(*type_def).struct_type()).base_begin_const_9c209() as *mut ValueType;
                    let mut j: u32 = 0;
                    while (j as usize) < count {
                        Populate_ValueType_ptr(storage.offset(j as isize), module);
                        let type_ = *storage.offset(j as isize);
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
                            && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared())
                        {
                            {
                                rt::temp!(t_2, basic_string<i8>);
                                Decoder::errorf_u32_u32_const_i8_ptr_u8_ptr(this as *mut Decoder, (*this).base.pc_, c"Type %u: shared struct must have shared field types, actual type for field %d is %s".as_ptr(), i, j, <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_2.p(), &raw const type_.base);
                                    t_2.live()
                                }));
                            }
                            return;
                        }
                        j = j.wrapping_add(1);
                    }
                    if (*type_def).descriptor.base.valid() {
                        let descriptor = WasmModule::type_(module, (*type_def).descriptor);
                        if (*descriptor).describes.base.index != i {
                            let d = (*type_def).descriptor.base.index;
                            Decoder::errorf_u32_u32_u32_u32_u8_ptr(
                                this as *mut Decoder,
                                (*this).base.pc_,
                                c"Type %u has descriptor %u but %u doesn't describe %u".as_ptr(),
                                i,
                                d,
                                d,
                                i,
                            );
                            return;
                        }
                        if !base_op_eq_T_T_b5b25::<SharedFlagTag>((*descriptor).is_shared, (*type_def).is_shared) {
                            Decoder::errorf_u32_u32_u8_ptr(
                                this as *mut Decoder,
                                (*this).base.pc_,
                                c"Type %u and its descriptor %u must have same sharedness".as_ptr(),
                                i,
                                (*type_def).descriptor.base.index,
                            );
                            return;
                        }
                        if (*descriptor).is_final != (*type_def).is_final {
                            Decoder::errorf_u32_u32_u8_ptr(
                                this as *mut Decoder,
                                (*this).base.pc_,
                                c"Type %u and its descriptor %u must have same finality".as_ptr(),
                                i,
                                (*type_def).descriptor.base.index,
                            );
                            return;
                        }
                    }
                    if (*type_def).describes.base.valid() {
                        if (*WasmModule::type_(module, (*type_def).describes)).descriptor.base.index != i {
                            let d = (*type_def).describes.base.index;
                            Decoder::errorf_u32_u32_u32_u32_u8_ptr(
                                this as *mut Decoder,
                                (*this).base.pc_,
                                c"Type %u describes %u but %u isn't a descriptor for %u".as_ptr(),
                                i,
                                d,
                                d,
                                i,
                            );
                            return;
                        }
                    }
                }
                TypeDefinition::kArray => {
                    Populate_ValueType_ptr(
                        ArrayType::element_type_writable_ptr(*(*type_def).array_type() as *mut ArrayType),
                        module,
                    );
                    let type_ = (**(*type_def).array_type()).element_type();
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
                        && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared())
                    {
                        {
                            rt::temp!(t_3, basic_string<i8>);
                            Decoder::errorf_u32_const_i8_ptr_u8_ptr(
                                this as *mut Decoder,
                                (*this).base.pc_,
                                c"Type %u: shared array must have shared element type, actual element type is %s"
                                    .as_ptr(),
                                i,
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_3.p(), &raw const type_.base);
                                    t_3.live()
                                }),
                            );
                        }
                        return;
                    }
                }
                TypeDefinition::kCont => {
                    let contfun_typeid = (**(*type_def).cont_type()).contfun_typeindex();
                    let contfun_type = *vector_TypeDefinition::op_index(
                        &raw mut (*(*this).module_.op_arrow()).types,
                        contfun_typeid.base.index as usize,
                    );
                    if contfun_type.kind != TypeDefinition::kFunction {
                        {
                            let mut t_5 = rt::room!(HeapType);
                            rt::temp!(t_4, basic_string<i8>);
                            Decoder::errorf_u32_const_i8_ptr_u8_ptr(
                                this as *mut Decoder,
                                (*this).base.pc_,
                                c"Type %u: cont type must refer to a signature index, actual type is %s".as_ptr(),
                                i,
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    HeapType::name(t_4.p(), {
                                        t_5 = WasmModule::heap_type((*this).module_.op_arrow(), contfun_typeid);
                                        &raw const t_5
                                    });
                                    t_4.live()
                                }),
                            );
                        }
                        return;
                    }
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
                        && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const contfun_type.is_shared)
                    {
                        {
                            let mut t_7 = rt::room!(HeapType);
                            rt::temp!(t_6, basic_string<i8>);
                            Decoder::errorf_const_i8_ptr_u8_ptr(
                                this as *mut Decoder,
                                (*this).base.pc_,
                                c"Type %u: shared cont type must refer to a shared signature, actual type is %s"
                                    .as_ptr(),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    HeapType::name(t_6.p(), {
                                        t_7 = WasmModule::heap_type((*this).module_.op_arrow(), contfun_typeid);
                                        &raw const t_7
                                    });
                                    t_6.live()
                                }),
                            );
                        }
                        return;
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
        vector_CanonicalTypeIndex::__Cr_resize_usize_c909f(
            &raw mut (*module).isorecursive_canonical_type_ids,
            end_index as usize,
        );
        TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(type_canon, module, group_size);
        let mut i = start_index;
        while Decoder::ok(this as *const Decoder) && i < end_index {
            'next: {
                let type_def =
                    vector_TypeDefinition::op_index(&raw mut (*(*this).module_.op_arrow()).types, i as usize);
                let explicit_super = (*type_def).supertype;
                if !explicit_super.base.valid() {
                    // No supertype.
                    break 'next;
                }
                let depth = ((*WasmModule::type_(module, explicit_super)).subtyping_depth as u32).wrapping_add(1);
                (*type_def).subtyping_depth = depth as u8;
                if depth > kV8MaxRttSubtypingDepth {
                    Decoder::errorf_u32(
                        this as *mut Decoder,
                        c"type %u: subtyping depth is greater than allowed".as_ptr(),
                        i,
                    );
                    return;
                }
                // This check is technically redundant; we include for the improved error
                // message.
                if (*WasmModule::type_(module, explicit_super)).is_final {
                    Decoder::errorf_u32_u32_i8_ptr_u32_u32_325(
                        this as *mut Decoder,
                        c"type %u extends final type %u".as_ptr(),
                        i,
                        explicit_super.base.index,
                    );
                    return;
                }
                if !ValidSubtypeDefinition(ModuleTypeIndex { base: TypeIndex { index: i } }, explicit_super, module) {
                    Decoder::errorf_u32_u32_i8_ptr_u32_u32_325(
                        this as *mut Decoder,
                        c"type %u has invalid explicit supertype %u".as_ptr(),
                        i,
                        explicit_super.base.index,
                    );
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn GetImportGroupCount(this: *mut Self, is_compact_encoding_by_type: bool) -> u32 {
        let count: u32 = if is_compact_encoding_by_type {
            Self::consume_count(this, c"count".as_ptr(), kV8MaxWasmImports)
        } else {
            1
        };
        if vector_WasmImport::size(&raw const (*(*this).module_.op_arrow()).import_table).wrapping_add(count as usize)
            > kV8MaxWasmImports
        {
            Decoder::errorf_usize_u8_ptr(
                this as *mut Decoder,
                (*this).base.pc_,
                c"Exceeding maximum number of imports (%u)".as_ptr(),
                kV8MaxWasmImports,
            );
            return 0;
        }
        // We don't know the cumulative size of import groups up front. Usually,
        // a std::vector's exponential growth behavior should do a good job;
        // in case of very large import groups we can help it with an explicit
        // reservation.
        let table = &raw mut (*(*this).module_.op_arrow()).import_table;
        if count as usize > vector_WasmImport::capacity(table) {
            vector_WasmImport::__Cr_reserve_usize_4df19(
                table,
                vector_WasmImport::capacity(table).wrapping_add(count as usize),
            );
        }
        count
    }

    #[inline]
    pub unsafe fn AddImport(
        this: *mut Self,
        module_name: WireBytesRef,
        field_name: WireBytesRef,
        kind: ImportExportKindCode,
        is_compact_encoding_by_type: bool,
    ) -> *mut WasmImport {
        if !(*this).tracer_.is_null() && is_compact_encoding_by_type {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).ImportOffset)(
                (*this).tracer_,
                Decoder::pc_offset(this as *const Decoder),
            );
        }
        let name: WireBytesRef = if is_compact_encoding_by_type {
            consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer_)
        } else {
            field_name
        };
        vector_WasmImport::__Cr_push_back_T_6da8b(
            &raw mut (*(*this).module_.op_arrow()).import_table,
            &mut WasmImport { module_name, field_name: name, kind, index: 0 },
        );
        vector_WasmImport::back(&raw mut (*(*this).module_.op_arrow()).import_table)
    }

    #[inline]
    pub unsafe fn DecodeSingleOrGroupImport(
        this: *mut Self,
        module_name: WireBytesRef,
        field_name: WireBytesRef,
        kind: ImportExportKindCode,
        is_compact_encoding_by_type: bool,
    ) {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                ExternalKindName(kind),
            );
        }
        match kind {
            kExternalFunction | kExternalExactFunction => 'switch: {
                // ===== Imported function ===========================================
                if kind == kExternalExactFunction && !(*this).enabled_features_.has_custom_descriptors() {
                    Decoder::errorf_u8_ptr_i8_ptr_T_330(
                        this as *mut Decoder,
                        (*this).base.pc_.sub(1),
                        c"Invalid import kind %d, enable with --wasm-custom-descriptors".as_ptr(),
                        kind,
                    );
                    break 'switch;
                }
                let mut sig = std::ptr::null::<Signature<ValueType>>();
                let sig_index = Self::consume_sig_index(this, (*this).module_.get(), &raw mut sig);
                let count = Self::GetImportGroupCount(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::AddImport(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index =
                        vector_WasmFunction::size(&raw const (*(*this).module_.op_arrow()).functions) as u32;
                    let p_1 = &raw mut (*(*this).module_.op_arrow()).num_imported_functions;
                    *p_1 = (*p_1).wrapping_add(1);
                    vector_WasmFunction::__Cr_push_back_T_6da8b(
                        &raw mut (*(*this).module_.op_arrow()).functions,
                        &mut WasmFunction {
                            sig,
                            func_index: (*import).index,
                            sig_index,
                            code: WireBytesRef::new(),
                            imported: true,
                            exported: false,
                            declared: false,
                            exact: false,
                        },
                    );
                    if kind == kExternalExactFunction {
                        (*vector_WasmFunction::back(&raw mut (*(*this).module_.op_arrow()).functions)).exact = true;
                        WasmDetectedFeatures::add_custom_descriptors((*this).detected_features_);
                    }
                    i = i.wrapping_add(1);
                }
            }
            kExternalTable => 'switch: {
                // ===== Imported table ==============================================
                let type_position = Decoder::pc(this as *const Decoder);
                let type_ = Self::consume_value_type(this, (*this).module_.get());
                if !type_.base.is_ref() {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        Decoder::errorf_const_i8_ptr_u8_ptr(
                            this as *mut Decoder,
                            type_position,
                            c"Invalid table type %s".as_ptr(),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_2.p(), &raw const type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    break 'switch;
                }
                let mut table_template = WasmTable {
                    type_,
                    initial_size: 0,
                    maximum_size: 0,
                    has_maximum_size: false,
                    address_type: address_type::kI32,
                    shared: StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    imported: true,
                    exported: false,
                    initial_value: ConstantExpression::new(),
                };
                let start_table_import_index =
                    vector_WasmTable::size(&raw const (*(*this).module_.op_arrow()).tables) as u32;
                Self::consume_table_flags(this, &raw mut table_template);
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const table_template.shared)
                    && (*this).enabled_features_.has_shared()
                {
                    (*(*this).module_.op_arrow()).has_shared_part = true;
                    if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) {
                        {
                            rt::temp!(t_3, basic_string<i8>);
                            Decoder::errorf_u32_const_i8_ptr_u8_ptr(
                                this as *mut Decoder,
                                type_position,
                                c"Shared table %i must have shared element type, actual type %s".as_ptr(),
                                start_table_import_index,
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_3.p(), &raw const type_.base);
                                    t_3.live()
                                }),
                            );
                        }
                        return;
                    }
                }
                let kNoMaximum = kMaxUInt64;
                Self::consume_resizable_limits(
                    this,
                    c"table".as_ptr(),
                    c"elements".as_ptr(),
                    max_table_size(),
                    &raw mut table_template.initial_size,
                    table_template.has_maximum_size,
                    kNoMaximum,
                    &raw mut table_template.maximum_size,
                    if WasmTable::is_table64(&raw const table_template) {
                        Self::k64BitLimits
                    } else {
                        Self::k32BitLimits
                    },
                );
                let count = Self::GetImportGroupCount(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::AddImport(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index = vector_WasmTable::size(&raw const (*(*this).module_.op_arrow()).tables) as u32;
                    let p_4 = &raw mut (*(*this).module_.op_arrow()).num_imported_tables;
                    *p_4 = (*p_4).wrapping_add(1);
                    vector_WasmTable::__Cr_push_back_T_e0fab(
                        &raw mut (*(*this).module_.op_arrow()).tables,
                        &raw const table_template,
                    );
                    i = i.wrapping_add(1);
                }
            }
            kExternalMemory => 'switch: {
                // ===== Imported memory =============================================
                let mut memory_template = WasmMemory::new();
                Self::consume_memory_flags(this, &raw mut memory_template);
                let max_pages = if WasmMemory::is_memory64(&raw const memory_template) {
                    kSpecMaxMemory64Pages
                } else {
                    kSpecMaxMemory32Pages
                } as u32;
                Self::consume_resizable_limits(
                    this,
                    c"memory".as_ptr(),
                    c"pages".as_ptr(),
                    max_pages,
                    &raw mut memory_template.initial_pages,
                    memory_template.has_maximum_pages,
                    max_pages as usize,
                    &raw mut memory_template.maximum_pages,
                    if WasmMemory::is_memory64(&raw const memory_template) {
                        Self::k64BitLimits
                    } else {
                        Self::k32BitLimits
                    },
                );
                let count = Self::GetImportGroupCount(this, is_compact_encoding_by_type);
                const { assert!(kV8MaxWasmMemories <= kMaxUInt32 as usize) };
                if vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories)
                    .wrapping_add(count as usize)
                    > kV8MaxWasmMemories
                {
                    Decoder::errorf_usize_u8_ptr(
                        this as *mut Decoder,
                        (*this).base.pc_,
                        c"At most %u imported memories are supported".as_ptr(),
                        kV8MaxWasmMemories,
                    );
                    break 'switch;
                }
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::AddImport(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    let mem_index = vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories) as u32;
                    (*import).index = mem_index;
                    vector_WasmMemory::__Cr_push_back_T_e0fab(
                        &raw mut (*(*this).module_.op_arrow()).memories,
                        &raw const memory_template,
                    );
                    let memory = vector_WasmMemory::back(&raw mut (*(*this).module_.op_arrow()).memories);
                    (*memory).index = mem_index;
                    (*memory).imported = true;
                    i = i.wrapping_add(1);
                }
            }
            kExternalGlobal => 'switch: {
                // ===== Imported global =============================================
                let type_ = Self::consume_value_type(this, (*this).module_.get());
                let mut parts = Self::consume_global_flags(this);
                let mutability = __Cr_get_T_610_8d36b::<bool, StrongAlias<SharedFlagTag, bool>>(&raw mut parts);
                let shared = __Cr_get_T_610_04e97::<bool, StrongAlias<SharedFlagTag, bool>>(&raw mut parts);
                if Decoder::failed(this as *const Decoder) {
                    break 'switch;
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(shared)
                    && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared())
                {
                    Decoder::error_i8_ptr(
                        this as *mut Decoder,
                        c"shared imported global must have shared type".as_ptr(),
                    );
                    break 'switch;
                }
                let count = Self::GetImportGroupCount(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::AddImport(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index = vector_WasmGlobal::size(&raw const (*(*this).module_.op_arrow()).globals) as u32;
                    // set later in CalculateGlobalOffsets
                    vector_WasmGlobal::__Cr_push_back_T_6da8b(&raw mut (*(*this).module_.op_arrow()).globals, &mut {
                        let mut v_5 = rt::room!(WasmGlobal);
                        v_5.type_ = type_;
                        v_5.mutability = *mutability;
                        v_5.init = ConstantExpression::new();
                        *v_5.index_in_buffer() = 0;
                        v_5.shared = *shared;
                        v_5.imported = true;
                        v_5.exported = false;
                        v_5.initializer_ends_with_struct_new = false;
                        v_5
                    });
                    let p_6 = &raw mut (*(*this).module_.op_arrow()).num_imported_globals;
                    *p_6 = (*p_6).wrapping_add(1);
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(shared) {
                        (*(*this).module_.op_arrow()).has_shared_part = true;
                    }
                    if *mutability {
                        let p_7 = &raw mut (*(*this).module_.op_arrow()).num_imported_mutable_globals;
                        *p_7 = (*p_7).wrapping_add(1);
                    }
                    if !(*this).tracer_.is_null() {
                        ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
                    }
                    i = i.wrapping_add(1);
                }
            }
            kExternalTag => {
                // ===== Imported tag ================================================
                let mut tag_sig: *const Signature<ValueType> = std::ptr::null::<Signature<ValueType>>();
                Self::consume_exception_attribute(this); // Attribute ignored for now.
                let sig_index = Self::consume_tag_sig_index(this, (*this).module_.get(), &raw mut tag_sig);
                let count = Self::GetImportGroupCount(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::AddImport(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index = vector_WasmTag::size(&raw const (*(*this).module_.op_arrow()).tags) as u32;
                    let p_8 = &raw mut (*(*this).module_.op_arrow()).num_imported_tags;
                    *p_8 = (*p_8).wrapping_add(1);
                    vector_WasmTag::emplace_back_FunctionSig_ptr_ref(
                        &raw mut (*(*this).module_.op_arrow()).tags,
                        tag_sig,
                        sig_index,
                    );
                    i = i.wrapping_add(1);
                }
            }
            _ => {
                Decoder::errorf_u8_ptr_i8_ptr_T_330(
                    this as *mut Decoder,
                    (*this).base.pc_,
                    c"unknown import kind 0x%02x".as_ptr(),
                    kind,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DecodeImportSection(this: *mut Self) {
        let import_table_count = Self::consume_count(this, c"imports count".as_ptr(), kV8MaxWasmImports);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < import_table_count {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeImportTable[%d] module+%d\n".as_ptr(),
                    rt::va!(i, rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
                );
            }
            let start_offset = Decoder::pc_offset(this as *const Decoder);
            let module_name = consume_utf8_string(this as *mut Decoder, c"module name".as_ptr(), (*this).tracer_);
            let field_name = consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer_);
            let kind = Decoder::consume_u8_ITracer_ptr(
                this as *mut Decoder,
                c"kind or compact flag".as_ptr(),
                (*this).tracer_,
            );
            if kind == kCompactImportByModule && field_name.length() == 0 {
                if !(*this).enabled_features_.has_compact_imports() {
                    Decoder::errorf_u8_ptr_i8_ptr_T_330(
                        this as *mut Decoder,
                        (*this).base.pc_.sub(1),
                        c"Invalid import kind %d, enable with --wasm-compact-imports".as_ptr(),
                        kind,
                    );
                    break;
                }
                let compact_import_table_count =
                    Self::consume_count(this, c"compact_imports_1 count".as_ptr(), kV8MaxWasmImports);
                let mut ic: u32 = 0;
                while Decoder::ok(this as *const Decoder) && ic < compact_import_table_count {
                    if !(*this).tracer_.is_null() {
                        ((**((*this).tracer_ as *const *const ITracer_vtable)).ImportOffset)(
                            (*this).tracer_,
                            Decoder::pc_offset(this as *const Decoder),
                        );
                    }
                    let field_name_compact =
                        consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer_);
                    let kind_compact =
                        Decoder::consume_u8_ITracer_ptr(this as *mut Decoder, c"kind".as_ptr(), (*this).tracer_);
                    Self::DecodeSingleOrGroupImport(this, module_name, field_name_compact, kind_compact, false);
                    ic = ic.wrapping_add(1);
                }
            } else if kind == kCompactImportByModuleAndType && field_name.length() == 0 {
                if !(*this).enabled_features_.has_compact_imports() {
                    Decoder::errorf_u8_ptr_i8_ptr_T_330(
                        this as *mut Decoder,
                        (*this).base.pc_.sub(1),
                        c"Invalid import kind %d, enable with --wasm-compact-imports".as_ptr(),
                        kind,
                    );
                    break;
                }
                let kind_compact =
                    Decoder::consume_u8_ITracer_ptr(this as *mut Decoder, c"kind".as_ptr(), (*this).tracer_);
                Self::DecodeSingleOrGroupImport(this, module_name, WireBytesRef::new(), kind_compact, true);
            } else {
                // Process uncompacted import format
                Self::DecodeSingleOrGroupImport(this, module_name, field_name, kind, false);
                if !(*this).tracer_.is_null() {
                    // TODO(491514514) this is still not really correct in the hexdump
                    // output. Will print "Import #" at the end of the import,
                    // not at the start.
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).ImportOffset)((*this).tracer_, start_offset);
                }
            }
            i = i.wrapping_add(1);
        }
        if vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories) > 1 {
            WasmDetectedFeatures::add_multi_memory((*this).detected_features_);
        }
        if (*(*this).module_.op_arrow()).num_imported_mutable_globals > 0 {
            WasmDetectedFeatures::add_mutable_globals((*this).detected_features_);
        }
        Self::UpdateComputedMemoryInformation(this);
        WellKnownImportsList::Initialize(
            &raw mut (*(*this).module_.op_arrow()).type_feedback.well_known_imports,
            (*(*this).module_.op_arrow()).num_imported_functions as i32,
        );
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).ImportsDone)((*this).tracer_, (*this).module_.get());
        }
    }

    #[inline]
    pub unsafe fn DecodeFunctionSection(this: *mut Self) {
        let functions_count = Self::consume_count(
            this,
            c"functions count".as_ptr(),
            (*v8_flags.p()).max_wasm_functions.to_i32() as usize,
        );
        let total_function_count = (*(*this).module_.op_arrow()).num_imported_functions.wrapping_add(functions_count);
        vector_WasmFunction::__Cr_resize_usize_b2c45(
            &raw mut (*(*this).module_.op_arrow()).functions,
            total_function_count as usize,
        );
        (*(*this).module_.op_arrow()).num_declared_functions = functions_count;
        let mut func_index = (*(*this).module_.op_arrow()).num_imported_functions;
        while func_index < total_function_count {
            let function =
                vector_WasmFunction::op_index(&raw mut (*(*this).module_.op_arrow()).functions, func_index as usize);
            (*function).func_index = func_index;
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).FunctionName)((*this).tracer_, func_index);
            }
            (*function).sig_index = Self::consume_sig_index(this, (*this).module_.get(), &raw mut (*function).sig);
            if !Decoder::ok(this as *const Decoder) {
                return;
            }
            func_index = func_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn DecodeTableSection(this: *mut Self) {
        const { assert!(kV8MaxWasmTables <= kMaxUInt32 as usize) };
        let table_count = Self::consume_count(this, c"table count".as_ptr(), kV8MaxWasmTables);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < table_count {
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).TableOffset)(
                    (*this).tracer_,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            vector_WasmTable::__Cr_emplace_back_1091_f2b5d(&raw mut (*(*this).module_.op_arrow()).tables);
            let table = vector_WasmTable::back(&raw mut (*(*this).module_.op_arrow()).tables);
            let mut type_position = Decoder::pc(this as *const Decoder);
            let mut has_initializer = false;
            if Decoder::read_u8_FullValidationTag(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"table-with-initializer byte".as_ptr(),
            ) == 0x40
            {
                Decoder::consume_bytes_ITracer_ptr(
                    this as *mut Decoder,
                    1,
                    c"with-initializer ".as_ptr(),
                    (*this).tracer_,
                );
                has_initializer = true;
                type_position = type_position.add(1);
                let reserved =
                    Decoder::consume_u8_ITracer_ptr(this as *mut Decoder, c"reserved-byte".as_ptr(), (*this).tracer_);
                if reserved != 0 {
                    Decoder::error_u8_ptr(this as *mut Decoder, type_position, c"Reserved byte must be 0x00".as_ptr());
                    break;
                }
                type_position = type_position.add(1);
            }
            let table_type = Self::consume_value_type(this, (*this).module_.get());
            if !table_type.base.is_ref() {
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    type_position,
                    c"Only reference types can be used as table types".as_ptr(),
                );
                break;
            }
            if !has_initializer && !table_type.base.is_defaultable() {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    Decoder::errorf_const_i8_ptr_u8_ptr(
                        this as *mut Decoder,
                        type_position,
                        c"Table of non-defaultable table %s needs initial value".as_ptr(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            ValueTypeBase::name(t_1.p(), &raw const table_type.base);
                            t_1.live()
                        }),
                    );
                }
                break;
            }
            (*table).type_ = table_type;
            Self::consume_table_flags(this, table);
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*table).shared)
                && (*this).enabled_features_.has_shared()
            {
                (*(*this).module_.op_arrow()).has_shared_part = true;
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&table_type.base.is_shared()) {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        Decoder::errorf_u32_const_i8_ptr_u8_ptr(
                            this as *mut Decoder,
                            type_position,
                            c"Shared table %i must have shared element type, actual type %s".as_ptr(),
                            i.wrapping_add((*(*this).module_.op_arrow()).num_imported_tables),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_2.p(), &raw const table_type.base);
                                t_2.live()
                            }),
                        );
                    }
                    break;
                }
            }
            // Note that we should not throw an error if the declared maximum size is
            // oob. We will instead fail when growing at runtime.
            let kNoMaximum = kMaxUInt64;
            Self::consume_resizable_limits(
                this,
                c"table".as_ptr(),
                c"elements".as_ptr(),
                max_table_size(),
                &raw mut (*table).initial_size,
                (*table).has_maximum_size,
                kNoMaximum,
                &raw mut (*table).maximum_size,
                if WasmTable::is_table64(table) { Self::k64BitLimits } else { Self::k32BitLimits },
            );
            if has_initializer {
                (*table).initial_value =
                    Self::consume_init_expr(this, (*this).module_.get(), table_type, std::ptr::null_mut::<bool>());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn DecodeMemorySection(this: *mut Self) {
        let mem_count_pc = Decoder::pc(this as *const Decoder);
        const { assert!(kV8MaxWasmMemories <= kMaxUInt32 as usize) };
        // Use {kV8MaxWasmMemories} here, but only allow for >1 memory if
        // multi-memory is enabled (checked below). This allows for better error
        // messages.
        let memory_count = Self::consume_count(this, c"memory count".as_ptr(), kV8MaxWasmMemories);
        let imported_memories = vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories);
        if memory_count as usize > kV8MaxWasmMemories.wrapping_sub(imported_memories) {
            Decoder::errorf_usize_u32_usize_u8_ptr(
                this as *mut Decoder,
                mem_count_pc,
                c"Exceeding maximum number of memories (%u; declared %u, imported %zu)".as_ptr(),
                kV8MaxWasmMemories,
                memory_count,
                imported_memories,
            );
        }
        vector_WasmMemory::__Cr_resize_usize_9262b(
            &raw mut (*(*this).module_.op_arrow()).memories,
            imported_memories.wrapping_add(memory_count as usize),
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < memory_count {
            let memory = vector_WasmMemory::data(&raw mut (*(*this).module_.op_arrow()).memories)
                .add(imported_memories)
                .offset(i as isize);
            (*memory).index = (imported_memories as u32).wrapping_add(i);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).MemoryOffset)(
                    (*this).tracer_,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            Self::consume_memory_flags(this, memory);
            let max_pages =
                if WasmMemory::is_memory64(memory) { kSpecMaxMemory64Pages } else { kSpecMaxMemory32Pages } as u32;
            Self::consume_resizable_limits(
                this,
                c"memory".as_ptr(),
                c"pages".as_ptr(),
                max_pages,
                &raw mut (*memory).initial_pages,
                (*memory).has_maximum_pages,
                max_pages as usize,
                &raw mut (*memory).maximum_pages,
                if WasmMemory::is_memory64(memory) { Self::k64BitLimits } else { Self::k32BitLimits },
            );
            i = i.wrapping_add(1);
        }
        if vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories) > 1 {
            WasmDetectedFeatures::add_multi_memory((*this).detected_features_);
        }
        Self::UpdateComputedMemoryInformation(this);
    }

    #[inline]
    pub unsafe fn UpdateComputedMemoryInformation(this: *mut Self) {
        let range_1 = &raw mut (*(*this).module_.op_arrow()).memories;
        for memory in rt::each(vector_WasmMemory::begin(range_1).__i_, vector_WasmMemory::end(range_1).__i_) {
            UpdateComputedInformation(memory);
        }
    }

    #[inline]
    pub unsafe fn DecodeGlobalSection(this: *mut Self) {
        let globals_count = Self::consume_count(this, c"globals count".as_ptr(), kV8MaxWasmGlobals);
        let imported_globals = vector_WasmGlobal::size(&raw const (*(*this).module_.op_arrow()).globals) as u32;
        // It is important to not resize the globals vector from the beginning,
        // because we use its current size when decoding the initializer.
        vector_WasmGlobal::__Cr_reserve_usize_4df19(
            &raw mut (*(*this).module_.op_arrow()).globals,
            imported_globals.wrapping_add(globals_count) as usize,
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < globals_count {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeGlobal[%d] module+%d\n".as_ptr(),
                    rt::va!(i, rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
                );
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).GlobalOffset)(
                    (*this).tracer_,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let pos = (*this).base.pc_;
            let type_ = Self::consume_value_type(this, (*this).module_.get());
            let mut parts = Self::consume_global_flags(this);
            let mutability = __Cr_get_T_610_8d36b::<bool, StrongAlias<SharedFlagTag, bool>>(&raw mut parts);
            let shared = __Cr_get_T_610_04e97::<bool, StrongAlias<SharedFlagTag, bool>>(&raw mut parts);
            if Decoder::failed(this as *const Decoder) {
                return;
            }
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(shared)
                && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared())
            {
                rt::check!((*this).enabled_features_.has_shared(), V8_Fatal, c"enabled_features_.has_shared()");
                {
                    rt::temp!(t_1, basic_string<i8>);
                    Decoder::errorf_u32_const_i8_ptr_u8_ptr(
                        this as *mut Decoder,
                        pos,
                        c"Shared global %i must have shared type, actual type %s".as_ptr(),
                        i.wrapping_add(imported_globals),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            ValueTypeBase::name(t_1.p(), &raw const type_.base);
                            t_1.live()
                        }),
                    );
                }
                return;
            }
            // Validation that {type} and {shared} are compatible will happen in
            // {consume_init_expr}.
            let mut ends_with_struct_new = false;
            let init = Self::consume_init_expr(this, (*this).module_.get(), type_, &raw mut ends_with_struct_new);
            // set later in CalculateGlobalOffsets
            vector_WasmGlobal::__Cr_push_back_T_6da8b(&raw mut (*(*this).module_.op_arrow()).globals, &mut {
                let mut v_2 = rt::room!(WasmGlobal);
                v_2.type_ = type_;
                v_2.mutability = *mutability;
                v_2.init = init;
                *v_2.index_in_buffer() = 0;
                v_2.shared = *shared;
                v_2.imported = false;
                v_2.exported = false;
                v_2.initializer_ends_with_struct_new = ends_with_struct_new;
                v_2
            });
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(shared) {
                (*(*this).module_.op_arrow()).has_shared_part = true;
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn DecodeExportSection(this: *mut Self) {
        let export_table_count = Self::consume_count(this, c"exports count".as_ptr(), kV8MaxWasmExports);
        vector_WasmExport::__Cr_reserve_usize_4df19(
            &raw mut (*(*this).module_.op_arrow()).export_table,
            export_table_count as usize,
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < export_table_count {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeExportTable[%d] module+%d\n".as_ptr(),
                    rt::va!(i, rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
                );
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c"export #".as_ptr(),
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, i);
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            let name = consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer_);
            let kind_pos = Decoder::pc(this as *const Decoder);
            let kind = Decoder::consume_u8_ITracer_ptr(this as *mut Decoder, c"kind".as_ptr(), (*this).tracer_);
            vector_WasmExport::__Cr_push_back_T_780bf(
                &raw mut (*(*this).module_.op_arrow()).export_table,
                WasmExport { name, kind, index: 0 },
            );
            let exp = vector_WasmExport::back(&raw mut (*(*this).module_.op_arrow()).export_table);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    ExternalKindName((*exp).kind),
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c" ".as_ptr());
            }
            match kind {
                kExternalFunction => 'switch: {
                    let mut func: *mut WasmFunction = std::ptr::null_mut::<WasmFunction>();
                    (*exp).index = Self::consume_func_index(this, (*this).module_.get(), &raw mut func);
                    if Decoder::failed(this as *const Decoder) {
                        break 'switch;
                    }
                    let p_1 = &raw mut (*(*this).module_.op_arrow()).num_exported_functions;
                    *p_1 = (*p_1).wrapping_add(1);
                    (*func).exported = true;
                    // Exported functions are considered "declared".
                    (*func).declared = true;
                }
                kExternalTable => {
                    let mut table: *mut WasmTable = std::ptr::null_mut::<WasmTable>();
                    (*exp).index = Self::consume_table_index(this, (*this).module_.get(), &raw mut table);
                    if !table.is_null() {
                        (*table).exported = true;
                    }
                }
                kExternalMemory => 'switch: {
                    let index_pos = Decoder::pc(this as *const Decoder);
                    (*exp).index = Decoder::consume_u32v_ITracer_ptr(
                        this as *mut Decoder,
                        c"memory index".as_ptr(),
                        (*this).tracer_,
                    );
                    let num_memories = vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories);
                    if (*exp).index as usize
                        >= vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories)
                    {
                        Decoder::errorf_u32_usize_const_i8_ptr_u8_ptr(
                            this as *mut Decoder,
                            index_pos,
                            c"invalid exported memory index %u (having %zu memor%s)".as_ptr(),
                            (*exp).index,
                            num_memories,
                            if num_memories == 1 { c"y".as_ptr() } else { c"ies".as_ptr() },
                        );
                        break 'switch;
                    }
                    (*vector_WasmMemory::op_index(
                        &raw mut (*(*this).module_.op_arrow()).memories,
                        (*exp).index as usize,
                    ))
                    .exported = true;
                }
                kExternalGlobal => {
                    let mut global: *mut WasmGlobal = std::ptr::null_mut::<WasmGlobal>();
                    (*exp).index = Self::consume_global_index(this, (*this).module_.get(), &raw mut global);
                    if !global.is_null() {
                        (*global).exported = true;
                    }
                }
                kExternalTag => {
                    let mut tag: *mut WasmTag = std::ptr::null_mut::<WasmTag>();
                    (*exp).index = Self::consume_tag_index(this, (*this).module_.get(), &raw mut tag);
                }
                _ => {
                    Decoder::errorf_u8_ptr_i8_ptr_T_330(
                        this as *mut Decoder,
                        kind_pos,
                        c"invalid export kind 0x%02x".as_ptr(),
                        (*exp).kind,
                    );
                }
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            i = i.wrapping_add(1);
        }
        // Check for duplicate exports.
        if Decoder::ok(this as *const Decoder)
            && vector_WasmExport::size(&raw const (*(*this).module_.op_arrow()).export_table) > 1
        {
            rt::local!(sorted_exports, vector_WasmExport);
            vector_WasmExport::__Cr_ctor_T_b7b0f(sorted_exports, &raw const (*(*this).module_.op_arrow()).export_table);
            let _sorted_exports = rt::guard(sorted_exports);
            let cmp_less = ModuleDecoderImpl_DecodeExportSection_Lambda { this_: this };
            stable_sort_5a10(
                vector_WasmExport::begin(sorted_exports),
                vector_WasmExport::end(sorted_exports),
                cmp_less,
            );
            let mut it = vector_WasmExport::begin(sorted_exports);
            let mut last = __wrap_iter::<*mut WasmExport>::__Cr_op_post_inc_i32_623ed(&raw mut it, 0).op_deref();
            let end = vector_WasmExport::end(sorted_exports);
            while !__Cr_op_eq_T_T_bc68b::<WasmExport>(it, end) {
                if !ModuleDecoderImpl_DecodeExportSection_Lambda::call(&raw const cmp_less, *last, *it.op_deref()) {
                    let pc = Decoder::start(this as *const Decoder).offset(Decoder::GetBufferRelativeOffset(
                        this as *const Decoder,
                        (*it.op_arrow()).name.offset(),
                    ) as isize);
                    rt::local!(name, TruncatedUserString);
                    TruncatedUserString::ctor_u8_ptr(name, pc, (*it.op_arrow()).name.length() as usize);
                    Decoder::errorf_i32_const_i8_ptr_14ac(
                        this as *mut Decoder,
                        pc,
                        c"Duplicate export name '%.*s' for %s %d and %s %d".as_ptr(),
                        TruncatedUserString::length(name),
                        TruncatedUserString::start(name),
                        ExternalKindName((*last).kind),
                        (*last).index,
                        ExternalKindName((*it.op_arrow()).kind),
                        (*it.op_arrow()).index,
                    );
                    break;
                }
                last = __wrap_iter::<*mut WasmExport>::__Cr_op_post_inc_i32_623ed(&raw mut it, 0).op_deref();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl_DecodeExportSection_Lambda {
    pub this_: *mut ModuleDecoderImpl,
}

impl ModuleDecoderImpl_DecodeExportSection_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: WasmExport, b: WasmExport) -> bool {
        // Return true if a < b.
        if a.name.length() != b.name.length() {
            return a.name.length() < b.name.length();
        }
        let left = Decoder::start((*this).this_ as *const Decoder)
            .offset(Decoder::GetBufferRelativeOffset((*this).this_ as *const Decoder, a.name.offset()) as isize);
        let right = Decoder::start((*this).this_ as *const Decoder)
            .offset(Decoder::GetBufferRelativeOffset((*this).this_ as *const Decoder, b.name.offset()) as isize);
        rt::memcmp(left as *const rt::c_void, right as *const rt::c_void, a.name.length() as usize) < 0
    }
}

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn DecodeStartSection(this: *mut Self) {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).StartOffset)(
                (*this).tracer_,
                Decoder::pc_offset(this as *const Decoder),
            );
        }
        let mut func = std::ptr::null_mut::<WasmFunction>();
        let pos = (*this).base.pc_;
        (*(*this).module_.op_arrow()).start_function_index =
            Self::consume_func_index(this, (*this).module_.get(), &raw mut func) as i32;
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        if !func.is_null()
            && (Signature::<ValueType>::parameter_count((*func).sig) > 0
                || Signature::<ValueType>::return_count((*func).sig) > 0)
        {
            Decoder::error_u8_ptr(
                this as *mut Decoder,
                pos,
                c"invalid start function: non-zero parameter or return count".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn DecodeElementSection(this: *mut Self) {
        let segment_count = Self::consume_count(this, c"segment count".as_ptr(), max_table_size() as usize);
        for _ in 0..segment_count {
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).ElementOffset)(
                    (*this).tracer_,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let mut segment = Self::consume_element_segment_header(this);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLineIfNonEmpty)((*this).tracer_);
            }
            if Decoder::failed(this as *const Decoder) {
                return;
            }
            let mut j: u32 = 0;
            while j < segment.element_count {
                // Just run validation on elements; do not store them anywhere. We will
                // decode them again from wire bytes as needed.
                Self::consume_element_segment_entry(this, (*this).module_.get(), &raw const segment);
                if Decoder::failed(this as *const Decoder) {
                    return;
                }
                j = j.wrapping_add(1);
            }
            vector_WasmElemSegment::__Cr_push_back_T_6da8b(
                &raw mut (*(*this).module_.op_arrow()).elem_segments,
                &raw mut segment,
            );
        }
    }

    #[inline]
    pub unsafe fn DecodeCodeSection(this: *mut Self) {
        // Make sure global offset were calculated before they get accessed during
        // function compilation.
        Self::CalculateGlobalOffsets(this, (*this).module_.get());
        let code_section_start = Decoder::pc_offset(this as *const Decoder);
        let functions_count =
            Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"functions count".as_ptr(), (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, functions_count);
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        Self::CheckFunctionsCount(this, functions_count, code_section_start);
        let mut inst_traces_it = vector_tuple_u32_u32_u32::begin(&raw mut (*this).inst_traces_);
        let mut inst_traces = vector_pair_u32_u32::new();
        let _inst_traces = rt::guard(&raw mut inst_traces);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < functions_count {
            let function_index = (*(*this).module_.op_arrow()).num_imported_functions.wrapping_add(i) as i32;
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c"function #".as_ptr(),
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).FunctionName)(
                    (*this).tracer_,
                    function_index as u32,
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            let pos = Decoder::pc(this as *const Decoder);
            let size = Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"body size".as_ptr(), (*this).tracer_);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, size);
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            if size as usize > kV8MaxWasmFunctionSize {
                Decoder::errorf_u32_usize_u8_ptr(
                    this as *mut Decoder,
                    pos,
                    c"size %u > maximum function size %zu".as_ptr(),
                    size,
                    kV8MaxWasmFunctionSize,
                );
                return;
            }
            let offset = Decoder::pc_offset(this as *const Decoder);
            Decoder::consume_bytes(this as *mut Decoder, size, c"function body".as_ptr());
            if Decoder::failed(this as *const Decoder) {
                break;
            }
            Self::DecodeFunctionBody(this, function_index as u32, size, offset);
            // Now that the function has been decoded, we can compute module offsets.
            while !__Cr_op_eq_T_T_bc68b::<tuple_u32_u32_u32>(
                inst_traces_it,
                vector_tuple_u32_u32_u32::end(&raw mut (*this).inst_traces_),
            ) && *get_0_u32_u32_u32(inst_traces_it.op_deref()) == i
            {
                let trace_offset = offset.wrapping_add(*get_1_u32_u32_u32(inst_traces_it.op_deref()));
                let mark_id = *get_2_u32_u32_u32(inst_traces_it.op_deref());
                let trace_mark = pair::<u32, u32>::__Cr_new_T_T_155_a811d(trace_offset, mark_id);
                vector_pair_u32_u32::__Cr_push_back_T_7444b(&raw mut inst_traces, trace_mark);
                __wrap_iter::<*mut tuple_u32_u32_u32>::__Cr_op_inc_0be8d(&raw mut inst_traces_it);
            }
            i = i.wrapping_add(1);
        }
        // If we have actually decoded traces and they were all decoded without
        // error, then we can move them to the module. If any errors are found, it
        // is safe to throw away all traces.
        if !vector_pair_u32_u32::empty(&raw const inst_traces)
            && __Cr_op_eq_T_T_bc68b::<tuple_u32_u32_u32>(
                inst_traces_it,
                vector_tuple_u32_u32_u32::end(&raw mut (*this).inst_traces_),
            )
        {
            // This adds an invalid entry at the end of the traces. An invalid entry
            // is defined as having an module offset of 0 and a markid of 0.
            vector_pair_u32_u32::__Cr_push_back_T_780bf(
                &raw mut inst_traces,
                pair::<u32, u32>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_2ce67(0, 0),
            );
            vector_pair_u32_u32::__Cr_op_assign_T_3184f(
                &raw mut (*(*this).module_.op_arrow()).inst_traces,
                &raw mut inst_traces,
            );
        }
        (*(*this).module_.op_arrow()).code = WireBytesRef::new_u32(
            code_section_start,
            Decoder::pc_offset(this as *const Decoder).wrapping_sub(code_section_start),
        );
    }

    #[inline]
    pub unsafe fn StartCodeSection(this: *mut Self, section_bytes: WireBytesRef) {
        Self::CheckSectionOrder(this, kCodeSectionCode);
        // Make sure global offset were calculated before they get accessed during
        // function compilation.
        Self::CalculateGlobalOffsets(this, (*this).module_.get());
        (*(*this).module_.op_arrow()).code = section_bytes;
    }

    #[inline]
    pub unsafe fn CheckFunctionsCount(this: *mut Self, functions_count: u32, error_offset: u32) -> bool {
        if functions_count != (*(*this).module_.op_arrow()).num_declared_functions {
            Decoder::errorf_u32_u32_u32(
                this as *mut Decoder,
                error_offset,
                c"function body count %u mismatch (%u expected)".as_ptr(),
                functions_count,
                (*(*this).module_.op_arrow()).num_declared_functions,
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn DecodeFunctionBody(this: *mut Self, func_index: u32, length: u32, offset: u32) {
        let function =
            vector_WasmFunction::op_index(&raw mut (*(*this).module_.op_arrow()).functions, func_index as usize);
        (*function).code = WireBytesRef::new_u32(offset, length);
        let kSmallFunctionThreshold: u32 = 50;
        if length < kSmallFunctionThreshold {
            __Cr___atomic_base_b8bb1::<u32>::__Cr_op_inc_dcc9a(
                &raw mut (*(*this).module_.op_arrow()).num_small_functions.base,
            );
        }
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).FunctionBody)(
                (*this).tracer_,
                function,
                (*this)
                    .base
                    .pc_
                    .offset((Decoder::pc_offset(this as *const Decoder).wrapping_sub(offset) as isize).wrapping_neg()),
            );
        }
    }

    #[inline]
    pub unsafe fn CheckDataSegmentsCount(this: *mut Self, data_segments_count: u32) -> bool {
        if Self::has_seen_unordered_section(this, kDataCountSectionCode)
            && data_segments_count != (*(*this).module_.op_arrow()).num_declared_data_segments
        {
            Decoder::errorf_u32_u32_u8_ptr(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"data segments count %u mismatch (%u expected)".as_ptr(),
                data_segments_count,
                (*(*this).module_.op_arrow()).num_declared_data_segments,
            );
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl_DataSegmentHeader {
    pub is_active: bool,
    pub is_shared: StrongAlias<SharedFlagTag, bool>,
    pub memory_index: u32,
    pub dest_addr: ConstantExpression,
}

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn DecodeDataSection(this: *mut Self) {
        let data_segments_count = Self::consume_count(this, c"data segments count".as_ptr(), kV8MaxWasmDataSegments);
        if !Self::CheckDataSegmentsCount(this, data_segments_count) {
            return;
        }
        vector_WasmDataSegment::__Cr_reserve_usize_4df19(
            &raw mut (*(*this).module_.op_arrow()).data_segments,
            data_segments_count as usize,
        );
        for i in 0..data_segments_count {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeDataSegment[%d] module+%d\n".as_ptr(),
                    rt::va!(i, rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
                );
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).DataOffset)(
                    (*this).tracer_,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let header = Self::consume_data_segment_header(this);
            let source_length =
                Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"source size".as_ptr(), (*this).tracer_);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, source_length);
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            let source_offset = Decoder::pc_offset(this as *const Decoder);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)(
                    (*this).tracer_,
                    (*this).base.pc_,
                    source_length,
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c"segment data".as_ptr(),
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            Decoder::consume_bytes(this as *mut Decoder, source_length, c"segment data".as_ptr());
            if Decoder::failed(this as *const Decoder) {
                break;
            }
            vector_WasmDataSegment::emplace_back_bool_ref_8d57(
                &raw mut (*(*this).module_.op_arrow()).data_segments,
                header.is_active,
                header.is_shared,
                header.memory_index,
                header.dest_addr,
                WireBytesRef::new_u32(source_offset, source_length),
            );
        }
    }

    #[inline]
    pub unsafe fn DecodeNameSection(this: *mut Self) {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NameSection)(
                (*this).tracer_,
                (*this).base.pc_,
                (*this).base.end_,
                (*this).base.buffer_offset_.wrapping_add(rt::ptr_diff((*this).base.pc_, (*this).base.start_) as u32),
            );
        }
        // TODO(titzer): find a way to report name errors as warnings.
        // Ignore all but the first occurrence of name section.
        if !Self::has_seen_unordered_section(this, kNameSectionCode) {
            Self::set_seen_unordered_section(this, kNameSectionCode);
            (*(*this).module_.op_arrow()).name_section = WireBytesRef::new_u32(
                (*this).base.buffer_offset_,
                rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            );
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::local!(inner, Decoder);
            Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
                inner,
                (*this).base.start_,
                (*this).base.pc_,
                (*this).base.end_,
                (*this).base.buffer_offset_,
            );
            let _inner = rt::guard(inner);
            // Decode all name subsections.
            // Be lenient with their order.
            while Decoder::ok(inner) && Decoder::more(inner) {
                let name_type = Decoder::consume_u8(inner, c"name type".as_ptr());
                if (name_type & 0x80) != 0 {
                    Decoder::error_i8_ptr(inner, c"name type if not varuint7".as_ptr());
                }
                let name_payload_len = Decoder::consume_u32v(inner, c"name payload length".as_ptr());
                if !Decoder::checkAvailable(inner, name_payload_len) {
                    break;
                }
                // Decode module name, ignore the rest.
                // Function and local names will be decoded when needed.
                if name_type == kModuleCode {
                    let name = consume_string_ITracer_ptr(
                        inner,
                        utf8_variant::kLossyUtf8,
                        c"module name".as_ptr(),
                        *ITracer_NoTrace.p(),
                    );
                    if Decoder::ok(inner) && validate_utf8(inner, name) {
                        (*(*this).module_.op_arrow()).name = name;
                    }
                } else {
                    Decoder::consume_bytes(inner, name_payload_len, c"name subsection payload".as_ptr());
                }
            }
        }
        // Skip the whole names section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeSourceMappingURLSection(this: *mut Self) {
        rt::local!(inner, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
            inner,
            (*this).base.start_,
            (*this).base.pc_,
            (*this).base.end_,
            (*this).base.buffer_offset_,
        );
        let _inner = rt::guard(inner);
        let url = consume_utf8_string(inner, c"module name".as_ptr(), (*this).tracer_);
        if Decoder::ok(inner)
            && (*__Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index(
                &raw mut (*(*this).module_.op_arrow()).debug_symbols,
                WasmDebugSymbols::SourceMap as usize,
            ))
            .type_
                == WasmDebugSymbols::None_
        {
            *__Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index(
                &raw mut (*(*this).module_.op_arrow()).debug_symbols,
                WasmDebugSymbols::SourceMap as usize,
            ) = WasmDebugSymbols { type_: WasmDebugSymbols::SourceMap, external_url: url };
        }
        Self::set_seen_unordered_section(this, kSourceMappingURLSectionCode);
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeExternalDebugInfoSection(this: *mut Self) {
        rt::local!(inner, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
            inner,
            (*this).base.start_,
            (*this).base.pc_,
            (*this).base.end_,
            (*this).base.buffer_offset_,
        );
        let _inner = rt::guard(inner);
        let url = consume_utf8_string(inner, c"external symbol file".as_ptr(), (*this).tracer_);
        if Decoder::ok(inner) {
            *__Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index(
                &raw mut (*(*this).module_.op_arrow()).debug_symbols,
                WasmDebugSymbols::ExternalDWARF as usize,
            ) = WasmDebugSymbols { type_: WasmDebugSymbols::ExternalDWARF, external_url: url };
            Self::set_seen_unordered_section(this, kExternalDebugInfoSectionCode);
        }
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeBuildIdSection(this: *mut Self) {
        rt::local!(inner, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
            inner,
            (*this).base.start_,
            (*this).base.pc_,
            (*this).base.end_,
            (*this).base.buffer_offset_,
        );
        let _inner = rt::guard(inner);
        let build_id = consume_string(inner, utf8_variant::kLossyUtf8, c"build_id".as_ptr());
        if Decoder::ok(inner) {
            (*(*this).module_.op_arrow()).build_id = build_id;
            Self::set_seen_unordered_section(this, kBuildIdSectionCode);
        }
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeInstTraceSection(this: *mut Self) {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c"DecodeInstTrace module+%d\n".as_ptr(),
                rt::va!(rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
            );
        }
        if !Self::has_seen_unordered_section(this, kInstTraceSectionCode) {
            Self::set_seen_unordered_section(this, kInstTraceSectionCode);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::local!(inner, Decoder);
            Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
                inner,
                (*this).base.start_,
                (*this).base.pc_,
                (*this).base.end_,
                (*this).base.buffer_offset_,
            );
            let _inner = rt::guard(inner);
            let mut inst_traces = vector_tuple_u32_u32_u32::new();
            let _inst_traces = rt::guard(&raw mut inst_traces);
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            // Keep track of the previous function index to validate the ordering.
            let mut last_func_idx: isize = -1;
            for _ in 0..func_count {
                let func_idx = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_idx as isize <= last_func_idx {
                    Decoder::errorf_u32(inner, c"Invalid function index: %d".as_ptr(), func_idx);
                    break;
                }
                last_func_idx = func_idx as isize;
                let num_traces = Decoder::consume_u32v(inner, c"number of trace marks".as_ptr());
                if FlagValues::trace_wasm_decoder.to_bool() {
                    PrintF(
                        c"DecodeInstTrace[%d] module+%d\n".as_ptr(),
                        rt::va!(func_idx, rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32),
                    );
                }
                // Keep track of the previous offset to validate the ordering.
                let mut last_func_off: isize = -1;
                for _ in 0..num_traces {
                    let func_off = Decoder::consume_u32v(inner, c"function offset".as_ptr());
                    let mark_size = Decoder::consume_u32v(inner, c"mark size".as_ptr());
                    let mut trace_mark_id: u32 = 0;
                    // Build the mark id from the individual bytes.
                    for k in 0..mark_size {
                        trace_mark_id |= (Decoder::consume_u8(inner, c"trace mark id".as_ptr()) as i32)
                            .wrapping_shl(k.wrapping_mul(8)) as u32;
                    }
                    if func_off as isize <= last_func_off {
                        Decoder::errorf_u32(inner, c"Invalid branch offset: %d".as_ptr(), func_off);
                        break;
                    }
                    last_func_off = func_off as isize;
                    if FlagValues::trace_wasm_decoder.to_bool() {
                        PrintF(
                            c"DecodeInstTrace[%d][%d] module+%d\n".as_ptr(),
                            rt::va!(func_idx, func_off, rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32),
                        );
                    }
                    // Store the function index, function offset, and mark id into a
                    // temporary 3-tuple. This will later be translated to a module
                    // offset and  mark id.
                    let mark_tuple =
                        tuple_u32_u32_u32::new_u32_ref_u32_ref_u32_ref_617(func_idx, func_off, trace_mark_id);
                    vector_tuple_u32_u32_u32::__Cr_push_back_T_7444b(&raw mut inst_traces, mark_tuple);
                }
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf_i32(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the traces for the module.
            if Decoder::ok(inner) {
                vector_tuple_u32_u32_u32::__Cr_op_assign_T_3184f(&raw mut (*this).inst_traces_, &raw mut inst_traces);
            }
        }
        // Skip the whole instruction trace section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeBranchHintsSection(this: *mut Self) {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c"DecodeBranchHints module+%d\n".as_ptr(),
                rt::va!(rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
            );
        }
        // Per spec, code metadata sections must precede the Code section. Enforcing
        // this is also required for thread safety during streaming compilation,
        // where background workers read hints concurrently once the Code section
        // starts.
        if !Self::has_seen_unordered_section(this, kBranchHintsSectionCode)
            && (*this).next_ordered_section_ as i32 <= kCodeSectionCode as i32
        {
            WasmDetectedFeatures::add_branch_hinting((*this).detected_features_);
            Self::set_seen_unordered_section(this, kBranchHintsSectionCode);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::local!(inner, Decoder);
            Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
                inner,
                (*this).base.start_,
                (*this).base.pc_,
                (*this).base.end_,
                (*this).base.buffer_offset_,
            );
            let _inner = rt::guard(inner);
            let mut branch_hints = BranchHintInfo::new();
            let _branch_hints = rt::guard(&raw mut branch_hints);
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            // Keep track of the previous function index to validate the ordering
            let mut last_func_idx: isize = -1;
            for _ in 0..func_count {
                let mut func_idx = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_idx as isize <= last_func_idx {
                    Decoder::errorf_u32(inner, c"Invalid function index: %d".as_ptr(), func_idx);
                    break;
                }
                last_func_idx = func_idx as isize;
                let num_hints = Decoder::consume_u32v(inner, c"number of hints".as_ptr());
                let mut func_branch_hints = BranchHintMap::new();
                let _func_branch_hints = rt::guard(&raw mut func_branch_hints);
                if FlagValues::trace_wasm_decoder.to_bool() {
                    PrintF(
                        c"DecodeBranchHints[%d] module+%d\n".as_ptr(),
                        rt::va!(func_idx, rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32),
                    );
                }
                // Keep track of the previous branch offset to validate the ordering
                let mut last_br_off: isize = -1;
                for _ in 0..num_hints {
                    let br_off = Decoder::consume_u32v(inner, c"branch instruction offset".as_ptr());
                    if br_off as isize <= last_br_off {
                        Decoder::errorf_u32(inner, c"Invalid branch offset: %d".as_ptr(), br_off);
                        break;
                    }
                    last_br_off = br_off as isize;
                    let data_size = Decoder::consume_u32v(inner, c"data size".as_ptr());
                    if data_size != 1 {
                        Decoder::errorf_u32(inner, c"Invalid data size: %#x. Expected 1.".as_ptr(), data_size);
                        break;
                    }
                    let br_dir = Decoder::consume_u8(inner, c"branch direction".as_ptr()) as u32;
                    if FlagValues::trace_wasm_decoder.to_bool() {
                        PrintF(
                            c"DecodeBranchHints[%d][%d] module+%d\n".as_ptr(),
                            rt::va!(func_idx, br_off, rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32),
                        );
                    }
                    let hint: BranchHint;
                    match br_dir {
                        0 => {
                            hint = branch_hint::kFalse;
                        }
                        1 => {
                            hint = branch_hint::kTrue;
                        }
                        _ => {
                            hint = branch_hint::kNone;
                            Decoder::errorf_u32_u8_ptr(
                                inner,
                                Decoder::pc(inner),
                                c"Invalid branch hint %#x".as_ptr(),
                                br_dir,
                            );
                        }
                    }
                    if !Decoder::ok(inner) {
                        break;
                    }
                    BranchHintMap::insert(&raw mut func_branch_hints, br_off, hint);
                }
                if !Decoder::ok(inner) {
                    break;
                }
                BranchHintInfo::emplace_u32_ref_BranchHintMap(
                    &raw mut branch_hints,
                    &raw mut func_idx,
                    &raw mut func_branch_hints,
                );
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf_i32(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the hints for the module.
            if Decoder::ok(inner) {
                BranchHintInfo::op_assign(&raw mut (*(*this).module_.op_arrow()).branch_hints, &raw mut branch_hints);
            } else if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeBranchHints error: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(Decoder::error(inner)))),
                );
            }
        }
        // Skip the whole branch hints section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeCompilationPrioritySection(this: *mut Self) {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c"DecodeCompilationPriority module+%d\n".as_ptr(),
                rt::va!(rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
            );
        }
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see DecodeBranchHintsSection).
        if !Self::has_seen_unordered_section(this, kCompilationPrioritySectionCode)
            && (*this).next_ordered_section_ as i32 <= kCodeSectionCode as i32
        {
            WasmDetectedFeatures::add_compilation_hints((*this).detected_features_);
            Self::set_seen_unordered_section(this, kCompilationPrioritySectionCode);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::local!(inner, Decoder);
            Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
                inner,
                (*this).base.start_,
                (*this).base.pc_,
                (*this).base.end_,
                (*this).base.buffer_offset_,
            );
            let _inner = rt::guard(inner);
            rt::local!(compilation_priorities, CompilationPriorities);
            CompilationPriorities::ctor(compilation_priorities);
            let _compilation_priorities = rt::guard(compilation_priorities);
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let mut func_index = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_index as isize <= last_func_index {
                    Decoder::error_i8_ptr(inner, c"out of order functions".as_ptr());
                    break;
                }
                last_func_index = func_index as isize;
                let byte_offset = Decoder::consume_u32v(inner, c"byte offset".as_ptr());
                if byte_offset != 0 {
                    Decoder::error_i8_ptr(inner, c"byte offset has to be 0 (function level only)".as_ptr());
                    break;
                }
                let hint_length = Decoder::consume_u32v(inner, c"hint length".as_ptr());
                let pc_after_hint_length = Decoder::pc(inner);
                let compilation_priority = Decoder::consume_u32v(inner, c"compilation priority".as_ptr());
                if (hint_length as isize) < rt::ptr_diff(Decoder::pc(inner), pc_after_hint_length) {
                    Decoder::error_i8_ptr(inner, c"Compilation priority longer than declared hint length".as_ptr());
                    break;
                }
                let mut optimization_priority = kOptimizationPriorityNotSpecifiedSentinel;
                // If we exhausted the declared hint length, do not parse optimization
                // priority.
                if hint_length as isize > rt::ptr_diff(Decoder::pc(inner), pc_after_hint_length) {
                    let parsed_priority = Decoder::consume_u32v(inner, c"optimization priority".as_ptr());
                    if parsed_priority as i32 > kOptimizationPriorityExecutedOnceSentinel {
                        Decoder::error_i8_ptr(inner, c"Optimization priority too large".as_ptr());
                        break;
                    }
                    optimization_priority = parsed_priority as i32;
                    if (hint_length as isize) < rt::ptr_diff(Decoder::pc(inner), pc_after_hint_length) {
                        Decoder::error_i8_ptr(inner, c"Optimization priority overflows declared hint length".as_ptr());
                        break;
                    }
                }
                // Ignore remaining hint bytes.
                Decoder::consume_bytes(
                    inner,
                    hint_length.wrapping_sub(rt::ptr_diff(Decoder::pc(inner), pc_after_hint_length) as u32),
                    c"skip".as_ptr(),
                );
                if !Decoder::ok(inner) {
                    break;
                }
                CompilationPriorities::emplace(
                    compilation_priorities,
                    &raw mut func_index,
                    &mut CompilationPriority { compilation_priority, optimization_priority },
                );
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf_i32(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the compilation priority hints for the
            // module.
            if Decoder::ok(inner) {
                CompilationPriorities::__Cr_op_assign_T_7276d(
                    &raw mut (*(*this).module_.op_arrow()).compilation_priorities,
                    compilation_priorities,
                );
            } else if FlagValues::trace_wasm_decoder.to_bool() || (*v8_flags.p()).trace_wasm_compilation_hints.to_bool()
            {
                PrintF(
                    c"DecodeCompilationPriority error, offset %d: %s\n".as_ptr(),
                    rt::va!(
                        WasmError::offset(Decoder::error(inner)),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(Decoder::error(inner)))
                    ),
                );
            }
        }
        // Skip the whole compilation priority section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeInstructionFrequenciesSection(this: *mut Self) {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c"DecodeInstructionFrequencies module+%d\n".as_ptr(),
                rt::va!(rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
            );
        }
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see DecodeBranchHintsSection).
        if !Self::has_seen_unordered_section(this, kInstFrequenciesSectionCode)
            && (*this).next_ordered_section_ as i32 <= kCodeSectionCode as i32
        {
            WasmDetectedFeatures::add_compilation_hints((*this).detected_features_);
            Self::set_seen_unordered_section(this, kInstFrequenciesSectionCode);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::local!(inner, Decoder);
            Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
                inner,
                (*this).base.start_,
                (*this).base.pc_,
                (*this).base.end_,
                (*this).base.buffer_offset_,
            );
            let _inner = rt::guard(inner);
            rt::local!(frequencies, map_u32_vector_pair_u32_u8);
            map_u32_vector_pair_u32_u8::ctor(frequencies);
            let _frequencies = rt::guard(frequencies);
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let func_index = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_index as isize <= last_func_index {
                    Decoder::error_i8_ptr(inner, c"out of order functions".as_ptr());
                    break;
                }
                last_func_index = func_index as isize;
                let mut last_byte_offset: isize = -1;
                let hints_count = Decoder::consume_u32v(inner, c"hints count".as_ptr());
                for _ in 0..hints_count {
                    let byte_offset = Decoder::consume_u32v(inner, c"byte offset".as_ptr());
                    if byte_offset as isize <= last_byte_offset {
                        Decoder::error_i8_ptr(inner, c"out of order hints".as_ptr());
                        break;
                    }
                    last_byte_offset = byte_offset as isize;
                    let hint_length = Decoder::consume_u32v(inner, c"hint length".as_ptr());
                    if hint_length == 0 {
                        Decoder::error_i8_ptr(inner, c"hint length must be larger than 0".as_ptr());
                        break;
                    }
                    let frequency = Decoder::consume_u8(inner, c"frequency".as_ptr());
                    if !(frequency <= 64 || frequency == 127) {
                        Decoder::error_i8_ptr(inner, c"invalid frequency".as_ptr());
                        break;
                    }
                    // Skip remaining hint bytes.
                    if hint_length > 1 {
                        Decoder::consume_bytes(inner, hint_length.wrapping_sub(1), c"skip".as_ptr());
                    }
                    vector_pair_u32_u8::__Cr_emplace_back_T_T_1091_e37cb(
                        map_u32_vector_pair_u32_u8::__Cr_op_index_u32_ref_5a7e3(frequencies, &raw const func_index),
                        byte_offset,
                        frequency,
                    );
                }
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf_i32(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the instruction-frequency hints for the
            // module.
            if Decoder::ok(inner) {
                map_u32_vector_pair_u32_u8::op_assign_map_u32_vector_pair_u32_u8_ref(
                    &raw mut (*(*this).module_.op_arrow()).instruction_frequencies,
                    frequencies,
                );
            } else if FlagValues::trace_wasm_decoder.to_bool() || (*v8_flags.p()).trace_wasm_compilation_hints.to_bool()
            {
                PrintF(
                    c"DecodeInstructionFrequencies error, offset %d: %s\n".as_ptr(),
                    rt::va!(
                        WasmError::offset(Decoder::error(inner)),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(Decoder::error(inner)))
                    ),
                );
            }
        }
        // Skip the whole instruction frequencies section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeCallTargetsSection(this: *mut Self) {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c"DecodeCallTargets module+%d\n".as_ptr(),
                rt::va!(rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
            );
        }
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see DecodeBranchHintsSection).
        if !Self::has_seen_unordered_section(this, kCallTargetsSectionCode)
            && (*this).next_ordered_section_ as i32 <= kCodeSectionCode as i32
        {
            WasmDetectedFeatures::add_compilation_hints((*this).detected_features_);
            Self::set_seen_unordered_section(this, kCallTargetsSectionCode);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::local!(inner, Decoder);
            Decoder::ctor_u8_ptr_u8_ptr_u8_ptr_u32(
                inner,
                (*this).base.start_,
                (*this).base.pc_,
                (*this).base.end_,
                (*this).base.buffer_offset_,
            );
            let _inner = rt::guard(inner);
            rt::local!(call_targets, map_u32_8547);
            map_u32_8547::ctor(call_targets);
            let _call_targets = rt::guard(call_targets);
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let func_index = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_index as isize <= last_func_index {
                    Decoder::error_i8_ptr(inner, c"out of order functions".as_ptr());
                    break;
                }
                last_func_index = func_index as isize;
                let mut last_byte_offset: isize = -1;
                let hints_count = Decoder::consume_u32v(inner, c"hints count".as_ptr());
                for _ in 0..hints_count {
                    let byte_offset = Decoder::consume_u32v(inner, c"byte offset".as_ptr());
                    if byte_offset as isize <= last_byte_offset {
                        Decoder::error_i8_ptr(inner, c"out of order hints".as_ptr());
                        break;
                    }
                    last_byte_offset = byte_offset as isize;
                    let mut hint_length = Decoder::consume_u32v(inner, c"hint length".as_ptr());
                    if hint_length == 0 {
                        Decoder::error_i8_ptr(inner, c"hint length must be greater than 0".as_ptr());
                        break;
                    }
                    rt::local!(call_targets_for_offset, CallTargetVector);
                    CallTargetVector::ctor::<{ base_kInlineSize_b0ac7 }>(call_targets_for_offset);
                    let _call_targets_for_offset = rt::guard(call_targets_for_offset);
                    while hint_length > 0 {
                        let mut parts =
                            Decoder::read_u32v_FullValidationTag(inner, Decoder::pc(inner), c"function index".as_ptr());
                        let function_index = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
                        let function_index_length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
                        if Decoder::failed(inner) {
                            break;
                        }
                        if *function_index_length > hint_length {
                            Decoder::error_i8_ptr(inner, c"function length overflows declared hint length".as_ptr());
                            break;
                        }
                        hint_length = hint_length.wrapping_sub(*function_index_length);
                        Decoder::consume_bytes(inner, *function_index_length, c"skip".as_ptr());
                        let mut parts_2 =
                            Decoder::read_u32v_FullValidationTag(inner, Decoder::pc(inner), c"call frequency".as_ptr());
                        let call_frequency = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_2);
                        let call_frequency_length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts_2);
                        if Decoder::failed(inner) {
                            break;
                        }
                        if *call_frequency_length > hint_length {
                            Decoder::error_i8_ptr(inner, c"call frequency overflows declared hint length".as_ptr());
                            break;
                        }
                        if *call_frequency > 100 {
                            Decoder::error_i8_ptr(inner, c"invalid call frequency percentage".as_ptr());
                            break;
                        }
                        hint_length = hint_length.wrapping_sub(*call_frequency_length);
                        Decoder::consume_bytes(inner, *call_frequency_length, c"skip".as_ptr());
                        CallTargetVector::emplace_back_u32_ref(call_targets_for_offset, function_index, call_frequency);
                    }
                    if Decoder::failed(inner) {
                        break;
                    }
                    let mut sum_of_percentages: u32 = 0;
                    for call_target in rt::each(
                        CallTargetVector::begin(call_targets_for_offset),
                        CallTargetVector::end(call_targets_for_offset),
                    ) {
                        sum_of_percentages = sum_of_percentages.wrapping_add((*call_target).call_frequency_percent);
                    }
                    if sum_of_percentages > 100 {
                        Decoder::error_i8_ptr(inner, c"percentages must sum to at most 100".as_ptr());
                        break;
                    }
                    vector_pair_u32_CallTargetVector::emplace_back_u32_ref_CallTargetVector_ref(
                        map_u32_8547::__Cr_op_index_u32_ref_5a7e3(call_targets, &raw const func_index),
                        byte_offset,
                        call_targets_for_offset,
                    );
                }
                if Decoder::failed(inner) {
                    break;
                }
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf_i32(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the call-target hints for the module.
            if Decoder::ok(inner) {
                map_u32_8547::op_assign_map_u32_8547_ref(
                    &raw mut (*(*this).module_.op_arrow()).call_targets,
                    call_targets,
                );
            } else if FlagValues::trace_wasm_decoder.to_bool() || (*v8_flags.p()).trace_wasm_compilation_hints.to_bool()
            {
                PrintF(
                    c"DecodeCallTargets error, offset %d: %s\n".as_ptr(),
                    rt::va!(
                        WasmError::offset(Decoder::error(inner)),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(Decoder::error(inner)))
                    ),
                );
            }
        }
        // Skip the whole call-targets section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn DecodeDataCountSection(this: *mut Self) {
        (*(*this).module_.op_arrow()).num_declared_data_segments =
            Self::consume_count(this, c"data segments count".as_ptr(), kV8MaxWasmDataSegments);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLineIfNonEmpty)((*this).tracer_);
        }
    }

    #[inline]
    pub unsafe fn DecodeTagSection(this: *mut Self) {
        let tag_count = Self::consume_count(this, c"tag count".as_ptr(), kV8MaxWasmTags);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < tag_count {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeTag[%d] module+%d\n".as_ptr(),
                    rt::va!(i, rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
                );
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).TagOffset)(
                    (*this).tracer_,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let mut tag_sig: *const Signature<ValueType> = std::ptr::null::<Signature<ValueType>>();
            Self::consume_exception_attribute(this); // Attribute ignored for now.
            let sig_index = Self::consume_tag_sig_index(this, (*this).module_.get(), &raw mut tag_sig);
            vector_WasmTag::emplace_back_FunctionSig_ptr_ref(
                &raw mut (*(*this).module_.op_arrow()).tags,
                tag_sig,
                sig_index,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn DecodeStringRefSection(this: *mut Self) {
        let deferred = Self::consume_count(this, c"deferred string literal count".as_ptr(), kV8MaxWasmStringLiterals);
        if deferred != 0 {
            Decoder::errorf_u32_u8_ptr(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"Invalid deferred string literal count %u (expected 0)".as_ptr(),
                deferred,
            );
        }
        let immediate = Self::consume_count(
            this,
            c"string literal count".as_ptr(),
            kV8MaxWasmStringLiterals.wrapping_sub(deferred as usize),
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < immediate {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"DecodeStringLiteral[%d] module+%d\n".as_ptr(),
                    rt::va!(i, rt::ptr_diff((*this).base.pc_, (*this).base.start_) as i32),
                );
            }
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).StringOffset)(
                    (*this).tracer_,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            // TODO(12868): Throw if the string's utf-16 length > String::kMaxLength.
            let pos = consume_string_ITracer_ptr(
                this as *mut Decoder,
                utf8_variant::kWtf8,
                c"string literal".as_ptr(),
                (*this).tracer_,
            );
            vector_WasmStringRefLiteral::emplace_back_WireBytesRef_ref(
                &raw mut (*(*this).module_.op_arrow()).stringref_literals,
                pos,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn CheckMismatchedCounts(this: *mut Self) -> bool {
        // The declared vs. defined function count is normally checked when
        // decoding the code section, but we have to check it here too in case the
        // code section is absent.
        if (*(*this).module_.op_arrow()).num_declared_functions != 0 {
            // We know that the code section has been decoded if the first
            // non-imported function has its code set.
            if !(*vector_WasmFunction::op_index(
                &raw mut (*(*this).module_.op_arrow()).functions,
                (*(*this).module_.op_arrow()).num_imported_functions as usize,
            ))
            .code
            .is_set()
            {
                Decoder::errorf_u32_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"function count is %u, but code section is absent".as_ptr(),
                    (*(*this).module_.op_arrow()).num_declared_functions,
                );
                return false;
            }
        }
        // Perform a similar check for the DataCount and Data sections, where data
        // segments are declared but the Data section is absent.
        if !Self::CheckDataSegmentsCount(
            this,
            vector_WasmDataSegment::size(&raw const (*(*this).module_.op_arrow()).data_segments) as u32,
        ) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn FinishDecoding(ret: *mut Result_<shared_ptr<WasmModule>>, this: *mut Self) {
        if Decoder::ok(this as *const Decoder) && Self::CheckMismatchedCounts(this) {
            // We calculate the global offsets here, because there may not be a
            // global section and code section that would have triggered the
            // calculation before. Even without the globals section the calculation
            // is needed because globals can also be defined in the import section.
            Self::CalculateGlobalOffsets(this, (*this).module_.get());
        }
        if (*(*this).module_.op_arrow()).has_shared_part {
            WasmDetectedFeatures::add_shared((*this).detected_features_);
        }
        Decoder::toResult_00c8(ret, this as *mut Decoder, &raw const (*this).module_);
    }

    /// Decodes an entire module.
    #[inline]
    pub unsafe fn DecodeModule(ret: *mut Result_<shared_ptr<WasmModule>>, this: *mut Self, validate_functions: bool) {
        // Keep a reference to the wire bytes, in case this decoder gets reset on
        // error.
        let wire_bytes = base_Vector_d161b::<u8>::new_T_usize(
            (*this).base.start_,
            rt::ptr_diff((*this).base.end_, (*this).base.start_) as usize,
        );
        let max_size = max_module_size();
        if wire_bytes.size() > max_size {
            {
                rt::temp!(t_1, WasmError);
                WasmError::ctor_u32_i8_ptr(
                    t_1.p(),
                    0,
                    c"size > maximum module size (%zu): %zu".as_ptr(),
                    rt::va!(max_size, wire_bytes.size()),
                );
                Result_::<shared_ptr<WasmModule>>::wasm_ctor_WasmError_9a80f(ret, t_1.live());
            }
            return;
        }
        Self::DecodeModuleHeader(this, wire_bytes);
        if Decoder::failed(this as *const Decoder) {
            {
                let mut t_3: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                rt::temp!(t_2, Result_<*mut rt::c_void>);
                Decoder::toResult_mutrtcvoid_mutrtcvoid(t_2.p(), this as *mut Decoder, &raw mut t_3);
                Result_::<*mut rt::c_void>::to_Result__shared_ptr_WasmModule_shared_ptr_WasmModule(ret, t_2.live());
            }
            return;
        }
        rt::local!(section_iterator_decoder, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u32(
            section_iterator_decoder,
            (*this).base.start_.offset(ModuleDecoderImpl_DecodeModule_kWasmHeaderSize as isize),
            (*this).base.end_,
            ModuleDecoderImpl_DecodeModule_kWasmHeaderSize,
        );
        let _section_iterator_decoder = rt::guard(section_iterator_decoder);
        let mut section_iter = WasmSectionIterator::new(section_iterator_decoder, (*this).tracer_);
        while Decoder::ok(this as *const Decoder) {
            if WasmSectionIterator::section_code(&raw const section_iter) != kUnknownSectionCode {
                let offset =
                    rt::ptr_diff(WasmSectionIterator::payload(&raw const section_iter).begin(), wire_bytes.begin())
                        as u32;
                Self::DecodeSection(
                    this,
                    WasmSectionIterator::section_code(&raw const section_iter),
                    WasmSectionIterator::payload(&raw const section_iter),
                    offset,
                );
                if !Decoder::ok(this as *const Decoder) {
                    break;
                }
            }
            if !WasmSectionIterator::more(&raw const section_iter) {
                break;
            }
            WasmSectionIterator::advance(&raw mut section_iter, true);
        }
        // Check for module structure errors before validating function bodies, to
        // produce consistent error message independent of whether validation
        // happens here or later.
        if Decoder::failed(section_iterator_decoder) {
            {
                let mut t_5: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                rt::temp!(t_4, Result_<*mut rt::c_void>);
                Decoder::toResult_mutrtcvoid_mutrtcvoid(t_4.p(), section_iterator_decoder, &raw mut t_5);
                Result_::<*mut rt::c_void>::to_Result__shared_ptr_WasmModule_shared_ptr_WasmModule(ret, t_4.live());
            }
            return;
        }
        Self::FinishDecoding(ret, this);
        let _result = rt::guard(ret);
        if !Result_::<shared_ptr<WasmModule>>::failed(ret) && validate_functions {
            {
                rt::local!(validation_error, WasmError);
                ValidateFunctions(
                    validation_error,
                    (*this).module_.get(),
                    (*this).enabled_features_,
                    wire_bytes,
                    (*this).detected_features_,
                );
                let _validation_error = rt::guard(validation_error);
                if WasmError::to_bool(validation_error) {
                    {
                        rt::temp!(t_7, WasmError);
                        rt::temp!(t_6, Result_<shared_ptr<WasmModule>>);
                        Result_::<shared_ptr<WasmModule>>::wasm_ctor_WasmError_9a80f(t_6.p(), {
                            WasmError::wasm_ctor_WasmError_ref_ad0c7(t_7.p(), validation_error);
                            t_7.live()
                        });
                        Result_::<shared_ptr<WasmModule>>::op_assign(ret, t_6.live());
                    }
                }
            }
        }
        if FlagValues::dump_wasm_module.to_bool() {
            DumpModule(wire_bytes, Result_::<shared_ptr<WasmModule>>::ok(ret));
        }
        core::mem::forget(_result);
    }
}

pub const ModuleDecoderImpl_DecodeModule_kWasmHeaderSize: u32 = 8;

impl ModuleDecoderImpl {
    /// Decodes a single function signature at {start}.
    #[inline]
    pub unsafe fn DecodeFunctionSignatureForTesting(this: *mut Self, start: *const u8) -> *const Signature<ValueType> {
        (*this).base.pc_ = start;
        if !Self::expect_u8(this, c"type form".as_ptr(), kWasmFunctionTypeCode) {
            return std::ptr::null::<Signature<ValueType>>();
        }
        let result = Self::consume_sig(this);
        if Decoder::ok(this as *const Decoder) { result } else { std::ptr::null::<Signature<ValueType>>() }
    }

    /// Takes a module as parameter so that wasm-disassembler.cc can pass its own
    /// module.
    #[inline]
    pub unsafe fn consume_element_segment_entry(
        this: *mut Self,
        module: *mut WasmModule,
        segment: *const WasmElemSegment,
    ) -> ConstantExpression {
        if (*segment).element_type == WasmElemSegment::kExpressionElements {
            Self::consume_init_expr(this, module, (*segment).type_, std::ptr::null_mut::<bool>())
        } else {
            ConstantExpression::RefFunc(Self::consume_element_func_index(this, module, (*segment).type_))
        }
    }

    #[inline]
    pub unsafe fn shared_module(this: *const Self) -> *const shared_ptr<WasmModule> { &raw const (*this).module_ }

    #[inline]
    pub unsafe fn has_seen_unordered_section(this: *mut Self, section_code: SectionCode) -> bool {
        ((*this).seen_unordered_sections_ & 1i32.wrapping_shl(section_code as u32) as u32) != 0
    }

    #[inline]
    pub unsafe fn set_seen_unordered_section(this: *mut Self, section_code: SectionCode) {
        (*this).seen_unordered_sections_ |= 1i32.wrapping_shl(section_code as u32) as u32;
    }

    /// Calculate individual global offsets and total size of globals table. This
    /// function should be called after all globals have been defined, which is
    /// after the import section and the global section, but before the global
    /// offsets are accessed, e.g. by the function compilers. The moment when this
    /// function should be called is not well-defined, as the global section may
    /// not exist. Therefore this function is called multiple times.
    #[inline]
    pub unsafe fn CalculateGlobalOffsets(this: *mut Self, module: *mut WasmModule) {
        if vector_WasmGlobal::empty(&raw const (*module).globals)
            || (*module).untagged_globals_buffer_size != 0
            || (*module).tagged_globals_buffer_size != 0
        {
            // This function has already been executed before, so we don't have to
            // execute it again.
            return;
        }
        let mut untagged_index: u32 = 0;
        let mut tagged_index: u32 = 0;
        let mut num_imported_mutable_globals: u32 = 0;
        for global in rt::each(
            vector_WasmGlobal::begin(&raw mut (*module).globals).__i_,
            vector_WasmGlobal::end(&raw mut (*module).globals).__i_,
        ) {
            if (*global).mutability && (*global).imported {
                (*global).mutable_imported_global_index = num_imported_mutable_globals;
                num_imported_mutable_globals = num_imported_mutable_globals.wrapping_add(1);
            } else if (*global).type_.base.is_ref() {
                *(*global).index_in_buffer() = tagged_index;
                // All entries in the tagged_globals_buffer have size 1.
                tagged_index = tagged_index.wrapping_add(1);
            } else {
                let size = (*global).type_.base.value_kind_size() as i32;
                untagged_index =
                    ((untagged_index as i32).wrapping_add(size).wrapping_sub(1) & !size.wrapping_sub(1)) as u32; // align
                *(*global).index_in_buffer() = untagged_index;
                untagged_index = untagged_index.wrapping_add(size as u32);
            }
        }
        (*module).untagged_globals_buffer_size = untagged_index;
        (*module).tagged_globals_buffer_size = tagged_index;
    }

    #[inline]
    pub unsafe fn consume_sig_index(
        this: *mut Self,
        module: *mut WasmModule,
        sig: *mut *const Signature<ValueType>,
    ) -> ModuleTypeIndex {
        let pos = (*this).base.pc_;
        let sig_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"signature index".as_ptr()) },
        };
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)(
                (*this).tracer_,
                pos,
                rt::ptr_diff((*this).base.pc_, pos) as u32,
            );
        }
        if !WasmModule::has_signature(module, sig_index) {
            Decoder::errorf_u32_i32_u8_ptr(
                this as *mut Decoder,
                pos,
                c"no signature at index %u (%d types)".as_ptr(),
                sig_index.base.index,
                vector_TypeDefinition::size(&raw const (*module).types) as i32,
            );
            *sig = std::ptr::null::<Signature<ValueType>>();
            return ModuleTypeIndex { base: TypeIndex { index: 0 } };
        }
        *sig = WasmModule::signature(module, sig_index);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_7)((*this).tracer_, *sig);
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        sig_index
    }

    #[inline]
    pub unsafe fn consume_tag_sig_index(
        this: *mut Self,
        module: *mut WasmModule,
        sig: *mut *const Signature<ValueType>,
    ) -> ModuleTypeIndex {
        let pos = (*this).base.pc_;
        let sig_index = Self::consume_sig_index(this, module, sig);
        if !(*this).enabled_features_.has_wasmfx()
            && !(*sig).is_null()
            && Signature::<ValueType>::return_count(*sig) != 0
        {
            Decoder::errorf_ModuleTypeIndex_u8_ptr(
                this as *mut Decoder,
                pos,
                c"tag signature %u has non-void return".as_ptr(),
                sig_index,
            );
            *sig = std::ptr::null::<Signature<ValueType>>();
            return ModuleTypeIndex { base: TypeIndex { index: 0 } };
        }
        sig_index
    }

    #[inline]
    pub unsafe fn consume_count(this: *mut Self, name: *const i8, maximum: usize) -> u32 {
        let p = (*this).base.pc_;
        let count = Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, name, (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, count);
            if count == 1 {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
            } else {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
        }
        if count as usize > maximum {
            Decoder::errorf_const_i8_ptr_u32_usize_u8_ptr(
                this as *mut Decoder,
                p,
                c"%s of %u exceeds internal limit of %zu".as_ptr(),
                name,
                count,
                maximum,
            );
            return 0;
        }
        count
    }

    #[inline]
    pub unsafe fn consume_func_index(this: *mut Self, module: *mut WasmModule, func: *mut *mut WasmFunction) -> u32 {
        Self::consume_index::<WasmFunction>(this, c"function".as_ptr(), &raw mut (*module).functions, func)
    }

    #[inline]
    pub unsafe fn consume_global_index(this: *mut Self, module: *mut WasmModule, global: *mut *mut WasmGlobal) -> u32 {
        Self::consume_index::<WasmGlobal>(this, c"global".as_ptr(), &raw mut (*module).globals, global)
    }

    #[inline]
    pub unsafe fn consume_table_index(this: *mut Self, module: *mut WasmModule, table: *mut *mut WasmTable) -> u32 {
        Self::consume_index::<WasmTable>(this, c"table".as_ptr(), &raw mut (*module).tables, table)
    }

    #[inline]
    pub unsafe fn consume_tag_index(this: *mut Self, module: *mut WasmModule, tag: *mut *mut WasmTag) -> u32 {
        Self::consume_index::<WasmTag>(this, c"tag".as_ptr(), &raw mut (*module).tags, tag)
    }

    #[inline]
    pub unsafe fn consume_index<T: Copy>(
        this: *mut Self,
        name: *const i8,
        vector: *mut __Cr_vector_a38e9<T, allocator<T>>,
        ptr: *mut *mut T,
    ) -> u32 {
        let pos = (*this).base.pc_;
        let index = Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"index".as_ptr(), (*this).tracer_);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, index);
        }
        if index as usize >= __Cr_vector_a38e9::<T, allocator<T>>::size(vector) {
            Decoder::errorf_const_i8_ptr_u32_1b98(
                this as *mut Decoder,
                pos,
                c"%s index %u out of bounds (%d entr%s)".as_ptr(),
                name,
                index,
                __Cr_vector_a38e9::<T, allocator<T>>::size(vector) as i32,
                if __Cr_vector_a38e9::<T, allocator<T>>::size(vector) == 1 { c"y".as_ptr() } else { c"ies".as_ptr() },
            );
            *ptr = std::ptr::null_mut::<T>();
            return 0;
        }
        *ptr = __Cr_vector_a38e9::<T, allocator<T>>::op_index(vector, index as usize);
        index
    }
}

/// The limits byte structure is used for memories and tables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl_LimitsByte {
    pub flags: u8,
}

impl ModuleDecoderImpl_LimitsByte {
    /// Flags 0..7 are valid (3 bits).
    #[inline]
    pub unsafe fn is_valid(self) -> bool { (self.flags as i32 & !7) == 0 }

    #[inline]
    pub unsafe fn has_maximum(self) -> bool { (self.flags & 1) != 0 }

    #[inline]
    pub unsafe fn is_shared(self) -> StrongAlias<SharedFlagTag, bool> {
        if (self.flags & 2) != 0 {
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)
        } else {
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)
        }
    }

    #[inline]
    pub unsafe fn is_64bit(self) -> bool { (self.flags & 4) != 0 }

    #[inline]
    pub unsafe fn address_type(self) -> AddressType {
        if self.is_64bit() { address_type::kI64 } else { address_type::kI32 }
    }
}

pub type ModuleDecoderImpl_LimitsByteType = u32;
impl ModuleDecoderImpl {
    pub const kMemory: ModuleDecoderImpl_LimitsByteType = 0;
    pub const kTable: ModuleDecoderImpl_LimitsByteType = 1;

    #[inline]
    pub unsafe fn consume_limits_byte_0(this: *mut Self) -> ModuleDecoderImpl_LimitsByte {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)((*this).tracer_, (*this).base.pc_, 1);
        }
        let limits = ModuleDecoderImpl_LimitsByte {
            flags: Decoder::consume_u8(
                this as *mut Decoder,
                if 0 == Self::kMemory { c"memory limits flags".as_ptr() } else { c"table limits flags".as_ptr() },
            ),
        };
        if !limits.is_valid() {
            Decoder::errorf_const_i8_ptr_u8_u8_ptr(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid %s limits flags 0x%x".as_ptr(),
                if 0 == Self::kMemory { c"memory".as_ptr() } else { c"table".as_ptr() },
                limits.flags,
            );
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&limits.is_shared()) {
            // V8 does not support shared memory without a maximum.
            if !limits.has_maximum() {
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"shared memory must have a maximum defined".as_ptr(),
                );
            }
            // TODO(42204563): Implement proper handling of shared memories when
            // Shared Everything is enabled.
        }
        if !(*this).tracer_.is_null() {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&limits.is_shared()) {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c" shared".as_ptr(),
                );
            }
            if limits.is_64bit() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    if 0 == Self::kMemory { c" mem64".as_ptr() } else { c" table64".as_ptr() },
                );
            }
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                if limits.has_maximum() { c" with maximum".as_ptr() } else { c" no maximum".as_ptr() },
            );
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        limits
    }

    #[inline]
    pub unsafe fn consume_limits_byte_1(this: *mut Self) -> ModuleDecoderImpl_LimitsByte {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)((*this).tracer_, (*this).base.pc_, 1);
        }
        let limits = ModuleDecoderImpl_LimitsByte {
            flags: Decoder::consume_u8(
                this as *mut Decoder,
                if 1 == Self::kMemory { c"memory limits flags".as_ptr() } else { c"table limits flags".as_ptr() },
            ),
        };
        if !limits.is_valid() {
            Decoder::errorf_const_i8_ptr_u8_u8_ptr(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid %s limits flags 0x%x".as_ptr(),
                if 1 == Self::kMemory { c"memory".as_ptr() } else { c"table".as_ptr() },
                limits.flags,
            );
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&limits.is_shared()) {
            if !(*this).enabled_features_.has_shared() {
                // table
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"invalid table limits flags".as_ptr(),
                );
            } else {
                // TODO(42204563): Support shared tables.
                Decoder::error_u8_ptr(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"shared tables are not supported yet".as_ptr(),
                );
            }
        }
        if !(*this).tracer_.is_null() {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&limits.is_shared()) {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c" shared".as_ptr(),
                );
            }
            if limits.is_64bit() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    if 1 == Self::kMemory { c" mem64".as_ptr() } else { c" table64".as_ptr() },
                );
            }
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                if limits.has_maximum() { c" with maximum".as_ptr() } else { c" no maximum".as_ptr() },
            );
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        limits
    }

    #[inline]
    pub unsafe fn consume_table_flags(this: *mut Self, table: *mut WasmTable) {
        let limits = Self::consume_limits_byte_1(this);
        (*table).has_maximum_size = limits.has_maximum();
        (*table).shared = limits.is_shared();
        (*table).address_type = limits.address_type();
        if WasmTable::is_table64(table) {
            WasmDetectedFeatures::add_memory64((*this).detected_features_);
        }
    }

    #[inline]
    pub unsafe fn consume_memory_flags(this: *mut Self, memory: *mut WasmMemory) {
        let limits = Self::consume_limits_byte_0(this);
        (*memory).has_maximum_pages = limits.has_maximum();
        (*memory).is_shared = limits.is_shared();
        (*memory).address_type = limits.address_type();
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*memory).is_shared) {
            WasmDetectedFeatures::add_shared_memory((*this).detected_features_);
        }
        if WasmMemory::is_memory64(memory) {
            WasmDetectedFeatures::add_memory64((*this).detected_features_);
        }
    }

    #[inline]
    pub unsafe fn consume_global_flags(this: *mut Self) -> pair_bool_SharedFlag {
        let flags = Decoder::consume_u8(this as *mut Decoder, c"global flags".as_ptr());
        if (flags as i32 & !3) != 0 {
            Decoder::errorf_u8_ptr_i8_ptr_T_330(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid global flags 0x%x".as_ptr(),
                flags,
            );
            return pair_bool_SharedFlag::__Cr_new_T_T_155_a811d(
                false,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        }
        let mutability = (flags & 1) != 0;
        let shared = (flags & 2) != 0;
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)((*this).tracer_, (*this).base.pc_.sub(1), 1); // The flags byte.
            if shared {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c" shared".as_ptr(),
                );
            }
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                if mutability { c" mutable".as_ptr() } else { c" immutable".as_ptr() },
            );
        }
        if shared && !(*this).enabled_features_.has_shared() {
            Decoder::errorf_u8_ptr_i8_ptr_T_330(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid global flags 0x%x".as_ptr(),
                flags,
            );
            return pair_bool_SharedFlag::__Cr_new_T_T_155_a811d(
                false,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        }
        if shared {
            // TODO(42204563): Support shared globals.
            Decoder::error_u8_ptr(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"shared globals are not supported yet".as_ptr(),
            );
            return pair_bool_SharedFlag::__Cr_new_T_T_155_a811d(
                false,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        }
        pair_bool_SharedFlag::__Cr_new_T_T_155_a811d(
            mutability,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_feac3(shared),
        )
    }
}

pub type ModuleDecoderImpl_ResizableLimitsType = bool;
impl ModuleDecoderImpl {
    pub const k32BitLimits: ModuleDecoderImpl_ResizableLimitsType = false;
    pub const k64BitLimits: ModuleDecoderImpl_ResizableLimitsType = true;

    #[inline]
    pub unsafe fn consume_resizable_limits(
        this: *mut Self,
        name: *const i8,
        units: *const i8,
        max_initial: u32,
        initial: *mut u32,
        has_maximum: bool,
        max_maximum: usize,
        maximum: *mut usize,
        type_: ModuleDecoderImpl_ResizableLimitsType,
    ) {
        let mut pos = Decoder::pc(this as *const Decoder);
        // Note that even if we read the values as 64-bit value, all V8 limits are
        // still within uint32_t range.
        let initial_64: usize = if type_ == Self::k64BitLimits {
            Decoder::consume_u64v(this as *mut Decoder, c"initial size".as_ptr(), (*this).tracer_)
        } else {
            Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"initial size".as_ptr(), (*this).tracer_) as usize
        };
        if initial_64 > max_initial as usize {
            Decoder::errorf_const_i8_ptr_513c(
                this as *mut Decoder,
                pos,
                c"initial %s size (%lu %s) is larger than implementation limit (%u %s)".as_ptr(),
                name,
                initial_64,
                units,
                max_initial,
                units,
            );
        }
        *initial = initial_64 as u32;
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, *initial);
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        if has_maximum {
            pos = Decoder::pc(this as *const Decoder);
            let maximum_64: usize = if type_ == Self::k64BitLimits {
                Decoder::consume_u64v(this as *mut Decoder, c"maximum size".as_ptr(), (*this).tracer_)
            } else {
                Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"maximum size".as_ptr(), (*this).tracer_)
                    as usize
            };
            if maximum_64 > max_maximum {
                Decoder::errorf_const_i8_ptr_2fe5(
                    this as *mut Decoder,
                    pos,
                    c"maximum %s size (%lu %s) is larger than implementation limit (%lu %s)".as_ptr(),
                    name,
                    maximum_64,
                    units,
                    max_maximum,
                    units,
                );
            }
            if maximum_64 < *initial as usize {
                Decoder::errorf_const_i8_ptr_513c(
                    this as *mut Decoder,
                    pos,
                    c"maximum %s size (%lu %s) is less than initial (%u %s)".as_ptr(),
                    name,
                    maximum_64,
                    units,
                    *initial,
                    units,
                );
            }
            *maximum = maximum_64;
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_4)((*this).tracer_, *maximum);
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
        } else {
            *maximum = max_initial as usize;
        }
    }

    /// Consumes a byte, and emits an error if it does not equal {expected}.
    #[inline]
    pub unsafe fn expect_u8(this: *mut Self, name: *const i8, expected: u8) -> bool {
        let pos = Decoder::pc(this as *const Decoder);
        let value = Decoder::consume_u8(this as *mut Decoder, name);
        if value != expected {
            Decoder::errorf_const_i8_ptr_u8_u8_u8_ptr(
                this as *mut Decoder,
                pos,
                c"expected %s 0x%02x, got 0x%02x".as_ptr(),
                name,
                expected,
                value,
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn consume_init_expr(
        this: *mut Self,
        mut module: *mut WasmModule,
        expected: ValueType,
        ends_with_struct_new: *mut bool,
    ) -> ConstantExpression {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLineIfNonEmpty)((*this).tracer_);
        }
        // To avoid initializing a {WasmFullDecoder} for the most common
        // expressions, we replicate their decoding and validation here. The
        // manually handled cases correspond to {ConstantExpression}'s kinds.
        // We need to make sure to check that the expression ends in {kExprEnd};
        // otherwise, it is just the first operand of a composite expression, and we
        // fall back to the default case.
        if !Decoder::more(this as *const Decoder) {
            Decoder::error_i8_ptr(this as *mut Decoder, c"Beyond end of code".as_ptr());
            return ConstantExpression::new();
        }
        match *Decoder::pc(this as *const Decoder) as WasmOpcode {
            kExprI32Const => {
                let mut parts = Decoder::read_i32v_FullValidationTag(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).add(1),
                    c"i32.const".as_ptr(),
                );
                let value = __Cr_get_T_610_8d36b::<i32, u32>(&raw mut parts);
                let length = __Cr_get_T_610_04e97::<i32, u32>(&raw mut parts);
                if Decoder::failed(this as *const Decoder) {
                    return ConstantExpression::new();
                }
                if Decoder::lookahead(this as *mut Decoder, 1u32.wrapping_add(*length) as i32, kExprEnd as u8) {
                    if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(kWasmI32.to_ValueType(), expected, module) {
                        {
                            rt::temp!(t_1, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            Decoder::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                                this as *mut Decoder,
                                Decoder::pc(this as *const Decoder).add(1),
                                c"type error in constant expression[0] (expected %s, got %s)".as_ptr(),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_1.p(), &raw const expected.base);
                                    t_1.live()
                                }),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_2.p(), kWasmI32_.p() as *const ValueTypeBase);
                                    t_2.live()
                                }),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    if !(*this).tracer_.is_null() {
                        ((**((*this).tracer_ as *const *const ITracer_vtable)).InitializerExpression)(
                            (*this).tracer_,
                            (*this).base.pc_,
                            (*this).base.pc_.offset(*length as isize).add(2),
                            rt::same_bytes(kWasmI32.to_ValueType()),
                        );
                    }
                    Decoder::consume_bytes(this as *mut Decoder, (*length).wrapping_add(2), c"skip".as_ptr());
                    return ConstantExpression::I32Const(*value);
                }
            }
            kExprRefFunc => {
                let mut parts_2 = Decoder::read_u32v_FullValidationTag(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).add(1),
                    c"ref.func".as_ptr(),
                );
                let index = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_2);
                let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts_2);
                if Decoder::failed(this as *const Decoder) {
                    return ConstantExpression::new();
                }
                if Decoder::lookahead(this as *mut Decoder, 1u32.wrapping_add(*length) as i32, kExprEnd as u8) {
                    if *index as usize >= vector_WasmFunction::size(&raw const (*module).functions) {
                        Decoder::errorf_u32_u8_ptr(
                            this as *mut Decoder,
                            Decoder::pc(this as *const Decoder).add(1),
                            c"function index %u out of bounds".as_ptr(),
                            *index,
                        );
                        return ConstantExpression::new();
                    }
                    let functype =
                        (*vector_WasmFunction::op_index(&raw mut (*module).functions, *index as usize)).sig_index;
                    let functype_is_shared = (*WasmModule::type_(module, functype)).is_shared;
                    let mut type_ =
                        ValueType::Ref_ModuleTypeIndex(functype, functype_is_shared, ref_type_kind::kFunction);
                    if (*this).enabled_features_.has_custom_descriptors()
                        && (*index >= (*module).num_imported_functions
                            || (*vector_WasmFunction::op_index(&raw mut (*module).functions, *index as usize)).exact)
                    {
                        type_ = type_.AsExact(kExact);
                    }
                    if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_, expected, module) {
                        {
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, basic_string<i8>);
                            Decoder::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                                this as *mut Decoder,
                                Decoder::pc(this as *const Decoder).add(1),
                                c"type error in constant expression[0] (expected %s, got %s)".as_ptr(),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_3.p(), &raw const expected.base);
                                    t_3.live()
                                }),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_4.p(), &raw const type_.base);
                                    t_4.live()
                                }),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    (*vector_WasmFunction::op_index(&raw mut (*module).functions, *index as usize)).declared = true;
                    if !(*this).tracer_.is_null() {
                        ((**((*this).tracer_ as *const *const ITracer_vtable)).InitializerExpression)(
                            (*this).tracer_,
                            (*this).base.pc_,
                            (*this).base.pc_.offset(*length as isize).add(2),
                            rt::same_bytes(type_),
                        );
                    }
                    Decoder::consume_bytes(this as *mut Decoder, (*length).wrapping_add(2), c"skip".as_ptr());
                    return ConstantExpression::RefFunc(*index);
                }
            }
            kExprRefNull => {
                let mut parts_3 = read_heap_type_FullValidationTag(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).add(1),
                    (*this).enabled_features_,
                    (*this).detected_features_,
                );
                let mut type_ = __Cr_get_T_610_8d36b::<HeapType, u32>(&raw mut parts_3);
                let length = __Cr_get_T_610_04e97::<HeapType, u32>(&raw mut parts_3);
                ValidateHeapType::<{ Decoder_FullValidationTag::validate }>(
                    this as *mut Decoder,
                    (*this).base.pc_,
                    module,
                    *type_,
                );
                if Decoder::failed(this as *const Decoder) {
                    return ConstantExpression::new();
                }
                Populate(type_, module);
                if Decoder::lookahead(this as *mut Decoder, 1u32.wrapping_add(*length) as i32, kExprEnd as u8) {
                    if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(ValueType::RefNull(*type_), expected, module) {
                        {
                            rt::temp!(t_5, basic_string<i8>);
                            let mut t_7 = rt::room!(ValueType);
                            rt::temp!(t_6, basic_string<i8>);
                            Decoder::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                                this as *mut Decoder,
                                Decoder::pc(this as *const Decoder).add(1),
                                c"type error in constant expression[0] (expected %s, got %s)".as_ptr(),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_5.p(), &raw const expected.base);
                                    t_5.live()
                                }),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_6.p(), {
                                        t_7 = ValueType::RefNull(*type_);
                                        &raw const t_7.base
                                    });
                                    t_6.live()
                                }),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    if !(*this).tracer_.is_null() {
                        ((**((*this).tracer_ as *const *const ITracer_vtable)).InitializerExpression)(
                            (*this).tracer_,
                            (*this).base.pc_,
                            (*this).base.pc_.offset(*length as isize).add(2),
                            rt::same_bytes(ValueType::RefNull(*type_)),
                        );
                    }
                    Decoder::consume_bytes(this as *mut Decoder, (*length).wrapping_add(2), c"skip".as_ptr());
                    return ConstantExpression::RefNull(*type_);
                }
            }
            _ => {}
        }
        let mut sig = rt::room!(FixedSizeSignature_ValueType_1);
        internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut sig, expected);
        let body = FunctionBody::new(
            &raw mut sig as *const Signature<ValueType>,
            Decoder::pc_offset(this as *const Decoder),
            (*this).base.pc_,
            (*this).base.end_,
        );
        let mut detected = WasmDetectedFeatures::new();
        let result: ConstantExpression;
        {
            // We need a scope for the decoder because its destructor resets some Zone
            // elements, which has to be done before we reset the Zone afterwards.
            rt::local!(decoder, WasmFullDecoder_a2bc);
            WasmFullDecoder_a2bc::ctor_WasmModule_ptr_ref_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was(
                decoder,
                &raw mut (*this).init_expr_zone_,
                module,
                (*this).enabled_features_,
                &raw mut detected,
                &raw const body,
                &raw mut module,
            );
            let _decoder = rt::guard(decoder);
            let offset = Decoder::pc_offset(this as *const Decoder);
            WasmFullDecoder_a2bc::wasm_DecodeFunctionBody_71aee(decoder);
            if !(*this).tracer_.is_null() {
                // In case of error, decoder.end() is set to the position right before
                // the byte(s) that caused the error. For debugging purposes, we should
                // print these bytes, but we don't know how many of them there are, so
                // for now we have to guess. For more accurate behavior, we'd have to
                // pass {num_invalid_bytes} to every {decoder->DecodeError()} call.
                let end: *const u8 = if Decoder::ok(decoder as *const Decoder) {
                    Decoder::end(decoder as *const Decoder)
                } else {
                    rt::min(
                        Decoder::end(decoder as *const Decoder)
                            .add(ModuleDecoderImpl_consume_init_expr_kInvalidBytesGuess),
                        (*this).base.end_,
                    )
                };
                ((**((*this).tracer_ as *const *const ITracer_vtable)).InitializerExpression)(
                    (*this).tracer_,
                    (*this).base.pc_,
                    end,
                    rt::same_bytes(expected),
                );
            }
            (*this).base.pc_ = Decoder::end(decoder as *const Decoder);
            if Decoder::failed(decoder as *const Decoder) {
                Decoder::error_u32(
                    this as *mut Decoder,
                    WasmError::offset(Decoder::error(decoder as *const Decoder)),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(Decoder::error(
                        decoder as *const Decoder,
                    ))),
                );
                return ConstantExpression::new();
            }
            if !ConstantExpressionInterface::end_found(WasmFullDecoder_a2bc::interface(decoder)) {
                Decoder::error_i8_ptr(this as *mut Decoder, c"constant expression is missing 'end'".as_ptr());
                return ConstantExpression::new();
            }
            result = ConstantExpression::WireBytes(
                offset,
                rt::ptr_diff(Decoder::end(decoder as *const Decoder), Decoder::start(decoder as *const Decoder)) as u32,
            );
            if !ends_with_struct_new.is_null() {
                *ends_with_struct_new =
                    ConstantExpressionInterface::ends_with_struct_new(WasmFullDecoder_a2bc::interface(decoder));
            }
        }
        // We reset the zone here; its memory is not used anymore, and we do not
        // want memory from all constant expressions to add up.
        Zone::Reset(&raw mut (*this).init_expr_zone_);
        result
    }
}

/// In case of error, decoder.end() is set to the position right before
/// the byte(s) that caused the error. For debugging purposes, we should
/// print these bytes, but we don't know how many of them there are, so
/// for now we have to guess. For more accurate behavior, we'd have to
/// pass {num_invalid_bytes} to every {decoder->DecodeError()} call.
pub const ModuleDecoderImpl_consume_init_expr_kInvalidBytesGuess: usize = 4;

impl ModuleDecoderImpl {
    /// Read a mutability flag
    #[inline]
    pub unsafe fn consume_mutability(this: *mut Self) -> bool {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)((*this).tracer_, (*this).base.pc_, 1);
        }
        let val = Decoder::consume_u8(this as *mut Decoder, c"mutability".as_ptr());
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                if val == 0 {
                    c" immutable".as_ptr()
                } else {
                    (if val == 1 {
                        c" mutable".as_ptr() as *const [i8; 9]
                    } else {
                        c" invalid".as_ptr() as *const [i8; 9]
                    }) as *const i8
                },
            );
        }
        if val > 1 {
            Decoder::error_u8_ptr(this as *mut Decoder, (*this).base.pc_.sub(1), c"invalid mutability".as_ptr());
        }
        val != 0
    }

    /// Pass a {module} to get a pre-{Populate()}d ValueType. That's safe
    /// when the module's type section has already been fully decoded.
    #[inline]
    pub unsafe fn consume_value_type(this: *mut Self, module: *const WasmModule) -> ValueType {
        let mut parts = read_value_type_FullValidationTag(
            this as *mut Decoder,
            (*this).base.pc_,
            (*this).enabled_features_,
            (*this).detected_features_,
        );
        let result = __Cr_get_T_610_8d36b::<ValueType, u32>(&raw mut parts);
        let length = __Cr_get_T_610_04e97::<ValueType, u32>(&raw mut parts);
        ValidateValueType::<{ Decoder_FullValidationTag::validate }>(
            this as *mut Decoder,
            (*this).base.pc_,
            (*this).module_.get(),
            *result,
        );
        if Decoder::ok(this as *const Decoder) && !module.is_null() {
            Populate_ValueType_ptr(result, module);
        }
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)((*this).tracer_, (*this).base.pc_, *length);
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_5)(
                (*this).tracer_,
                rt::same_bytes(*result),
            );
        }
        Decoder::consume_bytes(this as *mut Decoder, *length, c"value type".as_ptr());
        *result
    }

    #[inline]
    pub unsafe fn consume_heap_type(this: *mut Self) -> HeapType {
        let mut parts = read_heap_type_FullValidationTag(
            this as *mut Decoder,
            (*this).base.pc_,
            (*this).enabled_features_,
            (*this).detected_features_,
        );
        let heap_type = __Cr_get_T_610_8d36b::<HeapType, u32>(&raw mut parts);
        let length = __Cr_get_T_610_04e97::<HeapType, u32>(&raw mut parts);
        ValidateHeapType::<{ Decoder_FullValidationTag::validate }>(
            this as *mut Decoder,
            (*this).base.pc_,
            (*this).module_.get(),
            *heap_type,
        );
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)((*this).tracer_, (*this).base.pc_, *length);
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_6)(
                (*this).tracer_,
                rt::same_bytes(*heap_type),
            );
        }
        Decoder::consume_bytes(this as *mut Decoder, *length, c"heap type".as_ptr());
        *heap_type
    }

    #[inline]
    pub unsafe fn consume_storage_type(this: *mut Self) -> ValueType {
        let opcode = Decoder::read_u8_FullValidationTag(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"expected 1 byte".as_ptr(),
        );
        match opcode {
            kI8Code => {
                Decoder::consume_bytes_ITracer_ptr(this as *mut Decoder, 1, c" i8".as_ptr(), (*this).tracer_);
                kWasmI8.to_ValueType()
            }
            kI16Code => {
                Decoder::consume_bytes_ITracer_ptr(this as *mut Decoder, 1, c" i16".as_ptr(), (*this).tracer_);
                kWasmI16.to_ValueType()
            }
            _ => {
                // It is not a packed type, so it has to be a value type.
                Self::consume_value_type(this, std::ptr::null::<WasmModule>())
            }
        }
    }

    #[inline]
    pub unsafe fn consume_sig(this: *mut Self) -> *const Signature<ValueType> {
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        // Parse parameter types.
        let param_count = Self::consume_count(this, c"param count".as_ptr(), kV8MaxWasmFunctionParams);
        // We don't know the return count yet, so decode the parameters into a
        // temporary SmallVector. This needs to be copied over into the permanent
        // storage later.
        rt::local!(params, SmallVector_ValueType_8);
        SmallVector_ValueType_8::ctor_usize_allocator_ValueType_ref(
            params,
            param_count as usize,
            rt::zeroed!(allocator<ValueType>),
        );
        let _params = rt::guard(params);
        for i in 0..param_count {
            *SmallVector_ValueType_8::op_index(params, i as usize) =
                Self::consume_value_type(this, std::ptr::null::<WasmModule>());
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLineIfFull)((*this).tracer_);
            }
        }
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLineIfNonEmpty)((*this).tracer_);
        }
        // Parse return types.
        let return_count = Self::consume_count(this, c"return count".as_ptr(), kV8MaxWasmFunctionReturns);
        if return_count > 1 {
            WasmDetectedFeatures::add_multi_value((*this).detected_features_);
        }
        // Now that we know the param count and the return count, we can allocate
        // the permanent storage.
        let mut sig_builder = SignatureBuilder_FunctionSig_ValueType::new_WasmModuleSignatureStorage_ptr(
            &raw mut (*(*this).module_.op_arrow()).signature_storage,
            return_count as usize,
            param_count as usize,
        );
        for t in rt::values(SmallVector_ValueType_8::begin(params), SmallVector_ValueType_8::end(params)) {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut sig_builder, t);
        }
        for _ in 0..return_count {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(
                &raw mut sig_builder,
                Self::consume_value_type(this, std::ptr::null::<WasmModule>()),
            );
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLineIfFull)((*this).tracer_);
            }
        }
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLineIfNonEmpty)((*this).tracer_);
        }
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const sig_builder)
    }

    #[inline]
    pub unsafe fn consume_struct(
        this: *mut Self,
        mut is_descriptor: bool,
        mut is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> *const StructType {
        let mut field_count = Self::consume_count(this, c", field count".as_ptr(), kV8MaxWasmStructFields);
        if Decoder::failed(this as *const Decoder) {
            return std::ptr::null::<StructType>();
        }
        let mut fields = WasmModuleSignatureStorage::AllocateArray::<ValueType>(
            &raw mut (*(*this).module_.op_arrow()).signature_storage,
            field_count as usize,
        );
        let mut mutabilities = WasmModuleSignatureStorage::AllocateArray::<bool>(
            &raw mut (*(*this).module_.op_arrow()).signature_storage,
            field_count as usize,
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < field_count {
            *fields.offset(i as isize) = Self::consume_storage_type(this);
            *mutabilities.offset(i as isize) = Self::consume_mutability(this);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            i = i.wrapping_add(1);
        }
        if Decoder::failed(this as *const Decoder) {
            return std::ptr::null::<StructType>();
        }
        let mut offsets = WasmModuleSignatureStorage::AllocateArray::<u32>(
            &raw mut (*(*this).module_.op_arrow()).signature_storage,
            field_count as usize,
        );
        let result = WasmModuleSignatureStorage::New_StructType_b5f5(
            &raw mut (*(*this).module_.op_arrow()).signature_storage,
            &raw mut field_count,
            &raw mut offsets,
            &raw mut fields,
            &raw mut mutabilities,
            &raw mut is_descriptor,
            &raw mut is_shared,
        );
        StructTypeBase::InitializeOffsets(result as *mut StructTypeBase);
        result
    }

    #[inline]
    pub unsafe fn consume_array(this: *mut Self, mut is_shared: StrongAlias<SharedFlagTag, bool>) -> *const ArrayType {
        let mut element_type = Self::consume_storage_type(this);
        let mut mutability = Self::consume_mutability(this);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        if Decoder::failed(this as *const Decoder) {
            return std::ptr::null::<ArrayType>();
        }
        WasmModuleSignatureStorage::New_ArrayType_d5cc(
            &raw mut (*(*this).module_.op_arrow()).signature_storage,
            &raw mut element_type,
            &raw mut mutability,
            &raw mut is_shared,
        )
    }

    /// Consume the attribute field of an exception.
    #[inline]
    pub unsafe fn consume_exception_attribute(this: *mut Self) -> u32 {
        let pos = (*this).base.pc_;
        let attribute = Decoder::consume_u32v(this as *mut Decoder, c"exception attribute".as_ptr());
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Bytes)(
                (*this).tracer_,
                pos,
                rt::ptr_diff((*this).base.pc_, pos) as u32,
            );
        }
        if attribute != kExceptionAttribute {
            Decoder::errorf_u32_u8_ptr(
                this as *mut Decoder,
                pos,
                c"exception attribute %u not supported".as_ptr(),
                attribute,
            );
            return 0;
        }
        attribute
    }

    #[inline]
    pub unsafe fn consume_element_segment_header(this: *mut Self) -> WasmElemSegment {
        let pos = Decoder::pc(this as *const Decoder);
        // The mask for the bit in the flag which indicates if the segment is
        // active or not (0 is active).
        let kNonActiveMask: u8 = 1 << 0;
        // The mask for the bit in the flag which indicates:
        // - for active tables, if the segment has an explicit table index field.
        // - for non-active tables, whether the table is declarative (vs. passive).
        let kHasTableIndexOrIsDeclarativeMask: u8 = 1 << 1;
        // The mask for the bit in the flag which indicates if the functions of this
        // segment are defined as function indices (0) or constant expressions (1).
        let kExpressionsAsElementsMask: u8 = 1 << 2;
        // The mask for the bit which denotes whether this segment is shared.
        let kSharedFlag: u8 = 1 << 3;
        let kFullMask: u8 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3);
        let flag = Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"flag".as_ptr(), (*this).tracer_);
        if (flag & kFullMask as u32) != flag {
            Decoder::errorf_u32_u8_ptr(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return WasmElemSegment::new();
        }
        let is_shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01((flag & kSharedFlag as u32) != 0);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
            && !(*this).enabled_features_.has_shared()
        {
            Decoder::errorf_u32_u8_ptr(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return WasmElemSegment::new();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
            // TODO(42204563): Support shared element segments.
            Decoder::error_u8_ptr(
                this as *mut Decoder,
                pos,
                c"shared element segments are not supported yet.".as_ptr(),
            );
            return WasmElemSegment::new();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
            (*(*this).module_.op_arrow()).has_shared_part = true;
        }
        let status: WasmElemSegment_Status = if (flag & kNonActiveMask as u32) != 0 {
            if (flag & kHasTableIndexOrIsDeclarativeMask as u32) != 0 {
                WasmElemSegment::kStatusDeclarative
            } else {
                WasmElemSegment::kStatusPassive
            }
        } else {
            WasmElemSegment::kStatusActive
        };
        let is_active = status == WasmElemSegment::kStatusActive;
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                if status == WasmElemSegment::kStatusActive {
                    c"active".as_ptr()
                } else if status == WasmElemSegment::kStatusPassive {
                    c"passive,".as_ptr()
                } else {
                    c"declarative,".as_ptr()
                },
            );
        }
        let element_type: WasmElemSegment_ElementType = if (flag & kExpressionsAsElementsMask as u32) != 0 {
            WasmElemSegment::kExpressionElements
        } else {
            WasmElemSegment::kFunctionIndexElements
        };
        let has_table_index = is_active && (flag & kHasTableIndexOrIsDeclarativeMask as u32) != 0;
        let mut table_index: u32 = 0;
        if has_table_index {
            table_index =
                Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c", table index".as_ptr(), (*this).tracer_);
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description_3)((*this).tracer_, table_index);
            }
        }
        if is_active && table_index as usize >= vector_WasmTable::size(&raw const (*(*this).module_.op_arrow()).tables)
        {
            // If `has_table_index`, we have an explicit table index. Otherwise, we
            // always have the implicit table index 0.
            Decoder::errorf_const_i8_ptr_u32_u8_ptr(
                this as *mut Decoder,
                pos,
                c"out of bounds%s table index %u".as_ptr(),
                if has_table_index { rt::EMPTY.as_ptr() } else { c" implicit".as_ptr() },
                table_index,
            );
            return WasmElemSegment::new();
        }
        let table_type: ValueType = if is_active {
            (*vector_WasmTable::op_index(&raw mut (*(*this).module_.op_arrow()).tables, table_index as usize)).type_
        } else {
            kWasmBottom.base.to_ValueType()
        };
        let mut offset = ConstantExpression::new();
        if is_active {
            if !(*this).tracer_.is_null() {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c", offset:".as_ptr(),
                );
                ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
            }
            offset = Self::consume_init_expr(
                this,
                (*this).module_.get(),
                (if WasmTable::is_table64(vector_WasmTable::op_index(
                    &raw mut (*(*this).module_.op_arrow()).tables,
                    table_index as usize,
                )) {
                    kWasmI64
                } else {
                    kWasmI32
                })
                .to_ValueType(),
                std::ptr::null_mut::<bool>(),
            );
            // Failed to parse offset initializer, return early.
            if Decoder::failed(this as *const Decoder) {
                return WasmElemSegment::new();
            }
        }
        // Denotes an active segment without table index, type, or element kind.
        let backwards_compatible_mode = is_active && (flag & kHasTableIndexOrIsDeclarativeMask as u32) == 0;
        let type_: ValueType;
        if element_type == WasmElemSegment::kExpressionElements {
            if backwards_compatible_mode {
                type_ = kWasmFuncRef.base.to_ValueType();
            } else {
                if !(*this).tracer_.is_null() {
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                        (*this).tracer_,
                        c" element type:".as_ptr(),
                    );
                }
                type_ = Self::consume_value_type(this, (*this).module_.get());
                if Decoder::failed(this as *const Decoder) {
                    return WasmElemSegment::new();
                }
            }
        } else {
            if !backwards_compatible_mode {
                // We have to check that there is an element kind of type Function. All
                // other element kinds are not valid yet.
                if !(*this).tracer_.is_null() {
                    ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c" ".as_ptr());
                }
                let val = Decoder::consume_u8_ITracer_ptr(
                    this as *mut Decoder,
                    c"element type: function".as_ptr(),
                    (*this).tracer_,
                );
                if val != kExternalFunction {
                    Decoder::errorf_u8_ptr_i8_ptr_u8_T_330(
                        this as *mut Decoder,
                        pos,
                        c"illegal element kind 0x%x. Must be 0x%x".as_ptr(),
                        val,
                        kExternalFunction,
                    );
                    return WasmElemSegment::new();
                }
            }
            type_ = kWasmFuncRef.AsNonNull().base.to_ValueType();
        }
        if is_active && !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_, table_type, (*this).module_.get()) {
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Decoder::errorf_const_i8_ptr_u32_const_i8_ptr_u8_ptr(
                    this as *mut Decoder,
                    pos,
                    c"Element segment of type %s is not a subtype of referenced table %u (of type %s)".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        ValueTypeBase::name(t_1.p(), &raw const type_.base);
                        t_1.live()
                    }),
                    table_index,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        ValueTypeBase::name(t_2.p(), &raw const table_type.base);
                        t_2.live()
                    }),
                );
            }
            return WasmElemSegment::new();
        }
        // TODO(14616): Is this too restrictive?
        if is_active
            && !base_op_eq_T_T_b5b25::<SharedFlagTag>(
                is_shared,
                (*vector_WasmTable::op_index(&raw mut (*(*this).module_.op_arrow()).tables, table_index as usize))
                    .shared,
            )
        {
            Decoder::error_u8_ptr(
                this as *mut Decoder,
                pos,
                c"Shared (resp. non-shared) element segments must refer to shared (resp. non-shared) tables".as_ptr(),
            );
            return WasmElemSegment::new();
        }
        let num_elem = Self::consume_count(this, c" number of elements".as_ptr(), max_table_init_entries() as usize);
        if is_active {
            WasmElemSegment::new_SharedFlag(
                is_shared,
                type_,
                table_index,
                offset,
                element_type,
                num_elem,
                Decoder::pc_offset(this as *const Decoder),
            )
        } else {
            WasmElemSegment::new_Status(
                status,
                is_shared,
                type_,
                element_type,
                num_elem,
                Decoder::pc_offset(this as *const Decoder),
            )
        }
    }

    #[inline]
    pub unsafe fn consume_data_segment_header(this: *mut Self) -> ModuleDecoderImpl_DataSegmentHeader {
        let pos = Decoder::pc(this as *const Decoder);
        let flag = Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"flag".as_ptr(), (*this).tracer_);
        if (flag & !0b1011) != 0 {
            Decoder::errorf_u32_u8_ptr(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return ModuleDecoderImpl_DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        let status_flag = flag & 3;
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)((*this).tracer_, c": ".as_ptr());
            ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                (*this).tracer_,
                if status_flag == kActiveNoIndex as u32 {
                    c"active no index".as_ptr()
                } else if status_flag == kPassive as u32 {
                    c"passive".as_ptr()
                } else if status_flag == kActiveWithIndex as u32 {
                    c"active with index".as_ptr()
                } else {
                    c"unknown".as_ptr()
                },
            );
        }
        if status_flag != kActiveNoIndex as u32
            && status_flag != kPassive as u32
            && status_flag != kActiveWithIndex as u32
        {
            Decoder::errorf_u32_u8_ptr(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return ModuleDecoderImpl_DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        let is_shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01((flag & 8) != 0);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
            && !(*this).enabled_features_.has_shared()
        {
            Decoder::errorf_u32_u8_ptr(this as *mut Decoder, pos, c"illegal flag value %u.".as_ptr(), flag);
            return ModuleDecoderImpl_DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
            // TODO(42204563): Support shared data segments.
            Decoder::error_u8_ptr(this as *mut Decoder, pos, c"shared data segments are not supported yet.".as_ptr());
            return ModuleDecoderImpl_DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
            (*(*this).module_.op_arrow()).has_shared_part = true;
        }
        if !(*this).tracer_.is_null() {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
                ((**((*this).tracer_ as *const *const ITracer_vtable)).Description)(
                    (*this).tracer_,
                    c" shared".as_ptr(),
                );
            }
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        let is_active = status_flag == kActiveNoIndex as u32 || status_flag == kActiveWithIndex as u32;
        let mem_index: u32 = if status_flag == kActiveWithIndex as u32 {
            Decoder::consume_u32v_ITracer_ptr(this as *mut Decoder, c"memory index".as_ptr(), (*this).tracer_)
        } else {
            0
        };
        let mut offset = ConstantExpression::new();
        if is_active {
            let num_memories = vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories);
            if mem_index as usize >= num_memories {
                Decoder::errorf_u32_usize_const_i8_ptr_u8_ptr(
                    this as *mut Decoder,
                    pos,
                    c"invalid memory index %u for data section (having %zu memor%s)".as_ptr(),
                    mem_index,
                    num_memories,
                    if num_memories == 1 { c"y".as_ptr() } else { c"ies".as_ptr() },
                );
                return ModuleDecoderImpl_DataSegmentHeader {
                    is_active: false,
                    is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                    memory_index: 0,
                    dest_addr: ConstantExpression::new(),
                };
            }
            let expected_type = (if WasmMemory::is_memory64(vector_WasmMemory::op_index(
                &raw mut (*(*this).module_.op_arrow()).memories,
                mem_index as usize,
            )) {
                kWasmI64
            } else {
                kWasmI32
            })
            .to_ValueType();
            offset = Self::consume_init_expr(this, (*this).module_.get(), expected_type, std::ptr::null_mut::<bool>());
        }
        ModuleDecoderImpl_DataSegmentHeader { is_active, is_shared, memory_index: mem_index, dest_addr: offset }
    }

    #[inline]
    pub unsafe fn consume_element_func_index(this: *mut Self, module: *mut WasmModule, expected: ValueType) -> u32 {
        let mut func: *mut WasmFunction = std::ptr::null_mut::<WasmFunction>();
        let initial_pc = Decoder::pc(this as *const Decoder);
        let index = Self::consume_func_index(this, module, &raw mut func);
        if !(*this).tracer_.is_null() {
            ((**((*this).tracer_ as *const *const ITracer_vtable)).NextLine)((*this).tracer_);
        }
        if Decoder::failed(this as *const Decoder) {
            return index;
        }
        let entry_type = ValueType::Ref_ModuleTypeIndex(
            (*func).sig_index,
            (*WasmModule::type_(module, (*func).sig_index)).is_shared,
            ref_type_kind::kFunction,
        );
        if !(kWasmFuncRef.base.op_eq(expected) && !(*this).enabled_features_.has_shared()) {
            if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(entry_type, expected, module) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    Decoder::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                        this as *mut Decoder,
                        initial_pc,
                        c"Invalid type in element entry: expected %s, got %s instead.".as_ptr(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            ValueTypeBase::name(t_1.p(), &raw const expected.base);
                            t_1.live()
                        }),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            ValueTypeBase::name(t_2.p(), &raw const entry_type.base);
                            t_2.live()
                        }),
                    );
                }
                return index;
            }
        }
        (*func).declared = true;
        index
    }
}
