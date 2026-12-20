// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder-impl.h

use crate::experimental::redline::core_::tunable::Call;
use crate::imports::{fwrite, stderr};
use crate::lib::algorithm::stable_sort;
use crate::lib::array::array;
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapCompilationPriority, MapU32PairVectorCallTargetVector, MapU32PairVectorU8};
use crate::lib::memory::{allocator, make_shared_2, shared_ptr};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tree::TreeNodeCompilationPriority;
use crate::lib::tuple::{TupleU32U32U32, get_0_3, get_1_2, get_2_2};
use crate::lib::unordered_map::UnorderedMapBranchHintMap;
use crate::lib::utility::{PairBoolSharedFlag, PairStringViewBasicStringViewSectionCode, pair};
use crate::lib::vector::{
    VectorCanonicalTypeIndex, VectorTypeDefinition, VectorU32PairAllocatorCallTargetVector, VectorU32PairAllocatorU32,
    VectorU32PairAllocatorU8, VectorU32TupleAllocatorU32, VectorWasmDataSegment, VectorWasmElemSegment,
    VectorWasmExport, VectorWasmFunction, VectorWasmGlobal, VectorWasmImport, VectorWasmMemory,
    VectorWasmStringRefLiteral, VectorWasmTable, VectorWasmTag, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature0ValueType1, Signature, SignatureBuilderFunctionSig,
};
use crate::src::common::globals::{BITS_PER_BYTE, BranchHint, MAX_UINT32, MAX_UINT64};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::strings::unicode::{Utf8, Utf8Variant, Wtf8};
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::print_f;
use crate::src::wasm::module_decoder;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface;
use crate::src::wasm::decoder::{Decoder, FullValidationTag, ITracer, ITracerVtable, NO_TRACE};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::{
    WasmFullDecoderConstantExpressionInterface, populate, populate_value_type, read_heap_type_full_validation_tag,
    read_value_type_full_validation_tag, validate_heap_type, validate_value_type,
};
use crate::src::wasm::module_decoder::{is_valid_section_code, section_name};
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    Exactness, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, TypeIndex, ValueType, ValueTypeBase, WASM_BOTTOM,
    WASM_FUNC_REF, WASM_I16, WASM_I32, WASM_I32_STATIC, WASM_I64, WASM_I8,
};
use crate::src::wasm::wasm_constants::{
    BRANCH_HINTS_SECTION_CODE, BRANCH_HINTS_STRING, BUILD_ID_SECTION_CODE, BUILD_ID_STRING, CALL_TARGETS_SECTION_CODE,
    CALL_TARGETS_STRING, CODE_SECTION_CODE, COMPACT_IMPORT_BY_MODULE, COMPACT_IMPORT_BY_MODULE_AND_TYPE,
    COMPILATION_PRIORITY_SECTION_CODE, COMPILATION_PRIORITY_STRING, DATA_COUNT_SECTION_CODE, DATA_SECTION_CODE,
    DEBUG_INFO_SECTION_CODE, DEBUG_INFO_STRING, ELEMENT_SECTION_CODE, EXCEPTION_ATTRIBUTE, EXPORT_SECTION_CODE,
    EXTERNAL_DEBUG_INFO_SECTION_CODE, EXTERNAL_DEBUG_INFO_STRING, EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION,
    EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG, FIRST_SECTION_IN_MODULE, FIRST_UNORDERED_SECTION,
    FUNCTION_SECTION_CODE, GLOBAL_SECTION_CODE, I16_CODE, I8_CODE, IMPORT_SECTION_CODE, INSTRUCTION_FREQUENCIES_STRING,
    INST_FREQUENCIES_SECTION_CODE, INST_TRACE_SECTION_CODE, INST_TRACE_STRING, ImportExportKindCode,
    LAST_KNOWN_MODULE_SECTION, MEMORY_SECTION_CODE, NAME_SECTION_CODE, NAME_STRING, NameSectionKindCode,
    OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL, OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL, SHARED_FLAG_CODE,
    SOURCE_MAPPING_URL_SECTION_CODE, SOURCE_MAPPING_URL_STRING, START_SECTION_CODE, STRING_REF_SECTION_CODE,
    SectionCode, SegmentFlags, TABLE_SECTION_CODE, TAG_SECTION_CODE, TYPE_SECTION_CODE, UNKNOWN_SECTION_CODE,
    WASM_ARRAY_TYPE_CODE, WASM_CONT_TYPE_CODE, WASM_DESCRIBES_CODE, WASM_DESCRIPTOR_CODE, WASM_FUNCTION_TYPE_CODE,
    WASM_MAGIC, WASM_RECURSIVE_TYPE_GROUP_CODE, WASM_STRUCT_TYPE_CODE, WASM_SUBTYPE_CODE, WASM_SUBTYPE_FINAL_CODE,
    WASM_VERSION,
};
use crate::src::wasm::wasm_engine::{max_module_size, max_table_init_entries, max_table_size};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{
    SPEC_MAX_MEMORY32_PAGES, SPEC_MAX_MEMORY64_PAGES, V8_MAX_RTT_SUBTYPING_DEPTH, V8_MAX_WASM_DATA_SEGMENTS,
    V8_MAX_WASM_EXPORTS, V8_MAX_WASM_FUNCTION_PARAMS, V8_MAX_WASM_FUNCTION_RETURNS, V8_MAX_WASM_FUNCTION_SIZE,
    V8_MAX_WASM_GLOBALS, V8_MAX_WASM_IMPORTS, V8_MAX_WASM_MEMORIES, V8_MAX_WASM_STRING_LENGTH,
    V8_MAX_WASM_STRING_LITERALS, V8_MAX_WASM_STRUCT_FIELDS, V8_MAX_WASM_TABLES, V8_MAX_WASM_TAGS, V8_MAX_WASM_TYPES,
};
use crate::src::wasm::wasm_module::{
    AddressType, CallTarget, CompilationPriority, ElementType, TruncatedUserString, TypeDefinition, WasmDebugSymbols,
    WasmDebugSymbolsType, WasmElemSegment, WasmElemSegmentStatus, WasmExport, WasmFunction, WasmGlobal, WasmImport,
    WasmMemory, WasmModule, WasmModuleSignatureStorage, WasmTable, WasmTag, WireBytesRef, get_wire_bytes_hash,
    update_computed_information,
};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_CONST, EXPR_REF_FUNC, EXPR_REF_NULL, WasmOpcode};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::wasm::wasm_subtyping::{is_subtype_of_value_type, valid_subtype_definition};
use crate::src::wasm::well_known_imports::WellKnownImportsList;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

macro_rules! trace {
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_DECODER.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_DECODER.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2));
        }
    };
}
pub(crate) use trace;

#[inline]
pub unsafe fn external_kind_name(kind: ImportExportKindCode) -> *const i8 {
    match kind {
        EXTERNAL_FUNCTION => return c"function".as_ptr(),
        EXTERNAL_TABLE => return c"table".as_ptr(),
        EXTERNAL_MEMORY => return c"memory".as_ptr(),
        EXTERNAL_GLOBAL => return c"global".as_ptr(),
        EXTERNAL_TAG => return c"tag".as_ptr(),
        EXTERNAL_EXACT_FUNCTION => return c"exact function".as_ptr(),
        _ => {}
    }
    c"unknown".as_ptr()
}

#[inline]
pub unsafe fn validate_utf8(decoder: *mut Decoder, string: WireBytesRef) -> bool {
    // All callers call `consume_string()` first, which checks the length.
    Utf8::validate_encoding(
        Decoder::start(decoder).offset(Decoder::get_buffer_relative_offset(decoder, string.offset()) as isize),
        string.length() as usize,
    )
}

/// Reads a length-prefixed string, checking that it is within bounds. Returns
/// the offset of the string, and the length as an out parameter.
#[inline]
pub unsafe fn consume_string_with_tracer(
    decoder: *mut Decoder,
    grammar: Utf8Variant,
    name: *const i8,
    tracer: *mut ITracer,
) -> WireBytesRef {
    if !tracer.is_null() {
        ((**(tracer as *const *const ITracerVtable)).description)(tracer, name);
        ((**(tracer as *const *const ITracerVtable)).description)(tracer, c" ".as_ptr());
    }
    let length_start = Decoder::pc(decoder);
    let length = Decoder::consume_u32v_with_tracer(decoder, c"length".as_ptr(), tracer);
    if !tracer.is_null() {
        ((**(tracer as *const *const ITracerVtable)).description)(tracer, c": ".as_ptr());
        ((**(tracer as *const *const ITracerVtable)).description_3)(tracer, length);
        ((**(tracer as *const *const ITracerVtable)).next_line)(tracer);
    }
    if length as usize > V8_MAX_WASM_STRING_LENGTH {
        Decoder::errorf_str_str_str::<u32, usize>(
            decoder,
            length_start,
            c"Invalid string length %d, must be less than %d\n".as_ptr(),
            length,
            V8_MAX_WASM_STRING_LENGTH,
        );
    }
    let offset = Decoder::pc_offset(decoder);
    let string_start = Decoder::pc(decoder);
    // Consume bytes before validation to guarantee that the string is not oob.
    if length > 0 {
        if !tracer.is_null() {
            ((**(tracer as *const *const ITracerVtable)).bytes)(tracer, Decoder::pc(decoder), length);
            ((**(tracer as *const *const ITracerVtable)).description)(tracer, name);
            ((**(tracer as *const *const ITracerVtable)).description)(tracer, c": ".as_ptr());
            ((**(tracer as *const *const ITracerVtable)).description_2)(
                tracer,
                Decoder::pc(decoder) as *const i8,
                length as usize,
            );
            ((**(tracer as *const *const ITracerVtable)).next_line)(tracer);
        }
        Decoder::consume_bytes(decoder, length, name);
        if Decoder::ok(decoder) {
            match grammar {
                Utf8Variant::LossyUtf8 => {}
                Utf8Variant::Utf8 => {
                    if !Utf8::validate_encoding(string_start, length as usize) {
                        Decoder::errorf_str_3::<*const i8>(
                            decoder,
                            string_start,
                            c"%s: no valid UTF-8 string".as_ptr(),
                            name,
                        );
                    }
                }
                Utf8Variant::Wtf8 => {
                    if !Wtf8::validate_encoding(string_start, length as usize) {
                        Decoder::errorf_str_3::<*const i8>(
                            decoder,
                            string_start,
                            c"%s: no valid WTF-8 string".as_ptr(),
                            name,
                        );
                    }
                }
                Utf8Variant::Utf8NoTrap => {
                    unreachable!();
                }
            }
        }
    }
    WireBytesRef::with_offset(offset, if Decoder::failed(decoder) { 0 } else { length })
}

#[inline]
pub unsafe fn consume_string(decoder: *mut Decoder, grammar: Utf8Variant, name: *const i8) -> WireBytesRef {
    consume_string_with_tracer(decoder, grammar, name, *NO_TRACE.p())
}

#[inline]
pub unsafe fn consume_utf8_string(decoder: *mut Decoder, name: *const i8, tracer: *mut ITracer) -> WireBytesRef {
    consume_string_with_tracer(decoder, Utf8Variant::Utf8, name, tracer)
}

#[inline]
pub unsafe fn identify_unknown_section_internal(decoder: *mut Decoder, tracer: *mut ITracer) -> SectionCode {
    let string = consume_utf8_string(decoder, c"section name".as_ptr(), tracer);
    if Decoder::failed(decoder) {
        return UNKNOWN_SECTION_CODE;
    }
    let section_name_start =
        Decoder::start(decoder).offset(Decoder::get_buffer_relative_offset(decoder, string.offset()) as isize);
    if FlagValues::TRACE_WASM_DECODER.to_bool() {
        print_f(
            c"  +%d  section name        : \"%.*s\"\n".as_ptr(),
            rt::va!(
                rt::ptr_diff(section_name_start, Decoder::start(decoder)) as i32,
                if string.length() < 20 { string.length() } else { 20u32 },
                section_name_start
            ),
        );
    }
    let name_vec =
        basic_string_view::<i8, CharTraitsI8>::with_s(section_name_start as *const i8, string.length() as usize);
    for special_section in rt::each_in(SPECIAL_SECTIONS.p()) {
        if eq(name_vec, (*special_section).first) {
            return (*special_section).second;
        }
    }
    UNKNOWN_SECTION_CODE
}

pub static SPECIAL_SECTIONS: rt::Const<[PairStringViewBasicStringViewSectionCode; 10]> = rt::Const::new([
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: NAME_STRING.p() as *const i8,
            __size: 4,
            _of: std::marker::PhantomData,
        },
        second: NAME_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: SOURCE_MAPPING_URL_STRING.p() as *const i8,
            __size: 16,
            _of: std::marker::PhantomData,
        },
        second: SOURCE_MAPPING_URL_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: INST_TRACE_STRING.p() as *const i8,
            __size: 24,
            _of: std::marker::PhantomData,
        },
        second: INST_TRACE_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: BRANCH_HINTS_STRING.p() as *const i8,
            __size: 25,
            _of: std::marker::PhantomData,
        },
        second: BRANCH_HINTS_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: COMPILATION_PRIORITY_STRING.p() as *const i8,
            __size: 34,
            _of: std::marker::PhantomData,
        },
        second: COMPILATION_PRIORITY_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: INSTRUCTION_FREQUENCIES_STRING.p() as *const i8,
            __size: 24,
            _of: std::marker::PhantomData,
        },
        second: INST_FREQUENCIES_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: CALL_TARGETS_STRING.p() as *const i8,
            __size: 26,
            _of: std::marker::PhantomData,
        },
        second: CALL_TARGETS_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: DEBUG_INFO_STRING.p() as *const i8,
            __size: 11,
            _of: std::marker::PhantomData,
        },
        second: DEBUG_INFO_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: EXTERNAL_DEBUG_INFO_STRING.p() as *const i8,
            __size: 19,
            _of: std::marker::PhantomData,
        },
        second: EXTERNAL_DEBUG_INFO_SECTION_CODE,
    },
    PairStringViewBasicStringViewSectionCode {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: BUILD_ID_STRING.p() as *const i8,
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: BUILD_ID_SECTION_CODE,
    },
]);

/// An iterator over the sections in a wasm binary module.
/// Automatically skips all unknown sections.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSectionIterator {
    pub decoder: *mut Decoder,
    pub tracer: *mut ITracer,
    pub section_code: SectionCode,
    pub section_start: *const u8,
    pub payload_start: *const u8,
    pub section_end: *const u8,
}

impl WasmSectionIterator {
    #[inline]
    pub unsafe fn new(decoder: *mut Decoder, tracer: *mut ITracer) -> Self {
        let mut this = Self {
            decoder,
            tracer,
            section_code: UNKNOWN_SECTION_CODE,
            section_start: Decoder::pc(decoder),
            payload_start: std::ptr::null::<u8>(),
            section_end: Decoder::pc(decoder),
        };
        Self::next(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn more(this: *const Self) -> bool { Decoder::ok((*this).decoder) && Decoder::more((*this).decoder) }

    #[inline]
    pub unsafe fn section_code(this: *const Self) -> SectionCode { (*this).section_code }

    #[inline]
    pub unsafe fn section_start(this: *const Self) -> *const u8 { (*this).section_start }

    #[inline]
    pub unsafe fn section_length(this: *const Self) -> u32 {
        rt::ptr_diff((*this).section_end, (*this).section_start) as u32
    }

    #[inline]
    pub unsafe fn payload(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data((*this).payload_start, Self::payload_length(this) as usize)
    }

    #[inline]
    pub unsafe fn payload_length(this: *const Self) -> u32 {
        rt::ptr_diff((*this).section_end, (*this).payload_start) as u32
    }

    /// Advances to the next section, checking that decoding the current section
    /// stopped at {section_end_}.
    #[inline]
    pub unsafe fn advance(this: *mut Self, move_to_section_end: bool) {
        if move_to_section_end && Decoder::pc((*this).decoder) < (*this).section_end {
            Decoder::consume_bytes(
                (*this).decoder,
                rt::ptr_diff((*this).section_end, Decoder::pc((*this).decoder)) as u32,
                c"skip".as_ptr(),
            );
        }
        if Decoder::pc((*this).decoder) != (*this).section_end {
            let msg: *const i8 = if Decoder::pc((*this).decoder) < (*this).section_end {
                c"shorter".as_ptr()
            } else {
                c"longer".as_ptr()
            };
            Decoder::errorf_str_str_2::<*const i8, u32, usize>(
                (*this).decoder,
                Decoder::pc((*this).decoder),
                c"section was %s than expected size (%u bytes expected, %zu decoded)".as_ptr(),
                msg,
                Self::section_length(this),
                rt::ptr_diff(Decoder::pc((*this).decoder), (*this).section_start) as usize,
            );
        }
        Self::next(this);
    }

    /// Reads the section code/name at the current position and sets up
    /// the embedder fields.
    #[inline]
    pub unsafe fn next(this: *mut Self) {
        if !Decoder::more((*this).decoder) {
            (*this).section_code = UNKNOWN_SECTION_CODE;
            return;
        }
        (*this).section_start = Decoder::pc((*this).decoder);
        // Empty line before next section.
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        let mut section_code =
            Decoder::consume_u8_with_tracer((*this).decoder, c"section kind".as_ptr(), (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                section_name(section_code as SectionCode),
            );
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        // Read and check the section size.
        let section_length =
            Decoder::consume_u32v_with_tracer((*this).decoder, c"section length".as_ptr(), (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, section_length);
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        (*this).payload_start = Decoder::pc((*this).decoder);
        (*this).section_end = (*this).payload_start.offset(section_length as isize);
        if section_length > Decoder::available_bytes((*this).decoder) {
            Decoder::errorf_str_4::<u8, *const i8, u32, u32>(
                (*this).decoder,
                (*this).section_start,
                c"section (code %u, \"%s\") extends past end of the module (length %u, remaining bytes %u)".as_ptr(),
                section_code,
                section_name(section_code as SectionCode),
                section_length,
                Decoder::available_bytes((*this).decoder),
            );
            (*this).section_end = (*this).payload_start;
        }
        if section_code as i32 == UNKNOWN_SECTION_CODE as i32 {
            // Check for known custom sections.
            // To identify the unknown section we set the end of the decoder bytes to
            // the end of the custom section, so that we do not read the section name
            // beyond the end of the section.
            let module_end = Decoder::end((*this).decoder);
            Decoder::set_end((*this).decoder, (*this).section_end);
            section_code = identify_unknown_section_internal((*this).decoder, (*this).tracer) as u8;
            if Decoder::ok((*this).decoder) {
                Decoder::set_end((*this).decoder, module_end);
            }
            // As a side effect, the above function will forward the decoder to after
            // the identifier string.
            (*this).payload_start = Decoder::pc((*this).decoder);
        } else if !is_valid_section_code(section_code) {
            Decoder::errorf_str_3::<u8>(
                (*this).decoder,
                Decoder::pc((*this).decoder),
                c"unknown section code #0x%02x".as_ptr(),
                section_code,
            );
        }
        (*this).section_code =
            if Decoder::failed((*this).decoder) { UNKNOWN_SECTION_CODE } else { section_code as SectionCode };
        if (*this).section_code == UNKNOWN_SECTION_CODE && (*this).section_end > Decoder::pc((*this).decoder) {
            // Skip to the end of the unknown section.
            let remaining = rt::ptr_diff((*this).section_end, Decoder::pc((*this).decoder)) as u32;
            Decoder::consume_bytes_with_tracer((*this).decoder, remaining, c"section payload".as_ptr(), (*this).tracer);
        }
    }
}

#[inline]
pub unsafe fn dump_module(module_bytes: ConstVector<u8>, ok: bool) {
    rt::object!(basic_string<i8>, path = <basic_string<i8>>::construct());
    if !(*V8_FLAGS.p()).dump_wasm_module_path.to_str().is_null() {
        <basic_string<i8>>::assign_str_2(path, (*V8_FLAGS.p()).dump_wasm_module_path.to_str());
        if <basic_string<i8>>::size(path) != 0
            && !OS::is_directory_separator(*<basic_string<i8>>::index_mut(
                path,
                <basic_string<i8>>::size(path).wrapping_sub(1),
            ))
        {
            <basic_string<i8>>::add_assign_i8(path, OS::directory_separator());
        }
    }
    // File are named `<hash>.{ok,failed}.wasm`.
    // Limit the hash to 8 characters (32 bits).
    let hash = get_wire_bytes_hash(module_bytes) as u32;
    rt::local!(buf, array<i8, 32>);
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 32>, 32>(buf),
        c"%08x.%s.wasm".as_ptr(),
        rt::va!(hash, if ok { c"ok".as_ptr() } else { c"failed".as_ptr() }),
    );
    <basic_string<i8>>::add_assign_2(path, array::<i8, 32>::data(buf));
    let mut rv: usize = 0;
    let file = OS::f_open(<basic_string<i8>>::c_str(path), c"wb".as_ptr());
    if !file.is_null() {
        rv = fwrite(module_bytes.begin() as *const rt::c_void, module_bytes.size(), 1, file);
        fclose(file);
    }
    if rv != 1 {
        rt::object!(os = OFStream::construct(*stderr.p()));
        basic_ostream::shl(
            print_string(print_str(os as *mut basic_ostream, c"Error while dumping wasm file to ".as_ptr()), path),
            Some(endl),
        );
    }
}

/// The main logic for decoding the bytes of a module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl {
    pub base: Decoder,
    pub enabled_features: WasmEnabledFeatures,
    pub detected_features: *mut WasmDetectedFeatures,
    pub module: shared_ptr<WasmModule>,
    pub module_start: *const u8,
    pub module_end: *const u8,
    pub tracer: *mut ITracer,
    /// The type section is the first section in a module.
    pub next_ordered_section: u8,
    pub seen_unordered_sections: u32,
    pub allocator: AccountingAllocator,
    /// We pass this {Zone} to the temporary {WasmFullDecoder} we allocate during
    /// each call to {consume_init_expr}, and reset it after each such call. This
    /// has been found to improve performance a bit over allocating a new {Zone}
    /// each time.
    pub init_expr_zone: Zone,
    /// Instruction traces are decoded in decode_inst_trace_section as a 3-tuple
    /// of the function index, function offset, and mark_id. In decode_code_section,
    /// after the functions have been decoded this is translated to pairs of module
    /// offsets and mark ids.
    pub inst_traces: VectorU32TupleAllocatorU32,
}
// We store next_ordered_section_ as uint8_t instead of SectionCode so that
// we can increment it. This static_assert should make sure that SectionCode
// does not get bigger than uint8_t accidentally.
const _: () = assert!(size_of::<u8>() == size_of::<SectionCode>(), "type mismatch");
const _: () =
    assert!(BITS_PER_BYTE as usize * size_of::<u32>() > LAST_KNOWN_MODULE_SECTION as usize, "not enough bits");

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MODULE_DECODER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        VectorU32TupleAllocatorU32::destroy(&raw mut (*this).inst_traces);
        Zone::destroy(&raw mut (*this).init_expr_zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        <shared_ptr<WasmModule>>::destroy(&raw mut (*this).module);
        Decoder::destroy(this as *mut Decoder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataSegmentHeader {
    pub is_active: bool,
    pub is_shared: StrongAlias<SharedFlagTag, bool>,
    pub memory_index: u32,
    pub dest_addr: ConstantExpression,
}

/// The limits byte structure is used for memories and tables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitsByte {
    pub flags: u8,
}

impl LimitsByte {
    /// Flags 0..7 are valid (3 bits).
    #[inline]
    pub unsafe fn is_valid(self) -> bool { (self.flags as i32 & !7) == 0 }

    #[inline]
    pub unsafe fn has_maximum(self) -> bool { (self.flags & 1) != 0 }

    #[inline]
    pub unsafe fn is_shared(self) -> StrongAlias<SharedFlagTag, bool> {
        if (self.flags & 2) != 0 {
            StrongAlias::<SharedFlagTag, bool>::from_move(true)
        } else {
            StrongAlias::<SharedFlagTag, bool>::from_move(false)
        }
    }

    #[inline]
    pub unsafe fn is_64bit(self) -> bool { (self.flags & 4) != 0 }

    #[inline]
    pub unsafe fn address_type(self) -> AddressType {
        if self.is_64bit() { AddressType::I64 } else { AddressType::I32 }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LimitsByteType {
    Memory,
    Table,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResizableLimitsType {
    _32BitLimits,
    _64BitLimits,
}

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        wire_bytes: ConstVector<u8>,
        detected_features: *mut WasmDetectedFeatures,
        tracer: *mut ITracer,
    ) {
        Decoder::construct(this as *mut Decoder, wire_bytes, 0);
        (*this).base.vptr = &raw const MODULE_DECODER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).enabled_features = enabled_features;
        (*this).detected_features = detected_features;
        (*this).module = make_shared_2::<WasmModule>();
        (*this).module_start = wire_bytes.begin();
        (*this).module_end = wire_bytes.end();
        (*this).tracer = tracer;
        (*this).next_ordered_section = FIRST_SECTION_IN_MODULE as u8;
        (*this).seen_unordered_sections = 0;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).init_expr_zone, &raw mut (*this).allocator, c"constant expr. zone".as_ptr());
        (*this).inst_traces = VectorU32TupleAllocatorU32::new();
    }

    #[inline]
    pub unsafe fn on_first_error(this: *mut Self) {
        (*this).base.pc = (*this).base.end; // On error, terminate section decoding loop.
    }

    #[inline]
    pub unsafe fn decode_module_header(this: *mut Self, bytes: ConstVector<u8>) {
        if Decoder::failed(this as *const Decoder) {
            return;
        }
        Decoder::reset(this as *mut Decoder, bytes, 0);
        let mut pos = (*this).base.pc;
        let magic_word = Decoder::consume_u32(this as *mut Decoder, c"wasm magic".as_ptr(), (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        if magic_word != WASM_MAGIC {
            Decoder::errorf_str_u32_u32(
                this as *mut Decoder,
                pos,
                c"expected magic word %02x %02x %02x %02x, found %02x %02x %02x %02x".as_ptr(),
                WASM_MAGIC & 0xFF,
                (WASM_MAGIC >> 8) & 0xFF,
                (WASM_MAGIC >> 16) & 0xFF,
                (WASM_MAGIC >> 24) & 0xFF,
                magic_word & 0xFF,
                (magic_word >> 8) & 0xFF,
                (magic_word >> 16) & 0xFF,
                (magic_word >> 24) & 0xFF,
            );
        }
        pos = (*this).base.pc;
        let magic_version = Decoder::consume_u32(this as *mut Decoder, c"wasm version".as_ptr(), (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        if magic_version != WASM_VERSION {
            Decoder::errorf_str_u32_u32(
                this as *mut Decoder,
                pos,
                c"expected version %02x %02x %02x %02x, found %02x %02x %02x %02x".as_ptr(),
                WASM_VERSION & 0xFF,
                (WASM_VERSION >> 8) & 0xFF,
                (WASM_VERSION >> 16) & 0xFF,
                (WASM_VERSION >> 24) & 0xFF,
                magic_version & 0xFF,
                (magic_version >> 8) & 0xFF,
                (magic_version >> 16) & 0xFF,
                (magic_version >> 24) & 0xFF,
            );
        }
    }

    #[inline]
    pub unsafe fn check_section_order(this: *mut Self, section_code: SectionCode) -> bool {
        // Check the order of ordered sections.
        if section_code >= FIRST_SECTION_IN_MODULE && section_code < FIRST_UNORDERED_SECTION {
            if (section_code as i32) < (*this).next_ordered_section as i32 {
                Decoder::errorf_str_3::<*const i8>(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"unexpected section <%s>".as_ptr(),
                    section_name(section_code),
                );
                return false;
            }
            (*this).next_ordered_section = (section_code as u8).wrapping_add(1);
            return true;
        }
        // Ignore ordering problems in unknown / custom sections. Even allow them to
        // appear multiple times. As optional sections we use them on a "best
        // effort" basis.
        if section_code == UNKNOWN_SECTION_CODE {
            return true;
        }
        if section_code > LAST_KNOWN_MODULE_SECTION {
            return true;
        }
        // The rest is standardized unordered sections; they are checked more
        // thoroughly..
        // Check that unordered sections don't appear multiple times.
        if Self::has_seen_unordered_section(this, section_code) {
            Decoder::errorf_str_3::<*const i8>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"Multiple %s sections not allowed".as_ptr(),
                section_name(section_code),
            );
            return false;
        }
        Self::set_seen_unordered_section(this, section_code);
        // Define a helper to ensure that sections <= {before} appear before the
        // current unordered section, and everything >= {after} appears after it.
        let check_order = CheckSectionOrderClosure { this_: this, section_code };
        // Now check the ordering constraints of specific unordered sections.
        match section_code {
            DATA_COUNT_SECTION_CODE => {
                CheckSectionOrderClosure::call(&raw const check_order, ELEMENT_SECTION_CODE, CODE_SECTION_CODE)
            }
            TAG_SECTION_CODE => {
                CheckSectionOrderClosure::call(&raw const check_order, MEMORY_SECTION_CODE, GLOBAL_SECTION_CODE)
            }
            STRING_REF_SECTION_CODE => {
                // TODO(12868): If there's a tag section, assert that we're after the
                // tag section.
                CheckSectionOrderClosure::call(&raw const check_order, MEMORY_SECTION_CODE, GLOBAL_SECTION_CODE)
            }
            _ => true,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckSectionOrderClosure {
    pub this_: *mut ModuleDecoderImpl,
    pub section_code: SectionCode,
}

impl CheckSectionOrderClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, before: SectionCode, after: SectionCode) -> bool {
        if (*(*this).this_).next_ordered_section as i32 > after as i32 {
            Decoder::errorf_str_str_str::<*const i8, *const i8>(
                (*this).this_ as *mut Decoder,
                Decoder::pc((*this).this_ as *const Decoder),
                c"The %s section must appear before the %s section".as_ptr(),
                section_name((*this).section_code),
                section_name(after),
            );
            return false;
        }
        if (*(*this).this_).next_ordered_section as i32 <= before as i32 {
            (*(*this).this_).next_ordered_section = (before as u8).wrapping_add(1);
        }
        true
    }
}

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn decode_section(this: *mut Self, section_code: SectionCode, bytes: ConstVector<u8>, offset: u32) {
        if Decoder::failed(this as *const Decoder) {
            return;
        }
        Decoder::reset(this as *mut Decoder, bytes, offset);
        trace!(c"Section: %s\n".as_ptr(), section_name(section_code));
        trace!(c"Decode Section %p - %p\n".as_ptr(), bytes.begin(), bytes.end());
        if !Self::check_section_order(this, section_code) {
            return;
        }
        match section_code {
            UNKNOWN_SECTION_CODE => {}
            TYPE_SECTION_CODE => {
                Self::decode_type_section(this);
            }
            IMPORT_SECTION_CODE => {
                Self::decode_import_section(this);
            }
            FUNCTION_SECTION_CODE => {
                Self::decode_function_section(this);
            }
            TABLE_SECTION_CODE => {
                Self::decode_table_section(this);
            }
            MEMORY_SECTION_CODE => {
                Self::decode_memory_section(this);
            }
            GLOBAL_SECTION_CODE => {
                Self::decode_global_section(this);
            }
            EXPORT_SECTION_CODE => {
                Self::decode_export_section(this);
            }
            START_SECTION_CODE => {
                Self::decode_start_section(this);
            }
            CODE_SECTION_CODE => {
                Self::decode_code_section(this);
            }
            ELEMENT_SECTION_CODE => {
                Self::decode_element_section(this);
            }
            DATA_SECTION_CODE => {
                Self::decode_data_section(this);
            }
            NAME_SECTION_CODE => {
                Self::decode_name_section(this);
            }
            SOURCE_MAPPING_URL_SECTION_CODE => {
                Self::decode_source_mapping_url_section(this);
            }
            DEBUG_INFO_SECTION_CODE => {
                *array::<WasmDebugSymbols, 3>::index(
                    &raw mut (*(*this).module.arrow()).debug_symbols,
                    WasmDebugSymbolsType::EmbeddedDWARF as usize,
                ) = WasmDebugSymbols { type_: WasmDebugSymbolsType::EmbeddedDWARF, external_url: WireBytesRef::new() };
                Decoder::consume_bytes(
                    this as *mut Decoder,
                    rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
                    c".debug_info".as_ptr(),
                );
            }
            EXTERNAL_DEBUG_INFO_SECTION_CODE => {
                Self::decode_external_debug_info_section(this);
            }
            BUILD_ID_SECTION_CODE => {
                Self::decode_build_id_section(this);
            }
            INST_TRACE_SECTION_CODE => {
                if (*this).enabled_features.has_instruction_tracing() {
                    Self::decode_inst_trace_section(this);
                } else {
                    // Ignore this section when feature is disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            BRANCH_HINTS_SECTION_CODE => {
                Self::decode_branch_hints_section(this);
            }
            COMPILATION_PRIORITY_SECTION_CODE => {
                if (*this).enabled_features.has_compilation_hints() {
                    Self::decode_compilation_priority_section(this);
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            INST_FREQUENCIES_SECTION_CODE => {
                if (*this).enabled_features.has_compilation_hints() {
                    Self::decode_instruction_frequencies_section(this);
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            CALL_TARGETS_SECTION_CODE => {
                if (*this).enabled_features.has_compilation_hints() {
                    Self::decode_call_targets_section(this);
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    Decoder::consume_bytes(
                        this as *mut Decoder,
                        rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
                        std::ptr::null::<i8>(),
                    );
                }
            }
            DATA_COUNT_SECTION_CODE => {
                Self::decode_data_count_section(this);
            }
            TAG_SECTION_CODE => {
                Self::decode_tag_section(this);
            }
            STRING_REF_SECTION_CODE => {
                if (*this).enabled_features.has_stringref() {
                    Self::decode_string_ref_section(this);
                } else {
                    Decoder::errorf_str_3::<*const i8>(
                        this as *mut Decoder,
                        Decoder::pc(this as *const Decoder),
                        c"unexpected section <%s> (enable with --wasm-stringref)".as_ptr(),
                        section_name(section_code),
                    );
                }
            }
            _ => {
                Decoder::errorf_str_3::<*const i8>(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"unexpected section <%s>".as_ptr(),
                    section_name(section_code),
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
            Decoder::errorf_str_str_2::<*const i8, usize, usize>(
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
    pub unsafe fn type_kind_name(kind: u8) -> *const i8 {
        match kind {
            // clang-format off
            WASM_FUNCTION_TYPE_CODE => c"func".as_ptr(),
            WASM_STRUCT_TYPE_CODE => c"struct".as_ptr(),
            WASM_ARRAY_TYPE_CODE => c"array".as_ptr(),
            WASM_CONT_TYPE_CODE => c"cont".as_ptr(),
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
        let kind = Decoder::consume_u8_with_tracer(this as *mut Decoder, c" kind".as_ptr(), (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                Self::type_kind_name(kind),
            );
        }
        match kind {
            WASM_FUNCTION_TYPE_CODE => {
                let sig = Self::consume_sig(this);
                if sig.is_null() {
                    check!(!Decoder::ok(this as *const Decoder), c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::with_sig(sig, NO_SUPER_TYPE, is_final, is_shared)
            }
            WASM_STRUCT_TYPE_CODE => {
                (*(*this).module.arrow()).is_wasm_gc = true;
                let type_ = Self::consume_struct(this, is_descriptor, is_shared);
                if type_.is_null() {
                    check!(!Decoder::ok(this as *const Decoder), c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::with_type(type_, NO_SUPER_TYPE, is_final, is_shared)
            }
            WASM_ARRAY_TYPE_CODE => {
                (*(*this).module.arrow()).is_wasm_gc = true;
                let type_ = Self::consume_array(this, is_shared);
                if type_.is_null() {
                    check!(!Decoder::ok(this as *const Decoder), c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::with_type_array_type(type_, NO_SUPER_TYPE, is_final, is_shared)
            }
            WASM_CONT_TYPE_CODE => {
                if !(*this).enabled_features.has_wasmfx() {
                    Decoder::error_with_pc(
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
                    Decoder::error_with_pc(
                        this as *mut Decoder,
                        pos,
                        c"cont type must refer to a signature index".as_ptr(),
                    );
                    return TypeDefinition::new();
                }
                let type_ = WasmModuleSignatureStorage::make(
                    &raw mut (*(*this).module.arrow()).signature_storage,
                    &mut hp.ref_index(),
                );
                TypeDefinition::with_type_cont_type(type_, NO_SUPER_TYPE, is_final, is_shared)
            }
            _ => {
                if !(*this).tracer.is_null() {
                    ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
                }
                Decoder::errorf_str_3::<u8>(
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
        let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == WASM_DESCRIPTOR_CODE {
            if !(*this).enabled_features.has_custom_descriptors() {
                Decoder::error_with_pc(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"descriptor types need --wasm-custom-descriptors".as_ptr(),
                );
                return TypeDefinition::new();
            }
            WasmDetectedFeatures::add_custom_descriptors((*this).detected_features);
            Decoder::consume_bytes_with_tracer(this as *mut Decoder, 1, rt::EMPTY.as_ptr(), (*this).tracer);
            let pos = Decoder::pc(this as *const Decoder);
            let descriptor =
                Decoder::consume_u32v_with_tracer(this as *mut Decoder, c" descriptor".as_ptr(), (*this).tracer);
            if descriptor as usize >= VectorTypeDefinition::size(&raw const (*(*this).module.arrow()).types) {
                Decoder::errorf_str_3::<u32>(
                    this as *mut Decoder,
                    pos,
                    c"descriptor type index %u is out of bounds".as_ptr(),
                    descriptor,
                );
                return TypeDefinition::new();
            }
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, descriptor);
            }
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            let mut type_ = Self::consume_base_type_definition(this, is_descriptor, is_shared);
            if type_.kind != TypeDefinition::STRUCT {
                Decoder::error_with_pc(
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
        let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == WASM_DESCRIBES_CODE {
            if !(*this).enabled_features.has_custom_descriptors() {
                Decoder::error_with_pc(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"descriptor types need --wasm-custom-descriptors".as_ptr(),
                );
                return TypeDefinition::new();
            }
            WasmDetectedFeatures::add_custom_descriptors((*this).detected_features);
            Decoder::consume_bytes_with_tracer(this as *mut Decoder, 1, rt::EMPTY.as_ptr(), (*this).tracer);
            let pos = Decoder::pc(this as *const Decoder);
            let describes =
                Decoder::consume_u32v_with_tracer(this as *mut Decoder, c" describes".as_ptr(), (*this).tracer);
            if describes as usize >= current_type_index {
                Decoder::error_with_pc(
                    this as *mut Decoder,
                    pos,
                    c"types can only describe previously-declared types".as_ptr(),
                );
                return TypeDefinition::new();
            }
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, describes);
            }
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            let mut type_ = Self::consume_described_type(this, true, is_shared);
            if type_.kind != TypeDefinition::STRUCT {
                Decoder::error_with_pc(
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
        let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == SHARED_FLAG_CODE {
            if !(*this).enabled_features.has_shared() {
                Decoder::errorf_str_3::<u8>(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"unknown type form: %d, enable with --wasm-shared".as_ptr(),
                    kind,
                );
                return TypeDefinition::new();
            }
            (*(*this).module.arrow()).has_shared_part = true;
            Decoder::consume_bytes_with_tracer(this as *mut Decoder, 1, c" shared".as_ptr(), (*this).tracer);
            let type_ = Self::consume_describing_type(
                this,
                current_type_index,
                StrongAlias::<SharedFlagTag, bool>::from_move(true),
            );
            if type_.kind == TypeDefinition::FUNCTION || type_.kind == TypeDefinition::CONT {
                // TODO(42204563): Support shared functions/continuations.
                Decoder::error_with_pc(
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
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            )
        }
    }

    /// {current_type_index} is the index of the type that's being decoded.
    /// Any supertype must have a lower index.
    #[inline]
    pub unsafe fn consume_subtype_definition(this: *mut Self, current_type_index: usize) -> TypeDefinition {
        let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"type kind".as_ptr(),
        );
        if kind == WASM_SUBTYPE_CODE || kind == WASM_SUBTYPE_FINAL_CODE {
            (*(*this).module.arrow()).is_wasm_gc = true;
            let is_final = kind == WASM_SUBTYPE_FINAL_CODE;
            Decoder::consume_bytes_with_tracer(
                this as *mut Decoder,
                1,
                if is_final { c" subtype final, ".as_ptr() } else { c" subtype extensible, ".as_ptr() },
                (*this).tracer,
            );
            let maximum_supertypes: u32 = 1;
            let supertype_count = Self::consume_count(this, c"supertype count".as_ptr(), maximum_supertypes as usize);
            let mut supertype = NO_SUPER_TYPE.base.index;
            if supertype_count == 1 {
                supertype =
                    Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"supertype".as_ptr(), (*this).tracer);
                if supertype as usize >= current_type_index {
                    Decoder::errorf_str_2::<usize, u32>(
                        this as *mut Decoder,
                        c"type %u: invalid supertype %u".as_ptr(),
                        current_type_index,
                        supertype,
                    );
                    return TypeDefinition::new();
                }
                if !(*this).tracer.is_null() {
                    ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, supertype);
                    ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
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
    pub unsafe fn decode_type_section(this: *mut Self) {
        let type_canon = get_type_canonicalizer();
        let types_count = Self::consume_count(this, c"types count".as_ptr(), V8_MAX_WASM_TYPES);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < types_count {
            trace!(c"DecodeType[%d] module+%d\n".as_ptr(), i, rt::ptr_diff((*this).base.pc, (*this).base.start) as i32);
            let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"type kind".as_ptr(),
            );
            let initial_size = VectorTypeDefinition::size(&raw const (*(*this).module.arrow()).types);
            let mut group_size: u32 = 1;
            if kind == WASM_RECURSIVE_TYPE_GROUP_CODE {
                (*(*this).module.arrow()).is_wasm_gc = true;
                let rec_group_offset = Decoder::pc_offset(this as *const Decoder);
                Decoder::consume_bytes_with_tracer(
                    this as *mut Decoder,
                    1,
                    c"rec. group definition".as_ptr(),
                    (*this).tracer,
                );
                if !(*this).tracer.is_null() {
                    ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
                }
                group_size = Self::consume_count(this, c"recursive group size".as_ptr(), V8_MAX_WASM_TYPES);
                if !(*this).tracer.is_null() {
                    ((**((*this).tracer as *const *const ITracerVtable)).rec_group_offset)(
                        (*this).tracer,
                        rec_group_offset,
                        group_size,
                    );
                }
            }
            if initial_size.wrapping_add(group_size as usize) > V8_MAX_WASM_TYPES {
                Decoder::errorf_str_3::<usize>(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"Type definition count exceeds maximum %zu".as_ptr(),
                    V8_MAX_WASM_TYPES,
                );
                return;
            }
            // We need to resize types before decoding the type definitions in this
            // group, so that the correct type size is visible to type definitions.
            VectorTypeDefinition::resize(
                &raw mut (*(*this).module.arrow()).types,
                initial_size.wrapping_add(group_size as usize),
            );
            for j in 0..group_size {
                if !(*this).tracer.is_null() {
                    ((**((*this).tracer as *const *const ITracerVtable)).type_offset)(
                        (*this).tracer,
                        Decoder::pc_offset(this as *const Decoder),
                    );
                }
                let type_ = Self::consume_subtype_definition(this, initial_size.wrapping_add(j as usize));
                if Decoder::failed(this as *const Decoder) {
                    return;
                }
                *VectorTypeDefinition::index(
                    &raw mut (*(*this).module.arrow()).types,
                    initial_size.wrapping_add(j as usize),
                ) = type_;
            }
            Self::finalize_recgroup(this, group_size, type_canon);
            if kind == WASM_RECURSIVE_TYPE_GROUP_CODE && !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description)(
                    (*this).tracer,
                    c"end of rec. group".as_ptr(),
                );
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn finalize_recgroup(this: *mut Self, group_size: u32, type_canon: *mut TypeCanonicalizer) {
        // Now that we have decoded the entire recgroup, check its validity,
        // initialize additional data, and canonicalize it:
        // - check supertype validity
        // - propagate subtyping depths
        // - validate is_shared bits and set up RefTypeKind fields
        let module = (*this).module.get();
        let end_index = VectorTypeDefinition::size(&raw const (*module).types) as u32;
        let start_index = end_index.wrapping_sub(group_size);
        let mut i = start_index;
        while Decoder::ok(this as *const Decoder) && i < end_index {
            let type_def = VectorTypeDefinition::index(&raw mut (*(*this).module.arrow()).types, i as usize);
            let is_shared = (*type_def).is_shared;
            match (*type_def).kind {
                TypeDefinition::FUNCTION => {
                    let all = Signature::<ValueType>::all((*type_def).function_sig);
                    let count = all.size();
                    let storage = all.begin() as *mut ValueType;
                    let mut j: u32 = 0;
                    while (j as usize) < count {
                        populate_value_type(storage.offset(j as isize), module);
                        let type_ = *storage.offset(j as isize);
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared)
                            && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared())
                        {
                            let retcount = Signature::<ValueType>::return_count((*type_def).function_sig) as u32;
                            let param_or_return: *const i8 =
                                if j < retcount { c"return".as_ptr() } else { c"parameter".as_ptr() };
                            let index: u32 = if j < retcount { j } else { j.wrapping_sub(retcount) };
                            // {pc} isn't very accurate, it's pointing at the end of the
                            // recgroup. So to ease debugging, we print the type's index.
                            {
                                rt::temp!(t, basic_string<i8>);
                                Decoder::errorf_str_str::<u32, *const i8, u32>(
                                    this as *mut Decoder,
                                    (*this).base.pc,
                                    c"Type %u: shared signature must have shared %s types, actual type for %s %d is %s"
                                        .as_ptr(),
                                    i,
                                    param_or_return,
                                    param_or_return,
                                    index,
                                    <basic_string<i8>>::c_str({
                                        ValueTypeBase::name(t.p(), &raw const type_.base);
                                        t.live()
                                    }),
                                );
                            }
                            return;
                        }
                        j = j.wrapping_add(1);
                    }
                }
                TypeDefinition::STRUCT => {
                    let count =
                        StructTypeBase::field_count(*(*type_def).struct_type() as *const StructTypeBase) as usize;
                    let storage = StructType::fields(*(*type_def).struct_type()).begin() as *mut ValueType;
                    let mut j: u32 = 0;
                    while (j as usize) < count {
                        populate_value_type(storage.offset(j as isize), module);
                        let type_ = *storage.offset(j as isize);
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared)
                            && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared())
                        {
                            {
                                rt::temp!(t, basic_string<i8>);
                                Decoder::errorf_str_str_2::<u32, u32, *const i8>(this as *mut Decoder, (*this).base.pc, c"Type %u: shared struct must have shared field types, actual type for field %d is %s".as_ptr(), i, j, <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t.p(), &raw const type_.base);
                                    t.live()
                                }));
                            }
                            return;
                        }
                        j += 1;
                    }
                    if (*type_def).descriptor.base.valid() {
                        let descriptor = WasmModule::type_(module, (*type_def).descriptor);
                        if (*descriptor).describes.base.index != i {
                            let d = (*type_def).descriptor.base.index;
                            Decoder::errorf_str_4::<u32, u32, u32, u32>(
                                this as *mut Decoder,
                                (*this).base.pc,
                                c"Type %u has descriptor %u but %u doesn't describe %u".as_ptr(),
                                i,
                                d,
                                d,
                                i,
                            );
                            return;
                        }
                        if !strong_alias::eq::<SharedFlagTag>((*descriptor).is_shared, (*type_def).is_shared) {
                            Decoder::errorf_str_str_str::<u32, u32>(
                                this as *mut Decoder,
                                (*this).base.pc,
                                c"Type %u and its descriptor %u must have same sharedness".as_ptr(),
                                i,
                                (*type_def).descriptor.base.index,
                            );
                            return;
                        }
                        if (*descriptor).is_final != (*type_def).is_final {
                            Decoder::errorf_str_str_str::<u32, u32>(
                                this as *mut Decoder,
                                (*this).base.pc,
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
                            Decoder::errorf_str_4::<u32, u32, u32, u32>(
                                this as *mut Decoder,
                                (*this).base.pc,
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
                TypeDefinition::ARRAY => {
                    populate_value_type(
                        ArrayType::element_type_writable_ptr(*(*type_def).array_type() as *mut ArrayType),
                        module,
                    );
                    let type_ = (**(*type_def).array_type()).element_type();
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared)
                        && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared())
                    {
                        {
                            rt::temp!(t, basic_string<i8>);
                            Decoder::errorf_str_str_str::<u32, *const i8>(
                                this as *mut Decoder,
                                (*this).base.pc,
                                c"Type %u: shared array must have shared element type, actual element type is %s"
                                    .as_ptr(),
                                i,
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t.p(), &raw const type_.base);
                                    t.live()
                                }),
                            );
                        }
                        return;
                    }
                }
                TypeDefinition::CONT => {
                    let contfun_typeid = (**(*type_def).cont_type()).contfun_typeindex();
                    let contfun_type = *VectorTypeDefinition::index(
                        &raw mut (*(*this).module.arrow()).types,
                        contfun_typeid.base.index as usize,
                    );
                    if contfun_type.kind != TypeDefinition::FUNCTION {
                        {
                            let mut t = rt::room!(HeapType);
                            rt::temp!(t_2, basic_string<i8>);
                            Decoder::errorf_str_str_str::<u32, *const i8>(
                                this as *mut Decoder,
                                (*this).base.pc,
                                c"Type %u: cont type must refer to a signature index, actual type is %s".as_ptr(),
                                i,
                                <basic_string<i8>>::c_str({
                                    HeapType::name(t_2.p(), {
                                        t = WasmModule::heap_type((*this).module.arrow(), contfun_typeid);
                                        &raw const t
                                    });
                                    t_2.live()
                                }),
                            );
                        }
                        return;
                    }
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared)
                        && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const contfun_type.is_shared)
                    {
                        {
                            let mut t = rt::room!(HeapType);
                            rt::temp!(t_2, basic_string<i8>);
                            Decoder::errorf_str_3::<*const i8>(
                                this as *mut Decoder,
                                (*this).base.pc,
                                c"Type %u: shared cont type must refer to a shared signature, actual type is %s"
                                    .as_ptr(),
                                <basic_string<i8>>::c_str({
                                    HeapType::name(t_2.p(), {
                                        t = WasmModule::heap_type((*this).module.arrow(), contfun_typeid);
                                        &raw const t
                                    });
                                    t_2.live()
                                }),
                            );
                        }
                        return;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        VectorCanonicalTypeIndex::resize(&raw mut (*module).isorecursive_canonical_type_ids, end_index as usize);
        TypeCanonicalizer::add_recursive_group_wasm_module(type_canon, module, group_size);
        let mut i = start_index;
        while Decoder::ok(this as *const Decoder) && i < end_index {
            'next: {
                let type_def = VectorTypeDefinition::index(&raw mut (*(*this).module.arrow()).types, i as usize);
                let explicit_super = (*type_def).supertype;
                if !explicit_super.base.valid() {
                    // No supertype.
                    break 'next;
                }
                let depth = ((*WasmModule::type_(module, explicit_super)).subtyping_depth as u32).wrapping_add(1);
                (*type_def).subtyping_depth = depth as u8;
                if depth > V8_MAX_RTT_SUBTYPING_DEPTH {
                    Decoder::errorf::<u32>(
                        this as *mut Decoder,
                        c"type %u: subtyping depth is greater than allowed".as_ptr(),
                        i,
                    );
                    return;
                }
                // This check is technically redundant; we include for the improved error
                // message.
                if (*WasmModule::type_(module, explicit_super)).is_final {
                    Decoder::errorf_str_2::<u32, u32>(
                        this as *mut Decoder,
                        c"type %u extends final type %u".as_ptr(),
                        i,
                        explicit_super.base.index,
                    );
                    return;
                }
                if !valid_subtype_definition(ModuleTypeIndex { base: TypeIndex { index: i } }, explicit_super, module) {
                    Decoder::errorf_str_2::<u32, u32>(
                        this as *mut Decoder,
                        c"type %u has invalid explicit supertype %u".as_ptr(),
                        i,
                        explicit_super.base.index,
                    );
                    return;
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn get_import_group_count(this: *mut Self, is_compact_encoding_by_type: bool) -> u32 {
        let count: u32 = if is_compact_encoding_by_type {
            Self::consume_count(this, c"count".as_ptr(), V8_MAX_WASM_IMPORTS)
        } else {
            1
        };
        if VectorWasmImport::size(&raw const (*(*this).module.arrow()).import_table).wrapping_add(count as usize)
            > V8_MAX_WASM_IMPORTS
        {
            Decoder::errorf_str_3::<usize>(
                this as *mut Decoder,
                (*this).base.pc,
                c"Exceeding maximum number of imports (%u)".as_ptr(),
                V8_MAX_WASM_IMPORTS,
            );
            return 0;
        }
        // We don't know the cumulative size of import groups up front. Usually,
        // a std::vector's exponential growth behavior should do a good job;
        // in case of very large import groups we can help it with an explicit
        // reservation.
        let table = &raw mut (*(*this).module.arrow()).import_table;
        if count as usize > VectorWasmImport::capacity(table) {
            VectorWasmImport::reserve(table, VectorWasmImport::capacity(table).wrapping_add(count as usize));
        }
        count
    }

    #[inline]
    pub unsafe fn add_import(
        this: *mut Self,
        module_name: WireBytesRef,
        field_name: WireBytesRef,
        kind: ImportExportKindCode,
        is_compact_encoding_by_type: bool,
    ) -> *mut WasmImport {
        if !(*this).tracer.is_null() && is_compact_encoding_by_type {
            ((**((*this).tracer as *const *const ITracerVtable)).import_offset)(
                (*this).tracer,
                Decoder::pc_offset(this as *const Decoder),
            );
        }
        let name: WireBytesRef = if is_compact_encoding_by_type {
            consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer)
        } else {
            field_name
        };
        VectorWasmImport::push_back_move_move_2(
            &raw mut (*(*this).module.arrow()).import_table,
            &mut WasmImport { module_name, field_name: name, kind, index: 0 },
        );
        VectorWasmImport::back(&raw mut (*(*this).module.arrow()).import_table)
    }

    #[inline]
    pub unsafe fn decode_single_or_group_import(
        this: *mut Self,
        module_name: WireBytesRef,
        field_name: WireBytesRef,
        kind: ImportExportKindCode,
        is_compact_encoding_by_type: bool,
    ) {
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
            ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, external_kind_name(kind));
        }
        match kind {
            EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => 'switch: {
                // ===== Imported function ===========================================
                if kind == EXTERNAL_EXACT_FUNCTION && !(*this).enabled_features.has_custom_descriptors() {
                    Decoder::errorf_str_3::<ImportExportKindCode>(
                        this as *mut Decoder,
                        (*this).base.pc.sub(1),
                        c"Invalid import kind %d, enable with --wasm-custom-descriptors".as_ptr(),
                        kind,
                    );
                    break 'switch;
                }
                let mut sig = std::ptr::null::<Signature<ValueType>>();
                let sig_index = Self::consume_sig_index(this, (*this).module.get(), &raw mut sig);
                let count = Self::get_import_group_count(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::add_import(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index = VectorWasmFunction::size(&raw const (*(*this).module.arrow()).functions) as u32;
                    let p = &raw mut (*(*this).module.arrow()).num_imported_functions;
                    *p = (*p).wrapping_add(1);
                    VectorWasmFunction::push_back_move_move_2(
                        &raw mut (*(*this).module.arrow()).functions,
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
                    if kind == EXTERNAL_EXACT_FUNCTION {
                        (*VectorWasmFunction::back(&raw mut (*(*this).module.arrow()).functions)).exact = true;
                        WasmDetectedFeatures::add_custom_descriptors((*this).detected_features);
                    }
                    i += 1;
                }
            }
            EXTERNAL_TABLE => 'switch: {
                // ===== Imported table ==============================================
                let type_position = Decoder::pc(this as *const Decoder);
                let type_ = Self::consume_value_type(this, (*this).module.get());
                if !type_.base.is_ref() {
                    {
                        rt::temp!(t, basic_string<i8>);
                        Decoder::errorf_str_3::<*const i8>(
                            this as *mut Decoder,
                            type_position,
                            c"Invalid table type %s".as_ptr(),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const type_.base);
                                t.live()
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
                    address_type: AddressType::I32,
                    shared: StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    imported: true,
                    exported: false,
                    initial_value: ConstantExpression::new(),
                };
                let start_table_import_index =
                    VectorWasmTable::size(&raw const (*(*this).module.arrow()).tables) as u32;
                Self::consume_table_flags(this, &raw mut table_template);
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const table_template.shared)
                    && (*this).enabled_features.has_shared()
                {
                    (*(*this).module.arrow()).has_shared_part = true;
                    if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared()) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            Decoder::errorf_str_str_str::<u32, *const i8>(
                                this as *mut Decoder,
                                type_position,
                                c"Shared table %i must have shared element type, actual type %s".as_ptr(),
                                start_table_import_index,
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t.p(), &raw const type_.base);
                                    t.live()
                                }),
                            );
                        }
                        return;
                    }
                }
                let no_maximum = MAX_UINT64;
                Self::consume_resizable_limits(
                    this,
                    c"table".as_ptr(),
                    c"elements".as_ptr(),
                    max_table_size(),
                    &raw mut table_template.initial_size,
                    table_template.has_maximum_size,
                    no_maximum,
                    &raw mut table_template.maximum_size,
                    if WasmTable::is_table64(&raw const table_template) {
                        ResizableLimitsType::_64BitLimits
                    } else {
                        ResizableLimitsType::_32BitLimits
                    },
                );
                let count = Self::get_import_group_count(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::add_import(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index = VectorWasmTable::size(&raw const (*(*this).module.arrow()).tables) as u32;
                    let p = &raw mut (*(*this).module.arrow()).num_imported_tables;
                    *p = (*p).wrapping_add(1);
                    VectorWasmTable::push_back_5(&raw mut (*(*this).module.arrow()).tables, &raw const table_template);
                    i += 1;
                }
            }
            EXTERNAL_MEMORY => 'switch: {
                // ===== Imported memory =============================================
                let mut memory_template = WasmMemory::new();
                Self::consume_memory_flags(this, &raw mut memory_template);
                let max_pages = if WasmMemory::is_memory64(&raw const memory_template) {
                    SPEC_MAX_MEMORY64_PAGES
                } else {
                    SPEC_MAX_MEMORY32_PAGES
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
                        ResizableLimitsType::_64BitLimits
                    } else {
                        ResizableLimitsType::_32BitLimits
                    },
                );
                let count = Self::get_import_group_count(this, is_compact_encoding_by_type);
                const { assert!(V8_MAX_WASM_MEMORIES <= MAX_UINT32 as usize) };
                if VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories).wrapping_add(count as usize)
                    > V8_MAX_WASM_MEMORIES
                {
                    Decoder::errorf_str_3::<usize>(
                        this as *mut Decoder,
                        (*this).base.pc,
                        c"At most %u imported memories are supported".as_ptr(),
                        V8_MAX_WASM_MEMORIES,
                    );
                    break 'switch;
                }
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::add_import(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    let mem_index = VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories) as u32;
                    (*import).index = mem_index;
                    VectorWasmMemory::push_back_5(
                        &raw mut (*(*this).module.arrow()).memories,
                        &raw const memory_template,
                    );
                    let memory = VectorWasmMemory::back(&raw mut (*(*this).module.arrow()).memories);
                    (*memory).index = mem_index;
                    (*memory).imported = true;
                    i += 1;
                }
            }
            EXTERNAL_GLOBAL => 'switch: {
                // ===== Imported global =============================================
                let type_ = Self::consume_value_type(this, (*this).module.get());
                let PairBoolSharedFlag { first: mutability, second: shared } = Self::consume_global_flags(this);
                if Decoder::failed(this as *const Decoder) {
                    break 'switch;
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared)
                    && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared())
                {
                    Decoder::error_with_msg(
                        this as *mut Decoder,
                        c"shared imported global must have shared type".as_ptr(),
                    );
                    break 'switch;
                }
                let count = Self::get_import_group_count(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::add_import(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index = VectorWasmGlobal::size(&raw const (*(*this).module.arrow()).globals) as u32;
                    // set later in calculate_global_offsets
                    VectorWasmGlobal::push_back_move_move_2(&raw mut (*(*this).module.arrow()).globals, &mut {
                        let mut v = rt::room!(WasmGlobal);
                        v.type_ = type_;
                        v.mutability = mutability;
                        v.init = ConstantExpression::new();
                        *v.index_in_buffer() = 0;
                        v.shared = shared;
                        v.imported = true;
                        v.exported = false;
                        v.initializer_ends_with_struct_new = false;
                        v
                    });
                    let p = &raw mut (*(*this).module.arrow()).num_imported_globals;
                    *p = (*p).wrapping_add(1);
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared) {
                        (*(*this).module.arrow()).has_shared_part = true;
                    }
                    if mutability {
                        let p_2 = &raw mut (*(*this).module.arrow()).num_imported_mutable_globals;
                        *p_2 = (*p_2).wrapping_add(1);
                    }
                    if !(*this).tracer.is_null() {
                        ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
                    }
                    i += 1;
                }
            }
            EXTERNAL_TAG => {
                // ===== Imported tag ================================================
                let mut tag_sig: *const Signature<ValueType> = std::ptr::null::<Signature<ValueType>>();
                Self::consume_exception_attribute(this); // Attribute ignored for now.
                let sig_index = Self::consume_tag_sig_index(this, (*this).module.get(), &raw mut tag_sig);
                let count = Self::get_import_group_count(this, is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while Decoder::ok(this as *const Decoder) && i < count {
                    let import = Self::add_import(this, module_name, field_name, kind, is_compact_encoding_by_type);
                    (*import).index = VectorWasmTag::size(&raw const (*(*this).module.arrow()).tags) as u32;
                    let p = &raw mut (*(*this).module.arrow()).num_imported_tags;
                    *p = (*p).wrapping_add(1);
                    VectorWasmTag::emplace_back::<
                        *const Signature<ValueType>,
                        ModuleTypeIndex,
                        *mut *const Signature<ValueType>,
                        *mut ModuleTypeIndex,
                    >(&raw mut (*(*this).module.arrow()).tags, tag_sig, sig_index);
                    i += 1;
                }
            }
            _ => {
                Decoder::errorf_str_3::<ImportExportKindCode>(
                    this as *mut Decoder,
                    (*this).base.pc,
                    c"unknown import kind 0x%02x".as_ptr(),
                    kind,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn decode_import_section(this: *mut Self) {
        let import_table_count = Self::consume_count(this, c"imports count".as_ptr(), V8_MAX_WASM_IMPORTS);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < import_table_count {
            trace!(
                c"DecodeImportTable[%d] module+%d\n".as_ptr(),
                i,
                rt::ptr_diff((*this).base.pc, (*this).base.start) as i32
            );
            let start_offset = Decoder::pc_offset(this as *const Decoder);
            let module_name = consume_utf8_string(this as *mut Decoder, c"module name".as_ptr(), (*this).tracer);
            let field_name = consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer);
            let kind =
                Decoder::consume_u8_with_tracer(this as *mut Decoder, c"kind or compact flag".as_ptr(), (*this).tracer);
            if kind == COMPACT_IMPORT_BY_MODULE && field_name.length() == 0 {
                if !(*this).enabled_features.has_compact_imports() {
                    Decoder::errorf_str_3::<u8>(
                        this as *mut Decoder,
                        (*this).base.pc.sub(1),
                        c"Invalid import kind %d, enable with --wasm-compact-imports".as_ptr(),
                        kind,
                    );
                    break;
                }
                let compact_import_table_count =
                    Self::consume_count(this, c"compact_imports_1 count".as_ptr(), V8_MAX_WASM_IMPORTS);
                let mut ic: u32 = 0;
                while Decoder::ok(this as *const Decoder) && ic < compact_import_table_count {
                    if !(*this).tracer.is_null() {
                        ((**((*this).tracer as *const *const ITracerVtable)).import_offset)(
                            (*this).tracer,
                            Decoder::pc_offset(this as *const Decoder),
                        );
                    }
                    let field_name_compact =
                        consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer);
                    let kind_compact =
                        Decoder::consume_u8_with_tracer(this as *mut Decoder, c"kind".as_ptr(), (*this).tracer);
                    Self::decode_single_or_group_import(this, module_name, field_name_compact, kind_compact, false);
                    ic += 1;
                }
            } else if kind == COMPACT_IMPORT_BY_MODULE_AND_TYPE && field_name.length() == 0 {
                if !(*this).enabled_features.has_compact_imports() {
                    Decoder::errorf_str_3::<u8>(
                        this as *mut Decoder,
                        (*this).base.pc.sub(1),
                        c"Invalid import kind %d, enable with --wasm-compact-imports".as_ptr(),
                        kind,
                    );
                    break;
                }
                let kind_compact =
                    Decoder::consume_u8_with_tracer(this as *mut Decoder, c"kind".as_ptr(), (*this).tracer);
                Self::decode_single_or_group_import(this, module_name, WireBytesRef::new(), kind_compact, true);
            } else {
                // Process uncompacted import format
                Self::decode_single_or_group_import(this, module_name, field_name, kind, false);
                if !(*this).tracer.is_null() {
                    // TODO(491514514) this is still not really correct in the hexdump
                    // output. Will print "Import #" at the end of the import,
                    // not at the start.
                    ((**((*this).tracer as *const *const ITracerVtable)).import_offset)((*this).tracer, start_offset);
                }
            }
            i += 1;
        }
        if VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories) > 1 {
            WasmDetectedFeatures::add_multi_memory((*this).detected_features);
        }
        if (*(*this).module.arrow()).num_imported_mutable_globals > 0 {
            WasmDetectedFeatures::add_mutable_globals((*this).detected_features);
        }
        Self::update_computed_memory_information(this);
        WellKnownImportsList::initialize(
            &raw mut (*(*this).module.arrow()).type_feedback.well_known_imports,
            (*(*this).module.arrow()).num_imported_functions as i32,
        );
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).imports_done)((*this).tracer, (*this).module.get());
        }
    }

    #[inline]
    pub unsafe fn decode_function_section(this: *mut Self) {
        let functions_count = Self::consume_count(
            this,
            c"functions count".as_ptr(),
            (*V8_FLAGS.p()).max_wasm_functions.to_i32() as usize,
        );
        let total_function_count = (*(*this).module.arrow()).num_imported_functions.wrapping_add(functions_count);
        VectorWasmFunction::resize(&raw mut (*(*this).module.arrow()).functions, total_function_count as usize);
        (*(*this).module.arrow()).num_declared_functions = functions_count;
        let mut func_index = (*(*this).module.arrow()).num_imported_functions;
        while func_index < total_function_count {
            let function = VectorWasmFunction::index(&raw mut (*(*this).module.arrow()).functions, func_index as usize);
            (*function).func_index = func_index;
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).function_name)((*this).tracer, func_index);
            }
            (*function).sig_index = Self::consume_sig_index(this, (*this).module.get(), &raw mut (*function).sig);
            if !Decoder::ok(this as *const Decoder) {
                return;
            }
            func_index += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_table_section(this: *mut Self) {
        const { assert!(V8_MAX_WASM_TABLES <= MAX_UINT32 as usize) };
        let table_count = Self::consume_count(this, c"table count".as_ptr(), V8_MAX_WASM_TABLES);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < table_count {
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).table_offset)(
                    (*this).tracer,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            VectorWasmTable::emplace_back_3(&raw mut (*(*this).module.arrow()).tables);
            let table = VectorWasmTable::back(&raw mut (*(*this).module.arrow()).tables);
            let mut type_position = Decoder::pc(this as *const Decoder);
            let mut has_initializer = false;
            if Decoder::read_u8::<*const i8, FullValidationTag>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"table-with-initializer byte".as_ptr(),
            ) == 0x40
            {
                Decoder::consume_bytes_with_tracer(
                    this as *mut Decoder,
                    1,
                    c"with-initializer ".as_ptr(),
                    (*this).tracer,
                );
                has_initializer = true;
                type_position = type_position.add(1);
                let reserved =
                    Decoder::consume_u8_with_tracer(this as *mut Decoder, c"reserved-byte".as_ptr(), (*this).tracer);
                if reserved != 0 {
                    Decoder::error_with_pc(this as *mut Decoder, type_position, c"Reserved byte must be 0x00".as_ptr());
                    break;
                }
                type_position = type_position.add(1);
            }
            let table_type = Self::consume_value_type(this, (*this).module.get());
            if !table_type.base.is_ref() {
                Decoder::error_with_pc(
                    this as *mut Decoder,
                    type_position,
                    c"Only reference types can be used as table types".as_ptr(),
                );
                break;
            }
            if !has_initializer && !table_type.base.is_defaultable() {
                {
                    rt::temp!(t, basic_string<i8>);
                    Decoder::errorf_str_3::<*const i8>(
                        this as *mut Decoder,
                        type_position,
                        c"Table of non-defaultable table %s needs initial value".as_ptr(),
                        <basic_string<i8>>::c_str({
                            ValueTypeBase::name(t.p(), &raw const table_type.base);
                            t.live()
                        }),
                    );
                }
                break;
            }
            (*table).type_ = table_type;
            Self::consume_table_flags(this, table);
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*table).shared)
                && (*this).enabled_features.has_shared()
            {
                (*(*this).module.arrow()).has_shared_part = true;
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&table_type.base.is_shared()) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        Decoder::errorf_str_str_str::<u32, *const i8>(
                            this as *mut Decoder,
                            type_position,
                            c"Shared table %i must have shared element type, actual type %s".as_ptr(),
                            i.wrapping_add((*(*this).module.arrow()).num_imported_tables),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const table_type.base);
                                t.live()
                            }),
                        );
                    }
                    break;
                }
            }
            // Note that we should not throw an error if the declared maximum size is
            // oob. We will instead fail when growing at runtime.
            let no_maximum = MAX_UINT64;
            Self::consume_resizable_limits(
                this,
                c"table".as_ptr(),
                c"elements".as_ptr(),
                max_table_size(),
                &raw mut (*table).initial_size,
                (*table).has_maximum_size,
                no_maximum,
                &raw mut (*table).maximum_size,
                if WasmTable::is_table64(table) {
                    ResizableLimitsType::_64BitLimits
                } else {
                    ResizableLimitsType::_32BitLimits
                },
            );
            if has_initializer {
                (*table).initial_value =
                    Self::consume_init_expr(this, (*this).module.get(), table_type, std::ptr::null_mut::<bool>());
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_memory_section(this: *mut Self) {
        let mem_count_pc = Decoder::pc(this as *const Decoder);
        const { assert!(V8_MAX_WASM_MEMORIES <= MAX_UINT32 as usize) };
        // Use {V8_MAX_WASM_MEMORIES} here, but only allow for >1 memory if
        // multi-memory is enabled (checked below). This allows for better error
        // messages.
        let memory_count = Self::consume_count(this, c"memory count".as_ptr(), V8_MAX_WASM_MEMORIES);
        let imported_memories = VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories);
        if memory_count as usize > V8_MAX_WASM_MEMORIES.wrapping_sub(imported_memories) {
            Decoder::errorf_str_str_2::<usize, u32, usize>(
                this as *mut Decoder,
                mem_count_pc,
                c"Exceeding maximum number of memories (%u; declared %u, imported %zu)".as_ptr(),
                V8_MAX_WASM_MEMORIES,
                memory_count,
                imported_memories,
            );
        }
        VectorWasmMemory::resize(
            &raw mut (*(*this).module.arrow()).memories,
            imported_memories.wrapping_add(memory_count as usize),
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < memory_count {
            let memory = VectorWasmMemory::data(&raw mut (*(*this).module.arrow()).memories)
                .add(imported_memories)
                .offset(i as isize);
            (*memory).index = (imported_memories as u32).wrapping_add(i);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).memory_offset)(
                    (*this).tracer,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            Self::consume_memory_flags(this, memory);
            let max_pages =
                if WasmMemory::is_memory64(memory) { SPEC_MAX_MEMORY64_PAGES } else { SPEC_MAX_MEMORY32_PAGES } as u32;
            Self::consume_resizable_limits(
                this,
                c"memory".as_ptr(),
                c"pages".as_ptr(),
                max_pages,
                &raw mut (*memory).initial_pages,
                (*memory).has_maximum_pages,
                max_pages as usize,
                &raw mut (*memory).maximum_pages,
                if WasmMemory::is_memory64(memory) {
                    ResizableLimitsType::_64BitLimits
                } else {
                    ResizableLimitsType::_32BitLimits
                },
            );
            i += 1;
        }
        if VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories) > 1 {
            WasmDetectedFeatures::add_multi_memory((*this).detected_features);
        }
        Self::update_computed_memory_information(this);
    }

    #[inline]
    pub unsafe fn update_computed_memory_information(this: *mut Self) {
        let range = &raw mut (*(*this).module.arrow()).memories;
        for memory in rt::each(VectorWasmMemory::begin(range).__i, VectorWasmMemory::end(range).__i) {
            update_computed_information(memory);
        }
    }

    #[inline]
    pub unsafe fn decode_global_section(this: *mut Self) {
        let globals_count = Self::consume_count(this, c"globals count".as_ptr(), V8_MAX_WASM_GLOBALS);
        let imported_globals = VectorWasmGlobal::size(&raw const (*(*this).module.arrow()).globals) as u32;
        // It is important to not resize the globals vector from the beginning,
        // because we use its current size when decoding the initializer.
        VectorWasmGlobal::reserve(
            &raw mut (*(*this).module.arrow()).globals,
            imported_globals.wrapping_add(globals_count) as usize,
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < globals_count {
            trace!(
                c"DecodeGlobal[%d] module+%d\n".as_ptr(),
                i,
                rt::ptr_diff((*this).base.pc, (*this).base.start) as i32
            );
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).global_offset)(
                    (*this).tracer,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let pos = (*this).base.pc;
            let type_ = Self::consume_value_type(this, (*this).module.get());
            let PairBoolSharedFlag { first: mutability, second: shared } = Self::consume_global_flags(this);
            if Decoder::failed(this as *const Decoder) {
                return;
            }
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared)
                && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared())
            {
                check!((*this).enabled_features.has_shared(), c"enabled_features_.has_shared()");
                {
                    rt::temp!(t_2, basic_string<i8>);
                    Decoder::errorf_str_str_str::<u32, *const i8>(
                        this as *mut Decoder,
                        pos,
                        c"Shared global %i must have shared type, actual type %s".as_ptr(),
                        i.wrapping_add(imported_globals),
                        <basic_string<i8>>::c_str({
                            ValueTypeBase::name(t_2.p(), &raw const type_.base);
                            t_2.live()
                        }),
                    );
                }
                return;
            }
            // Validation that {type} and {shared} are compatible will happen in
            // {consume_init_expr}.
            let mut ends_with_struct_new = false;
            let init = Self::consume_init_expr(this, (*this).module.get(), type_, &raw mut ends_with_struct_new);
            // set later in calculate_global_offsets
            VectorWasmGlobal::push_back_move_move_2(&raw mut (*(*this).module.arrow()).globals, &mut {
                let mut v = rt::room!(WasmGlobal);
                v.type_ = type_;
                v.mutability = mutability;
                v.init = init;
                *v.index_in_buffer() = 0;
                v.shared = shared;
                v.imported = false;
                v.exported = false;
                v.initializer_ends_with_struct_new = ends_with_struct_new;
                v
            });
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared) {
                (*(*this).module.arrow()).has_shared_part = true;
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_export_section(this: *mut Self) {
        let export_table_count = Self::consume_count(this, c"exports count".as_ptr(), V8_MAX_WASM_EXPORTS);
        VectorWasmExport::reserve(&raw mut (*(*this).module.arrow()).export_table, export_table_count as usize);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < export_table_count {
            trace!(
                c"DecodeExportTable[%d] module+%d\n".as_ptr(),
                i,
                rt::ptr_diff((*this).base.pc, (*this).base.start) as i32
            );
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c"export #".as_ptr());
                ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, i);
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            let name = consume_utf8_string(this as *mut Decoder, c"field name".as_ptr(), (*this).tracer);
            let kind_pos = Decoder::pc(this as *const Decoder);
            let kind = Decoder::consume_u8_with_tracer(this as *mut Decoder, c"kind".as_ptr(), (*this).tracer);
            VectorWasmExport::push_back_move_move(
                &raw mut (*(*this).module.arrow()).export_table,
                WasmExport { name, kind, index: 0 },
            );
            let exp = VectorWasmExport::back(&raw mut (*(*this).module.arrow()).export_table);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
                ((**((*this).tracer as *const *const ITracerVtable)).description)(
                    (*this).tracer,
                    external_kind_name((*exp).kind),
                );
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c" ".as_ptr());
            }
            match kind {
                EXTERNAL_FUNCTION => 'switch: {
                    let mut func: *mut WasmFunction = std::ptr::null_mut::<WasmFunction>();
                    (*exp).index = Self::consume_func_index(this, (*this).module.get(), &raw mut func);
                    if Decoder::failed(this as *const Decoder) {
                        break 'switch;
                    }
                    let p = &raw mut (*(*this).module.arrow()).num_exported_functions;
                    *p = (*p).wrapping_add(1);
                    (*func).exported = true;
                    // Exported functions are considered "declared".
                    (*func).declared = true;
                }
                EXTERNAL_TABLE => {
                    let mut table: *mut WasmTable = std::ptr::null_mut::<WasmTable>();
                    (*exp).index = Self::consume_table_index(this, (*this).module.get(), &raw mut table);
                    if !table.is_null() {
                        (*table).exported = true;
                    }
                }
                EXTERNAL_MEMORY => 'switch: {
                    let index_pos = Decoder::pc(this as *const Decoder);
                    (*exp).index = Decoder::consume_u32v_with_tracer(
                        this as *mut Decoder,
                        c"memory index".as_ptr(),
                        (*this).tracer,
                    );
                    let num_memories = VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories);
                    if (*exp).index as usize >= VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories) {
                        Decoder::errorf_str_str_2::<u32, usize, *const i8>(
                            this as *mut Decoder,
                            index_pos,
                            c"invalid exported memory index %u (having %zu memor%s)".as_ptr(),
                            (*exp).index,
                            num_memories,
                            if num_memories == 1 { c"y".as_ptr() } else { c"ies".as_ptr() },
                        );
                        break 'switch;
                    }
                    (*VectorWasmMemory::index(&raw mut (*(*this).module.arrow()).memories, (*exp).index as usize))
                        .exported = true;
                }
                EXTERNAL_GLOBAL => {
                    let mut global: *mut WasmGlobal = std::ptr::null_mut::<WasmGlobal>();
                    (*exp).index = Self::consume_global_index(this, (*this).module.get(), &raw mut global);
                    if !global.is_null() {
                        (*global).exported = true;
                    }
                }
                EXTERNAL_TAG => {
                    let mut tag: *mut WasmTag = std::ptr::null_mut::<WasmTag>();
                    (*exp).index = Self::consume_tag_index(this, (*this).module.get(), &raw mut tag);
                }
                _ => {
                    Decoder::errorf_str_3::<ImportExportKindCode>(
                        this as *mut Decoder,
                        kind_pos,
                        c"invalid export kind 0x%02x".as_ptr(),
                        (*exp).kind,
                    );
                }
            }
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            i += 1;
        }
        // Check for duplicate exports.
        if Decoder::ok(this as *const Decoder)
            && VectorWasmExport::size(&raw const (*(*this).module.arrow()).export_table) > 1
        {
            rt::object!(
                sorted_exports = VectorWasmExport::construct_copy(&raw const (*(*this).module.arrow()).export_table)
            );
            let cmp_less = DecodeExportSectionClosure { this_: this };
            stable_sort::<__wrap_iter<*mut WasmExport>, DecodeExportSectionClosure, 128>(
                VectorWasmExport::begin(sorted_exports),
                VectorWasmExport::end(sorted_exports),
                cmp_less,
            );
            let mut it = VectorWasmExport::begin(sorted_exports);
            let mut last = __wrap_iter::<*mut WasmExport>::post_inc(&raw mut it, 0).deref();
            let end = VectorWasmExport::end(sorted_exports);
            while !eq_wrap_iter::<WasmExport>(it, end) {
                if !DecodeExportSectionClosure::call(&raw const cmp_less, *last, *it.deref()) {
                    let pc = Decoder::start(this as *const Decoder).offset(Decoder::get_buffer_relative_offset(
                        this as *const Decoder,
                        (*it.arrow()).name.offset(),
                    ) as isize);
                    rt::local!(
                        name = TruncatedUserString::construct_with_start(pc, (*it.arrow()).name.length() as usize)
                    );
                    Decoder::errorf_str_u32_i32(
                        this as *mut Decoder,
                        pc,
                        c"Duplicate export name '%.*s' for %s %d and %s %d".as_ptr(),
                        TruncatedUserString::length(name),
                        TruncatedUserString::start(name),
                        external_kind_name((*last).kind),
                        (*last).index,
                        external_kind_name((*it.arrow()).kind),
                        (*it.arrow()).index,
                    );
                    break;
                }
                last = __wrap_iter::<*mut WasmExport>::post_inc(&raw mut it, 0).deref();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeExportSectionClosure {
    pub this_: *mut ModuleDecoderImpl,
}

impl DecodeExportSectionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: WasmExport, b: WasmExport) -> bool {
        // Return true if a < b.
        if a.name.length() != b.name.length() {
            return a.name.length() < b.name.length();
        }
        let left = Decoder::start((*this).this_ as *const Decoder)
            .offset(Decoder::get_buffer_relative_offset((*this).this_ as *const Decoder, a.name.offset()) as isize);
        let right = Decoder::start((*this).this_ as *const Decoder)
            .offset(Decoder::get_buffer_relative_offset((*this).this_ as *const Decoder, b.name.offset()) as isize);
        rt::memcmp(left as *const rt::c_void, right as *const rt::c_void, a.name.length() as usize) < 0
    }
}

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn decode_start_section(this: *mut Self) {
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).start_offset)(
                (*this).tracer,
                Decoder::pc_offset(this as *const Decoder),
            );
        }
        let mut func = std::ptr::null_mut::<WasmFunction>();
        let pos = (*this).base.pc;
        (*(*this).module.arrow()).start_function_index =
            Self::consume_func_index(this, (*this).module.get(), &raw mut func) as i32;
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        if !func.is_null()
            && (Signature::<ValueType>::parameter_count((*func).sig) > 0
                || Signature::<ValueType>::return_count((*func).sig) > 0)
        {
            Decoder::error_with_pc(
                this as *mut Decoder,
                pos,
                c"invalid start function: non-zero parameter or return count".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn decode_element_section(this: *mut Self) {
        let segment_count = Self::consume_count(this, c"segment count".as_ptr(), max_table_size() as usize);
        for _ in 0..segment_count {
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).element_offset)(
                    (*this).tracer,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let mut segment = Self::consume_element_segment_header(this);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line_if_non_empty)((*this).tracer);
            }
            if Decoder::failed(this as *const Decoder) {
                return;
            }
            let mut j: u32 = 0;
            while j < segment.element_count {
                // Just run validation on elements; do not store them anywhere. We will
                // decode them again from wire bytes as needed.
                Self::consume_element_segment_entry(this, (*this).module.get(), &raw const segment);
                if Decoder::failed(this as *const Decoder) {
                    return;
                }
                j += 1;
            }
            VectorWasmElemSegment::push_back_move_move_2(
                &raw mut (*(*this).module.arrow()).elem_segments,
                &raw mut segment,
            );
        }
    }

    #[inline]
    pub unsafe fn decode_code_section(this: *mut Self) {
        // Make sure global offset were calculated before they get accessed during
        // function compilation.
        Self::calculate_global_offsets(this, (*this).module.get());
        let code_section_start = Decoder::pc_offset(this as *const Decoder);
        let functions_count =
            Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"functions count".as_ptr(), (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, functions_count);
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        Self::check_functions_count(this, functions_count, code_section_start);
        let mut inst_traces_it = VectorU32TupleAllocatorU32::begin(&raw mut (*this).inst_traces);
        rt::scoped!(VectorU32PairAllocatorU32, inst_traces = VectorU32PairAllocatorU32::new());
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < functions_count {
            let function_index = (*(*this).module.arrow()).num_imported_functions.wrapping_add(i) as i32;
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description)(
                    (*this).tracer,
                    c"function #".as_ptr(),
                );
                ((**((*this).tracer as *const *const ITracerVtable)).function_name)(
                    (*this).tracer,
                    function_index as u32,
                );
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            let pos = Decoder::pc(this as *const Decoder);
            let size = Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"body size".as_ptr(), (*this).tracer);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, size);
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            if size as usize > V8_MAX_WASM_FUNCTION_SIZE {
                Decoder::errorf_str_str_str::<u32, usize>(
                    this as *mut Decoder,
                    pos,
                    c"size %u > maximum function size %zu".as_ptr(),
                    size,
                    V8_MAX_WASM_FUNCTION_SIZE,
                );
                return;
            }
            let offset = Decoder::pc_offset(this as *const Decoder);
            Decoder::consume_bytes(this as *mut Decoder, size, c"function body".as_ptr());
            if Decoder::failed(this as *const Decoder) {
                break;
            }
            Self::decode_function_body(this, function_index as u32, size, offset);
            // Now that the function has been decoded, we can compute module offsets.
            while !eq_wrap_iter::<TupleU32U32U32>(
                inst_traces_it,
                VectorU32TupleAllocatorU32::end(&raw mut (*this).inst_traces),
            ) && *get_0_3::<u32, u32, u32>(inst_traces_it.deref()) == i
            {
                let trace_offset = offset.wrapping_add(*get_1_2::<u32, u32, u32>(inst_traces_it.deref()));
                let mark_id = *get_2_2::<u32, u32, u32>(inst_traces_it.deref());
                let trace_mark = pair::<u32, u32>::with_u1(trace_offset, mark_id);
                VectorU32PairAllocatorU32::push_back(&raw mut inst_traces, trace_mark);
                __wrap_iter::<*mut TupleU32U32U32>::inc_2(&raw mut inst_traces_it);
            }
            i += 1;
        }
        // If we have actually decoded traces and they were all decoded without
        // error, then we can move them to the module. If any errors are found, it
        // is safe to throw away all traces.
        if !VectorU32PairAllocatorU32::empty(&raw const inst_traces)
            && eq_wrap_iter::<TupleU32U32U32>(
                inst_traces_it,
                VectorU32TupleAllocatorU32::end(&raw mut (*this).inst_traces),
            )
        {
            // This adds an invalid entry at the end of the traces. An invalid entry
            // is defined as having an module offset of 0 and a markid of 0.
            VectorU32PairAllocatorU32::push_back_move_move(
                &raw mut inst_traces,
                pair::<u32, u32>::with_u1_i32_u32(0, 0),
            );
            VectorU32PairAllocatorU32::assign_move(
                &raw mut (*(*this).module.arrow()).inst_traces,
                &raw mut inst_traces,
            );
        }
        (*(*this).module.arrow()).code = WireBytesRef::with_offset(
            code_section_start,
            Decoder::pc_offset(this as *const Decoder).wrapping_sub(code_section_start),
        );
    }

    #[inline]
    pub unsafe fn start_code_section(this: *mut Self, section_bytes: WireBytesRef) {
        Self::check_section_order(this, CODE_SECTION_CODE);
        // Make sure global offset were calculated before they get accessed during
        // function compilation.
        Self::calculate_global_offsets(this, (*this).module.get());
        (*(*this).module.arrow()).code = section_bytes;
    }

    #[inline]
    pub unsafe fn check_functions_count(this: *mut Self, functions_count: u32, error_offset: u32) -> bool {
        if functions_count != (*(*this).module.arrow()).num_declared_functions {
            Decoder::errorf_u32_u32_u32(
                this as *mut Decoder,
                error_offset,
                c"function body count %u mismatch (%u expected)".as_ptr(),
                functions_count,
                (*(*this).module.arrow()).num_declared_functions,
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn decode_function_body(this: *mut Self, func_index: u32, length: u32, offset: u32) {
        let function = VectorWasmFunction::index(&raw mut (*(*this).module.arrow()).functions, func_index as usize);
        (*function).code = WireBytesRef::with_offset(offset, length);
        let small_function_threshold: u32 = 50;
        if length < small_function_threshold {
            AtomicBaseTrue::<u32>::inc(&raw mut (*(*this).module.arrow()).num_small_functions.base);
        }
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).function_body)(
                (*this).tracer,
                function,
                (*this)
                    .base
                    .pc
                    .offset((Decoder::pc_offset(this as *const Decoder).wrapping_sub(offset) as isize).wrapping_neg()),
            );
        }
    }

    #[inline]
    pub unsafe fn check_data_segments_count(this: *mut Self, data_segments_count: u32) -> bool {
        if Self::has_seen_unordered_section(this, DATA_COUNT_SECTION_CODE)
            && data_segments_count != (*(*this).module.arrow()).num_declared_data_segments
        {
            Decoder::errorf_str_str_str::<u32, u32>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"data segments count %u mismatch (%u expected)".as_ptr(),
                data_segments_count,
                (*(*this).module.arrow()).num_declared_data_segments,
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn decode_data_section(this: *mut Self) {
        let data_segments_count = Self::consume_count(this, c"data segments count".as_ptr(), V8_MAX_WASM_DATA_SEGMENTS);
        if !Self::check_data_segments_count(this, data_segments_count) {
            return;
        }
        VectorWasmDataSegment::reserve(&raw mut (*(*this).module.arrow()).data_segments, data_segments_count as usize);
        for i in 0..data_segments_count {
            trace!(
                c"DecodeDataSegment[%d] module+%d\n".as_ptr(),
                i,
                rt::ptr_diff((*this).base.pc, (*this).base.start) as i32
            );
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).data_offset)(
                    (*this).tracer,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let header = Self::consume_data_segment_header(this);
            let source_length =
                Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"source size".as_ptr(), (*this).tracer);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, source_length);
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            let source_offset = Decoder::pc_offset(this as *const Decoder);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).bytes)(
                    (*this).tracer,
                    (*this).base.pc,
                    source_length,
                );
                ((**((*this).tracer as *const *const ITracerVtable)).description)(
                    (*this).tracer,
                    c"segment data".as_ptr(),
                );
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            Decoder::consume_bytes(this as *mut Decoder, source_length, c"segment data".as_ptr());
            if Decoder::failed(this as *const Decoder) {
                break;
            }
            VectorWasmDataSegment::emplace_back_ref_2::<
                bool,
                StrongAlias<SharedFlagTag, bool>,
                u32,
                ConstantExpression,
                WireBytesRef,
                *mut bool,
                *mut StrongAlias<SharedFlagTag, bool>,
                u32,
                *mut ConstantExpression,
                WireBytesRef,
            >(
                &raw mut (*(*this).module.arrow()).data_segments,
                header.is_active,
                header.is_shared,
                header.memory_index,
                header.dest_addr,
                WireBytesRef::with_offset(source_offset, source_length),
            );
        }
    }

    #[inline]
    pub unsafe fn decode_name_section(this: *mut Self) {
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).name_section)(
                (*this).tracer,
                (*this).base.pc,
                (*this).base.end,
                (*this).base.buffer_offset.wrapping_add(rt::ptr_diff((*this).base.pc, (*this).base.start) as u32),
            );
        }
        // TODO(titzer): find a way to report name errors as warnings.
        // Ignore all but the first occurrence of name section.
        if !Self::has_seen_unordered_section(this, NAME_SECTION_CODE) {
            Self::set_seen_unordered_section(this, NAME_SECTION_CODE);
            (*(*this).module.arrow()).name_section = WireBytesRef::with_offset(
                (*this).base.buffer_offset,
                rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            );
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(
                inner = Decoder::construct_with_start_and_end(
                    (*this).base.start,
                    (*this).base.pc,
                    (*this).base.end,
                    (*this).base.buffer_offset
                )
            );
            // Decode all name subsections.
            // Be lenient with their order.
            while Decoder::ok(inner) && Decoder::more(inner) {
                let name_type = Decoder::consume_u8(inner, c"name type".as_ptr());
                if (name_type & 0x80) != 0 {
                    Decoder::error_with_msg(inner, c"name type if not varuint7".as_ptr());
                }
                let name_payload_len = Decoder::consume_u32v(inner, c"name payload length".as_ptr());
                if !Decoder::check_available(inner, name_payload_len) {
                    break;
                }
                // Decode module name, ignore the rest.
                // Function and local names will be decoded when needed.
                if name_type as i32 == NameSectionKindCode::ModuleCode as i32 {
                    let name = consume_string_with_tracer(
                        inner,
                        Utf8Variant::LossyUtf8,
                        c"module name".as_ptr(),
                        *NO_TRACE.p(),
                    );
                    if Decoder::ok(inner) && validate_utf8(inner, name) {
                        (*(*this).module.arrow()).name = name;
                    }
                } else {
                    Decoder::consume_bytes(inner, name_payload_len, c"name subsection payload".as_ptr());
                }
            }
        }
        // Skip the whole names section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_source_mapping_url_section(this: *mut Self) {
        rt::object!(
            inner = Decoder::construct_with_start_and_end(
                (*this).base.start,
                (*this).base.pc,
                (*this).base.end,
                (*this).base.buffer_offset
            )
        );
        let url = consume_utf8_string(inner, c"module name".as_ptr(), (*this).tracer);
        if Decoder::ok(inner)
            && matches!(
                (*array::<WasmDebugSymbols, 3>::index(
                    &raw mut (*(*this).module.arrow()).debug_symbols,
                    WasmDebugSymbolsType::SourceMap as usize
                ))
                .type_,
                WasmDebugSymbolsType::None_
            )
        {
            *array::<WasmDebugSymbols, 3>::index(
                &raw mut (*(*this).module.arrow()).debug_symbols,
                WasmDebugSymbolsType::SourceMap as usize,
            ) = WasmDebugSymbols { type_: WasmDebugSymbolsType::SourceMap, external_url: url };
        }
        Self::set_seen_unordered_section(this, SOURCE_MAPPING_URL_SECTION_CODE);
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_external_debug_info_section(this: *mut Self) {
        rt::object!(
            inner = Decoder::construct_with_start_and_end(
                (*this).base.start,
                (*this).base.pc,
                (*this).base.end,
                (*this).base.buffer_offset
            )
        );
        let url = consume_utf8_string(inner, c"external symbol file".as_ptr(), (*this).tracer);
        if Decoder::ok(inner) {
            *array::<WasmDebugSymbols, 3>::index(
                &raw mut (*(*this).module.arrow()).debug_symbols,
                WasmDebugSymbolsType::ExternalDWARF as usize,
            ) = WasmDebugSymbols { type_: WasmDebugSymbolsType::ExternalDWARF, external_url: url };
            Self::set_seen_unordered_section(this, EXTERNAL_DEBUG_INFO_SECTION_CODE);
        }
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_build_id_section(this: *mut Self) {
        rt::object!(
            inner = Decoder::construct_with_start_and_end(
                (*this).base.start,
                (*this).base.pc,
                (*this).base.end,
                (*this).base.buffer_offset
            )
        );
        let build_id = consume_string(inner, Utf8Variant::LossyUtf8, c"build_id".as_ptr());
        if Decoder::ok(inner) {
            (*(*this).module.arrow()).build_id = build_id;
            Self::set_seen_unordered_section(this, BUILD_ID_SECTION_CODE);
        }
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_inst_trace_section(this: *mut Self) {
        trace!(c"DecodeInstTrace module+%d\n".as_ptr(), rt::ptr_diff((*this).base.pc, (*this).base.start) as i32);
        if !Self::has_seen_unordered_section(this, INST_TRACE_SECTION_CODE) {
            Self::set_seen_unordered_section(this, INST_TRACE_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(
                inner = Decoder::construct_with_start_and_end(
                    (*this).base.start,
                    (*this).base.pc,
                    (*this).base.end,
                    (*this).base.buffer_offset
                )
            );
            rt::scoped!(VectorU32TupleAllocatorU32, inst_traces = VectorU32TupleAllocatorU32::new());
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            // Keep track of the previous function index to validate the ordering.
            let mut last_func_idx: isize = -1;
            for _ in 0..func_count {
                let func_idx = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_idx as isize <= last_func_idx {
                    Decoder::errorf::<u32>(inner, c"Invalid function index: %d".as_ptr(), func_idx);
                    break;
                }
                last_func_idx = func_idx as isize;
                let num_traces = Decoder::consume_u32v(inner, c"number of trace marks".as_ptr());
                trace!(
                    c"DecodeInstTrace[%d] module+%d\n".as_ptr(),
                    func_idx,
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32
                );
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
                        Decoder::errorf::<u32>(inner, c"Invalid branch offset: %d".as_ptr(), func_off);
                        break;
                    }
                    last_func_off = func_off as isize;
                    if FlagValues::TRACE_WASM_DECODER.to_bool() {
                        print_f(
                            c"DecodeInstTrace[%d][%d] module+%d\n".as_ptr(),
                            rt::va!(func_idx, func_off, rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32),
                        );
                    }
                    // Store the function index, function offset, and mark id into a
                    // temporary 3-tuple. This will later be translated to a module
                    // offset and  mark id.
                    let mark_tuple = TupleU32U32U32::with_u(func_idx, func_off, trace_mark_id);
                    VectorU32TupleAllocatorU32::push_back(&raw mut inst_traces, mark_tuple);
                }
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf::<i32>(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the traces for the module.
            if Decoder::ok(inner) {
                VectorU32TupleAllocatorU32::assign_move(&raw mut (*this).inst_traces, &raw mut inst_traces);
            }
        }
        // Skip the whole instruction trace section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_branch_hints_section(this: *mut Self) {
        trace!(c"DecodeBranchHints module+%d\n".as_ptr(), rt::ptr_diff((*this).base.pc, (*this).base.start) as i32);
        // Per spec, code metadata sections must precede the Code section. Enforcing
        // this is also required for thread safety during streaming compilation,
        // where background workers read hints concurrently once the Code section
        // starts.
        if !Self::has_seen_unordered_section(this, BRANCH_HINTS_SECTION_CODE)
            && (*this).next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            WasmDetectedFeatures::add_branch_hinting((*this).detected_features);
            Self::set_seen_unordered_section(this, BRANCH_HINTS_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(
                inner = Decoder::construct_with_start_and_end(
                    (*this).base.start,
                    (*this).base.pc,
                    (*this).base.end,
                    (*this).base.buffer_offset
                )
            );
            rt::scoped!(UnorderedMapBranchHintMap, branch_hints = UnorderedMapBranchHintMap::new());
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            // Keep track of the previous function index to validate the ordering
            let mut last_func_idx: isize = -1;
            for _ in 0..func_count {
                let mut func_idx = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_idx as isize <= last_func_idx {
                    Decoder::errorf::<u32>(inner, c"Invalid function index: %d".as_ptr(), func_idx);
                    break;
                }
                last_func_idx = func_idx as isize;
                let num_hints = Decoder::consume_u32v(inner, c"number of hints".as_ptr());
                rt::scoped!(BranchHintMap, func_branch_hints = BranchHintMap::new());
                trace!(
                    c"DecodeBranchHints[%d] module+%d\n".as_ptr(),
                    func_idx,
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32
                );
                // Keep track of the previous branch offset to validate the ordering
                let mut last_br_off: isize = -1;
                for _ in 0..num_hints {
                    let br_off = Decoder::consume_u32v(inner, c"branch instruction offset".as_ptr());
                    if br_off as isize <= last_br_off {
                        Decoder::errorf::<u32>(inner, c"Invalid branch offset: %d".as_ptr(), br_off);
                        break;
                    }
                    last_br_off = br_off as isize;
                    let data_size = Decoder::consume_u32v(inner, c"data size".as_ptr());
                    if data_size != 1 {
                        Decoder::errorf::<u32>(inner, c"Invalid data size: %#x. Expected 1.".as_ptr(), data_size);
                        break;
                    }
                    let br_dir = Decoder::consume_u8(inner, c"branch direction".as_ptr()) as u32;
                    if FlagValues::TRACE_WASM_DECODER.to_bool() {
                        print_f(
                            c"DecodeBranchHints[%d][%d] module+%d\n".as_ptr(),
                            rt::va!(func_idx, br_off, rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32),
                        );
                    }
                    let mut hint = BranchHint::None;
                    match br_dir {
                        0 => {
                            hint = BranchHint::False;
                        }
                        1 => {
                            hint = BranchHint::True;
                        }
                        _ => {
                            hint = BranchHint::None;
                            Decoder::errorf_str_3::<u32>(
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
                UnorderedMapBranchHintMap::emplace_u32_ref(
                    &raw mut branch_hints,
                    &raw mut func_idx,
                    &raw mut func_branch_hints,
                );
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf::<i32>(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the hints for the module.
            if Decoder::ok(inner) {
                UnorderedMapBranchHintMap::assign_move(
                    &raw mut (*(*this).module.arrow()).branch_hints,
                    &raw mut branch_hints,
                );
            } else if FlagValues::TRACE_WASM_DECODER.to_bool() {
                print_f(
                    c"DecodeBranchHints error: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(WasmError::message(Decoder::error(inner)))),
                );
            }
        }
        // Skip the whole branch hints section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_compilation_priority_section(this: *mut Self) {
        trace!(
            c"DecodeCompilationPriority module+%d\n".as_ptr(),
            rt::ptr_diff((*this).base.pc, (*this).base.start) as i32
        );
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see decode_branch_hints_section).
        if !Self::has_seen_unordered_section(this, COMPILATION_PRIORITY_SECTION_CODE)
            && (*this).next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            WasmDetectedFeatures::add_compilation_hints((*this).detected_features);
            Self::set_seen_unordered_section(this, COMPILATION_PRIORITY_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(
                inner = Decoder::construct_with_start_and_end(
                    (*this).base.start,
                    (*this).base.pc,
                    (*this).base.end,
                    (*this).base.buffer_offset
                )
            );
            rt::object!(compilation_priorities = MapCompilationPriority::construct());
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let mut func_index = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_index as isize <= last_func_index {
                    Decoder::error_with_msg(inner, c"out of order functions".as_ptr());
                    break;
                }
                last_func_index = func_index as isize;
                let byte_offset = Decoder::consume_u32v(inner, c"byte offset".as_ptr());
                if byte_offset != 0 {
                    Decoder::error_with_msg(inner, c"byte offset has to be 0 (function level only)".as_ptr());
                    break;
                }
                let hint_length = Decoder::consume_u32v(inner, c"hint length".as_ptr());
                let pc_after_hint_length = Decoder::pc(inner);
                let compilation_priority = Decoder::consume_u32v(inner, c"compilation priority".as_ptr());
                if (hint_length as isize) < rt::ptr_diff(Decoder::pc(inner), pc_after_hint_length) {
                    Decoder::error_with_msg(inner, c"Compilation priority longer than declared hint length".as_ptr());
                    break;
                }
                let mut optimization_priority = OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL;
                // If we exhausted the declared hint length, do not parse optimization
                // priority.
                if hint_length as isize > rt::ptr_diff(Decoder::pc(inner), pc_after_hint_length) {
                    let parsed_priority = Decoder::consume_u32v(inner, c"optimization priority".as_ptr());
                    if parsed_priority as i32 > OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL {
                        Decoder::error_with_msg(inner, c"Optimization priority too large".as_ptr());
                        break;
                    }
                    optimization_priority = parsed_priority as i32;
                    if (hint_length as isize) < rt::ptr_diff(Decoder::pc(inner), pc_after_hint_length) {
                        Decoder::error_with_msg(
                            inner,
                            c"Optimization priority overflows declared hint length".as_ptr(),
                        );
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
                MapCompilationPriority::emplace_ref::<TreeNodeCompilationPriority, CompilationPriority>(
                    compilation_priorities,
                    &raw mut func_index,
                    &mut CompilationPriority { compilation_priority, optimization_priority },
                );
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf::<i32>(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the compilation priority hints for the
            // module.
            if Decoder::ok(inner) {
                MapCompilationPriority::assign_move(
                    &raw mut (*(*this).module.arrow()).compilation_priorities,
                    compilation_priorities,
                );
            } else if FlagValues::TRACE_WASM_DECODER.to_bool() || (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool()
            {
                print_f(
                    c"DecodeCompilationPriority error, offset %d: %s\n".as_ptr(),
                    rt::va!(
                        WasmError::offset(Decoder::error(inner)),
                        <basic_string<i8>>::c_str(WasmError::message(Decoder::error(inner)))
                    ),
                );
            }
        }
        // Skip the whole compilation priority section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_instruction_frequencies_section(this: *mut Self) {
        trace!(
            c"DecodeInstructionFrequencies module+%d\n".as_ptr(),
            rt::ptr_diff((*this).base.pc, (*this).base.start) as i32
        );
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see decode_branch_hints_section).
        if !Self::has_seen_unordered_section(this, INST_FREQUENCIES_SECTION_CODE)
            && (*this).next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            WasmDetectedFeatures::add_compilation_hints((*this).detected_features);
            Self::set_seen_unordered_section(this, INST_FREQUENCIES_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(
                inner = Decoder::construct_with_start_and_end(
                    (*this).base.start,
                    (*this).base.pc,
                    (*this).base.end,
                    (*this).base.buffer_offset
                )
            );
            rt::object!(frequencies = MapU32PairVectorU8::construct());
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let func_index = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_index as isize <= last_func_index {
                    Decoder::error_with_msg(inner, c"out of order functions".as_ptr());
                    break;
                }
                last_func_index = func_index as isize;
                let mut last_byte_offset: isize = -1;
                let hints_count = Decoder::consume_u32v(inner, c"hints count".as_ptr());
                for _ in 0..hints_count {
                    let byte_offset = Decoder::consume_u32v(inner, c"byte offset".as_ptr());
                    if byte_offset as isize <= last_byte_offset {
                        Decoder::error_with_msg(inner, c"out of order hints".as_ptr());
                        break;
                    }
                    last_byte_offset = byte_offset as isize;
                    let hint_length = Decoder::consume_u32v(inner, c"hint length".as_ptr());
                    if hint_length == 0 {
                        Decoder::error_with_msg(inner, c"hint length must be larger than 0".as_ptr());
                        break;
                    }
                    let frequency = Decoder::consume_u8(inner, c"frequency".as_ptr());
                    if !(frequency <= 64 || frequency == 127) {
                        Decoder::error_with_msg(inner, c"invalid frequency".as_ptr());
                        break;
                    }
                    // Skip remaining hint bytes.
                    if hint_length > 1 {
                        Decoder::consume_bytes(inner, hint_length - 1, c"skip".as_ptr());
                    }
                    VectorU32PairAllocatorU8::emplace_back::<u32, u8, *mut u32, *mut u8>(
                        MapU32PairVectorU8::index(frequencies, &raw const func_index),
                        byte_offset,
                        frequency,
                    );
                }
            }
            // Extra unexpected bytes are an error.
            if Decoder::more(inner) {
                Decoder::errorf::<i32>(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the instruction-frequency hints for the
            // module.
            if Decoder::ok(inner) {
                MapU32PairVectorU8::assign_move(
                    &raw mut (*(*this).module.arrow()).instruction_frequencies,
                    frequencies,
                );
            } else if FlagValues::TRACE_WASM_DECODER.to_bool() || (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool()
            {
                print_f(
                    c"DecodeInstructionFrequencies error, offset %d: %s\n".as_ptr(),
                    rt::va!(
                        WasmError::offset(Decoder::error(inner)),
                        <basic_string<i8>>::c_str(WasmError::message(Decoder::error(inner)))
                    ),
                );
            }
        }
        // Skip the whole instruction frequencies section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_call_targets_section(this: *mut Self) {
        trace!(c"DecodeCallTargets module+%d\n".as_ptr(), rt::ptr_diff((*this).base.pc, (*this).base.start) as i32);
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see decode_branch_hints_section).
        if !Self::has_seen_unordered_section(this, CALL_TARGETS_SECTION_CODE)
            && (*this).next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            WasmDetectedFeatures::add_compilation_hints((*this).detected_features);
            Self::set_seen_unordered_section(this, CALL_TARGETS_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(
                inner = Decoder::construct_with_start_and_end(
                    (*this).base.start,
                    (*this).base.pc,
                    (*this).base.end,
                    (*this).base.buffer_offset
                )
            );
            rt::object!(call_targets = MapU32PairVectorCallTargetVector::construct());
            let func_count = Decoder::consume_u32v(inner, c"number of functions".as_ptr());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let func_index = Decoder::consume_u32v(inner, c"function index".as_ptr());
                if func_index as isize <= last_func_index {
                    Decoder::error_with_msg(inner, c"out of order functions".as_ptr());
                    break;
                }
                last_func_index = func_index as isize;
                let mut last_byte_offset: isize = -1;
                let hints_count = Decoder::consume_u32v(inner, c"hints count".as_ptr());
                for _ in 0..hints_count {
                    let byte_offset = Decoder::consume_u32v(inner, c"byte offset".as_ptr());
                    if byte_offset as isize <= last_byte_offset {
                        Decoder::error_with_msg(inner, c"out of order hints".as_ptr());
                        break;
                    }
                    last_byte_offset = byte_offset as isize;
                    let mut hint_length = Decoder::consume_u32v(inner, c"hint length".as_ptr());
                    if hint_length == 0 {
                        Decoder::error_with_msg(inner, c"hint length must be greater than 0".as_ptr());
                        break;
                    }
                    rt::object!(SmallVector<CallTarget, 4>, call_targets_for_offset = <SmallVector<CallTarget, 4>>::construct_5());
                    while hint_length > 0 {
                        let pair { first: mut function_index, second: function_index_length } =
                            Decoder::read_u32v::<*const i8, FullValidationTag>(
                                inner,
                                Decoder::pc(inner),
                                c"function index".as_ptr(),
                            );
                        if Decoder::failed(inner) {
                            break;
                        }
                        if function_index_length > hint_length {
                            Decoder::error_with_msg(inner, c"function length overflows declared hint length".as_ptr());
                            break;
                        }
                        hint_length = hint_length.wrapping_sub(function_index_length);
                        Decoder::consume_bytes(inner, function_index_length, c"skip".as_ptr());
                        let pair { first: mut call_frequency, second: call_frequency_length } =
                            Decoder::read_u32v::<*const i8, FullValidationTag>(
                                inner,
                                Decoder::pc(inner),
                                c"call frequency".as_ptr(),
                            );
                        if Decoder::failed(inner) {
                            break;
                        }
                        if call_frequency_length > hint_length {
                            Decoder::error_with_msg(inner, c"call frequency overflows declared hint length".as_ptr());
                            break;
                        }
                        if call_frequency > 100 {
                            Decoder::error_with_msg(inner, c"invalid call frequency percentage".as_ptr());
                            break;
                        }
                        hint_length = hint_length.wrapping_sub(call_frequency_length);
                        Decoder::consume_bytes(inner, call_frequency_length, c"skip".as_ptr());
                        <SmallVector<CallTarget, 4>>::emplace_back_3::<*mut u32, u32, *mut u32>(
                            call_targets_for_offset,
                            &raw mut function_index,
                            &raw mut call_frequency,
                        );
                    }
                    if Decoder::failed(inner) {
                        break;
                    }
                    let mut sum_of_percentages: u32 = 0;
                    for call_target in rt::each(
                        <SmallVector<CallTarget, 4>>::begin(call_targets_for_offset),
                        <SmallVector<CallTarget, 4>>::end(call_targets_for_offset),
                    ) {
                        sum_of_percentages = sum_of_percentages.wrapping_add((*call_target).call_frequency_percent);
                    }
                    if sum_of_percentages > 100 {
                        Decoder::error_with_msg(inner, c"percentages must sum to at most 100".as_ptr());
                        break;
                    }
                    VectorU32PairAllocatorCallTargetVector::emplace_back_u32(
                        MapU32PairVectorCallTargetVector::index(call_targets, &raw const func_index),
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
                Decoder::errorf::<i32>(
                    inner,
                    c"Unexpected extra bytes: %d\n".as_ptr(),
                    rt::ptr_diff(Decoder::pc(inner), Decoder::start(inner)) as i32,
                );
            }
            // If everything went well, accept the call-target hints for the module.
            if Decoder::ok(inner) {
                MapU32PairVectorCallTargetVector::assign_move(
                    &raw mut (*(*this).module.arrow()).call_targets,
                    call_targets,
                );
            } else if FlagValues::TRACE_WASM_DECODER.to_bool() || (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool()
            {
                print_f(
                    c"DecodeCallTargets error, offset %d: %s\n".as_ptr(),
                    rt::va!(
                        WasmError::offset(Decoder::error(inner)),
                        <basic_string<i8>>::c_str(WasmError::message(Decoder::error(inner)))
                    ),
                );
            }
        }
        // Skip the whole call-targets section in the outer decoder.
        Decoder::consume_bytes(
            this as *mut Decoder,
            rt::ptr_diff((*this).base.end, (*this).base.start) as u32,
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn decode_data_count_section(this: *mut Self) {
        (*(*this).module.arrow()).num_declared_data_segments =
            Self::consume_count(this, c"data segments count".as_ptr(), V8_MAX_WASM_DATA_SEGMENTS);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line_if_non_empty)((*this).tracer);
        }
    }

    #[inline]
    pub unsafe fn decode_tag_section(this: *mut Self) {
        let tag_count = Self::consume_count(this, c"tag count".as_ptr(), V8_MAX_WASM_TAGS);
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < tag_count {
            trace!(c"DecodeTag[%d] module+%d\n".as_ptr(), i, rt::ptr_diff((*this).base.pc, (*this).base.start) as i32);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).tag_offset)(
                    (*this).tracer,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            let mut tag_sig: *const Signature<ValueType> = std::ptr::null::<Signature<ValueType>>();
            Self::consume_exception_attribute(this); // Attribute ignored for now.
            let sig_index = Self::consume_tag_sig_index(this, (*this).module.get(), &raw mut tag_sig);
            VectorWasmTag::emplace_back::<
                *const Signature<ValueType>,
                ModuleTypeIndex,
                *mut *const Signature<ValueType>,
                *mut ModuleTypeIndex,
            >(&raw mut (*(*this).module.arrow()).tags, tag_sig, sig_index);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_string_ref_section(this: *mut Self) {
        let deferred =
            Self::consume_count(this, c"deferred string literal count".as_ptr(), V8_MAX_WASM_STRING_LITERALS);
        if deferred != 0 {
            Decoder::errorf_str_3::<u32>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder),
                c"Invalid deferred string literal count %u (expected 0)".as_ptr(),
                deferred,
            );
        }
        let immediate = Self::consume_count(
            this,
            c"string literal count".as_ptr(),
            V8_MAX_WASM_STRING_LITERALS.wrapping_sub(deferred as usize),
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < immediate {
            trace!(
                c"DecodeStringLiteral[%d] module+%d\n".as_ptr(),
                i,
                rt::ptr_diff((*this).base.pc, (*this).base.start) as i32
            );
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).string_offset)(
                    (*this).tracer,
                    Decoder::pc_offset(this as *const Decoder),
                );
            }
            // TODO(12868): Throw if the string's utf-16 length > String::MAX_LENGTH.
            let pos = consume_string_with_tracer(
                this as *mut Decoder,
                Utf8Variant::Wtf8,
                c"string literal".as_ptr(),
                (*this).tracer,
            );
            VectorWasmStringRefLiteral::emplace_back_13::<WireBytesRef>(
                &raw mut (*(*this).module.arrow()).stringref_literals,
                pos,
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn check_mismatched_counts(this: *mut Self) -> bool {
        // The declared vs. defined function count is normally checked when
        // decoding the code section, but we have to check it here too in case the
        // code section is absent.
        if (*(*this).module.arrow()).num_declared_functions != 0 {
            // We know that the code section has been decoded if the first
            // non-imported function has its code set.
            if !(*VectorWasmFunction::index(
                &raw mut (*(*this).module.arrow()).functions,
                (*(*this).module.arrow()).num_imported_functions as usize,
            ))
            .code
            .is_set()
            {
                Decoder::errorf_str_3::<u32>(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder),
                    c"function count is %u, but code section is absent".as_ptr(),
                    (*(*this).module.arrow()).num_declared_functions,
                );
                return false;
            }
        }
        // Perform a similar check for the DataCount and Data sections, where data
        // segments are declared but the Data section is absent.
        if !Self::check_data_segments_count(
            this,
            VectorWasmDataSegment::size(&raw const (*(*this).module.arrow()).data_segments) as u32,
        ) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn finish_decoding(ret: *mut Result<shared_ptr<WasmModule>>, this: *mut Self) {
        if Decoder::ok(this as *const Decoder) && Self::check_mismatched_counts(this) {
            // We calculate the global offsets here, because there may not be a
            // global section and code section that would have triggered the
            // calculation before. Even without the globals section the calculation
            // is needed because globals can also be defined in the import section.
            Self::calculate_global_offsets(this, (*this).module.get());
        }
        if (*(*this).module.arrow()).has_shared_part {
            WasmDetectedFeatures::add_shared((*this).detected_features);
        }
        Decoder::to_result_wasm_module(ret, this as *mut Decoder, &raw const (*this).module);
    }

    /// Decodes an entire module.
    #[inline]
    pub unsafe fn decode_module(ret: *mut Result<shared_ptr<WasmModule>>, this: *mut Self, validate_functions: bool) {
        // Keep a reference to the wire bytes, in case this decoder gets reset on
        // error.
        let wire_bytes = ConstVector::<u8>::with_data(
            (*this).base.start,
            rt::ptr_diff((*this).base.end, (*this).base.start) as usize,
        );
        let max_size = max_module_size();
        if wire_bytes.size() > max_size {
            {
                rt::temp!(t, WasmError);
                WasmError::construct_with_offset_and_format(
                    t.p(),
                    0,
                    c"size > maximum module size (%zu): %zu".as_ptr(),
                    rt::va!(max_size, wire_bytes.size()),
                );
                Result::<shared_ptr<WasmModule>>::construct_from_wasm_error(ret, t.live());
            }
            return;
        }
        Self::decode_module_header(this, wire_bytes);
        if Decoder::failed(this as *const Decoder) {
            {
                let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                rt::temp!(t_2, Result<*mut rt::c_void>);
                Decoder::to_result::<*mut rt::c_void>(t_2.p(), this as *mut Decoder, &raw mut t);
                Result::<*mut rt::c_void>::to_wasm_module_shared_ptr_result(ret, t_2.live());
            }
            return;
        }
        rt::object!(
            section_iterator_decoder = Decoder::construct_with_start(
                (*this).base.start.offset(WASM_HEADER_SIZE as isize),
                (*this).base.end,
                WASM_HEADER_SIZE
            )
        );
        let mut section_iter = WasmSectionIterator::new(section_iterator_decoder, (*this).tracer);
        while Decoder::ok(this as *const Decoder) {
            if WasmSectionIterator::section_code(&raw const section_iter) != UNKNOWN_SECTION_CODE {
                let offset =
                    rt::ptr_diff(WasmSectionIterator::payload(&raw const section_iter).begin(), wire_bytes.begin())
                        as u32;
                Self::decode_section(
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
                let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                rt::temp!(t_2, Result<*mut rt::c_void>);
                Decoder::to_result::<*mut rt::c_void>(t_2.p(), section_iterator_decoder, &raw mut t);
                Result::<*mut rt::c_void>::to_wasm_module_shared_ptr_result(ret, t_2.live());
            }
            return;
        }
        Self::finish_decoding(ret, this);
        let _result = rt::guard(ret);
        if !Result::<shared_ptr<WasmModule>>::failed(ret) && validate_functions {
            {
                rt::object!(
                    WasmError,
                    validation_error = module_decoder::validate_functions(
                        (*this).module.get(),
                        (*this).enabled_features,
                        wire_bytes,
                        (*this).detected_features
                    )
                );
                if WasmError::to_bool(validation_error) {
                    {
                        rt::temp!(t, WasmError);
                        rt::temp!(t_2, Result<shared_ptr<WasmModule>>);
                        Result::<shared_ptr<WasmModule>>::construct_from_wasm_error(t_2.p(), {
                            WasmError::construct_copy(t.p(), validation_error);
                            t.live()
                        });
                        Result::<shared_ptr<WasmModule>>::assign_move(ret, t_2.live());
                    }
                }
            }
        }
        if FlagValues::DUMP_WASM_MODULE.to_bool() {
            dump_module(wire_bytes, Result::<shared_ptr<WasmModule>>::ok(ret));
        }
        core::mem::forget(_result);
    }
}

pub const WASM_HEADER_SIZE: u32 = 8;

impl ModuleDecoderImpl {
    /// Decodes a single function signature at {start}.
    #[inline]
    pub unsafe fn decode_function_signature_for_testing(
        this: *mut Self,
        start: *const u8,
    ) -> *const Signature<ValueType> {
        (*this).base.pc = start;
        if !Self::expect_u8(this, c"type form".as_ptr(), WASM_FUNCTION_TYPE_CODE) {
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
        if matches!((*segment).element_type, ElementType::ExpressionElements) {
            Self::consume_init_expr(this, module, (*segment).type_, std::ptr::null_mut::<bool>())
        } else {
            ConstantExpression::ref_func(Self::consume_element_func_index(this, module, (*segment).type_))
        }
    }

    #[inline]
    pub unsafe fn shared_module(this: *const Self) -> *const shared_ptr<WasmModule> { &raw const (*this).module }

    #[inline]
    pub unsafe fn has_seen_unordered_section(this: *mut Self, section_code: SectionCode) -> bool {
        ((*this).seen_unordered_sections & 1i32.wrapping_shl(section_code as u32) as u32) != 0
    }

    #[inline]
    pub unsafe fn set_seen_unordered_section(this: *mut Self, section_code: SectionCode) {
        (*this).seen_unordered_sections |= 1i32.wrapping_shl(section_code as u32) as u32;
    }

    /// Calculate individual global offsets and total size of globals table. This
    /// function should be called after all globals have been defined, which is
    /// after the import section and the global section, but before the global
    /// offsets are accessed, e.g. by the function compilers. The moment when this
    /// function should be called is not well-defined, as the global section may
    /// not exist. Therefore this function is called multiple times.
    #[inline]
    pub unsafe fn calculate_global_offsets(this: *mut Self, module: *mut WasmModule) {
        if VectorWasmGlobal::empty(&raw const (*module).globals)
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
            VectorWasmGlobal::begin(&raw mut (*module).globals).__i,
            VectorWasmGlobal::end(&raw mut (*module).globals).__i,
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
                untagged_index = ((untagged_index as i32).wrapping_add(size).wrapping_sub(1) & !(size - 1)) as u32; // align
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
        let pos = (*this).base.pc;
        let sig_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"signature index".as_ptr()) },
        };
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)(
                (*this).tracer,
                pos,
                rt::ptr_diff((*this).base.pc, pos) as u32,
            );
        }
        if !WasmModule::has_signature(module, sig_index) {
            Decoder::errorf_str_str_str::<u32, i32>(
                this as *mut Decoder,
                pos,
                c"no signature at index %u (%d types)".as_ptr(),
                sig_index.base.index,
                VectorTypeDefinition::size(&raw const (*module).types) as i32,
            );
            *sig = std::ptr::null::<Signature<ValueType>>();
            return ModuleTypeIndex { base: TypeIndex { index: 0 } };
        }
        *sig = WasmModule::signature(module, sig_index);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description_7)((*this).tracer, *sig);
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        sig_index
    }

    #[inline]
    pub unsafe fn consume_tag_sig_index(
        this: *mut Self,
        module: *mut WasmModule,
        sig: *mut *const Signature<ValueType>,
    ) -> ModuleTypeIndex {
        let pos = (*this).base.pc;
        let sig_index = Self::consume_sig_index(this, module, sig);
        if !(*this).enabled_features.has_wasmfx()
            && !(*sig).is_null()
            && Signature::<ValueType>::return_count(*sig) != 0
        {
            Decoder::errorf_str_3::<ModuleTypeIndex>(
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
        let p = (*this).base.pc;
        let count = Decoder::consume_u32v_with_tracer(this as *mut Decoder, name, (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, count);
            if count == 1 {
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
            } else {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
        }
        if count as usize > maximum {
            Decoder::errorf_str_str_2::<*const i8, u32, usize>(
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
        vector: *mut vector<T, allocator<T>>,
        ptr: *mut *mut T,
    ) -> u32 {
        let pos = (*this).base.pc;
        let index = Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"index".as_ptr(), (*this).tracer);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
            ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, index);
        }
        if index as usize >= vector::<T, allocator<T>>::size(vector) {
            Decoder::errorf_str_4::<*const i8, u32, i32, *const i8>(
                this as *mut Decoder,
                pos,
                c"%s index %u out of bounds (%d entr%s)".as_ptr(),
                name,
                index,
                vector::<T, allocator<T>>::size(vector) as i32,
                if vector::<T, allocator<T>>::size(vector) == 1 { c"y".as_ptr() } else { c"ies".as_ptr() },
            );
            *ptr = std::ptr::null_mut::<T>();
            return 0;
        }
        *ptr = vector::<T, allocator<T>>::index(vector, index as usize);
        index
    }

    #[inline]
    pub unsafe fn consume_limits_byte_memory(this: *mut Self) -> LimitsByte {
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)((*this).tracer, (*this).base.pc, 1);
        }
        let limits = LimitsByte {
            flags: Decoder::consume_u8(
                this as *mut Decoder,
                if LimitsByteType::Memory == LimitsByteType::Memory {
                    c"memory limits flags".as_ptr()
                } else {
                    c"table limits flags".as_ptr()
                },
            ),
        };
        if !limits.is_valid() {
            Decoder::errorf_str_str_str::<*const i8, u8>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid %s limits flags 0x%x".as_ptr(),
                if LimitsByteType::Memory == LimitsByteType::Memory { c"memory".as_ptr() } else { c"table".as_ptr() },
                limits.flags,
            );
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&limits.is_shared()) {
            // V8 does not support shared memory without a maximum.
            if !limits.has_maximum() {
                Decoder::error_with_pc(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"shared memory must have a maximum defined".as_ptr(),
                );
            }
            // TODO(42204563): Implement proper handling of shared memories when
            // Shared Everything is enabled.
        }
        if !(*this).tracer.is_null() {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&limits.is_shared()) {
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c" shared".as_ptr());
            }
            if limits.is_64bit() {
                ((**((*this).tracer as *const *const ITracerVtable)).description)(
                    (*this).tracer,
                    if LimitsByteType::Memory == LimitsByteType::Memory {
                        c" mem64".as_ptr()
                    } else {
                        c" table64".as_ptr()
                    },
                );
            }
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                if limits.has_maximum() { c" with maximum".as_ptr() } else { c" no maximum".as_ptr() },
            );
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        limits
    }

    #[inline]
    pub unsafe fn consume_limits_byte_table(this: *mut Self) -> LimitsByte {
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)((*this).tracer, (*this).base.pc, 1);
        }
        let limits = LimitsByte {
            flags: Decoder::consume_u8(
                this as *mut Decoder,
                if LimitsByteType::Table == LimitsByteType::Memory {
                    c"memory limits flags".as_ptr()
                } else {
                    c"table limits flags".as_ptr()
                },
            ),
        };
        if !limits.is_valid() {
            Decoder::errorf_str_str_str::<*const i8, u8>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid %s limits flags 0x%x".as_ptr(),
                if LimitsByteType::Table == LimitsByteType::Memory { c"memory".as_ptr() } else { c"table".as_ptr() },
                limits.flags,
            );
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&limits.is_shared()) {
            if !(*this).enabled_features.has_shared() {
                // table
                Decoder::error_with_pc(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"invalid table limits flags".as_ptr(),
                );
            } else {
                // TODO(42204563): Support shared tables.
                Decoder::error_with_pc(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).sub(1),
                    c"shared tables are not supported yet".as_ptr(),
                );
            }
        }
        if !(*this).tracer.is_null() {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&limits.is_shared()) {
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c" shared".as_ptr());
            }
            if limits.is_64bit() {
                ((**((*this).tracer as *const *const ITracerVtable)).description)(
                    (*this).tracer,
                    if LimitsByteType::Table == LimitsByteType::Memory {
                        c" mem64".as_ptr()
                    } else {
                        c" table64".as_ptr()
                    },
                );
            }
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                if limits.has_maximum() { c" with maximum".as_ptr() } else { c" no maximum".as_ptr() },
            );
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        limits
    }

    #[inline]
    pub unsafe fn consume_table_flags(this: *mut Self, table: *mut WasmTable) {
        let limits = Self::consume_limits_byte_table(this);
        (*table).has_maximum_size = limits.has_maximum();
        (*table).shared = limits.is_shared();
        (*table).address_type = limits.address_type();
        if WasmTable::is_table64(table) {
            WasmDetectedFeatures::add_memory64((*this).detected_features);
        }
    }

    #[inline]
    pub unsafe fn consume_memory_flags(this: *mut Self, memory: *mut WasmMemory) {
        let limits = Self::consume_limits_byte_memory(this);
        (*memory).has_maximum_pages = limits.has_maximum();
        (*memory).is_shared = limits.is_shared();
        (*memory).address_type = limits.address_type();
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*memory).is_shared) {
            WasmDetectedFeatures::add_shared_memory((*this).detected_features);
        }
        if WasmMemory::is_memory64(memory) {
            WasmDetectedFeatures::add_memory64((*this).detected_features);
        }
    }

    #[inline]
    pub unsafe fn consume_global_flags(this: *mut Self) -> PairBoolSharedFlag {
        let flags = Decoder::consume_u8(this as *mut Decoder, c"global flags".as_ptr());
        if (flags as i32 & !3) != 0 {
            Decoder::errorf_str_3::<u8>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid global flags 0x%x".as_ptr(),
                flags,
            );
            return PairBoolSharedFlag::with_u1(false, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        }
        let mutability = (flags & 1) != 0;
        let shared = (flags & 2) != 0;
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)((*this).tracer, (*this).base.pc.sub(1), 1); // The flags byte.
            if shared {
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c" shared".as_ptr());
            }
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                if mutability { c" mutable".as_ptr() } else { c" immutable".as_ptr() },
            );
        }
        if shared && !(*this).enabled_features.has_shared() {
            Decoder::errorf_str_3::<u8>(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"invalid global flags 0x%x".as_ptr(),
                flags,
            );
            return PairBoolSharedFlag::with_u1(false, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        }
        if shared {
            // TODO(42204563): Support shared globals.
            Decoder::error_with_pc(
                this as *mut Decoder,
                Decoder::pc(this as *const Decoder).sub(1),
                c"shared globals are not supported yet".as_ptr(),
            );
            return PairBoolSharedFlag::with_u1(false, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        }
        PairBoolSharedFlag::with_u1(mutability, StrongAlias::<SharedFlagTag, bool>::new(shared))
    }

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
        type_: ResizableLimitsType,
    ) {
        let mut pos = Decoder::pc(this as *const Decoder);
        // Note that even if we read the values as 64-bit value, all V8 limits are
        // still within uint32_t range.
        let initial_64: usize = if matches!(type_, ResizableLimitsType::_64BitLimits) {
            Decoder::consume_u64v(this as *mut Decoder, c"initial size".as_ptr(), (*this).tracer)
        } else {
            Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"initial size".as_ptr(), (*this).tracer) as usize
        };
        if initial_64 > max_initial as usize {
            Decoder::errorf_str_str::<*const i8, usize, u32>(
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
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, *initial);
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        if has_maximum {
            pos = Decoder::pc(this as *const Decoder);
            let maximum_64: usize = if matches!(type_, ResizableLimitsType::_64BitLimits) {
                Decoder::consume_u64v(this as *mut Decoder, c"maximum size".as_ptr(), (*this).tracer)
            } else {
                Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"maximum size".as_ptr(), (*this).tracer)
                    as usize
            };
            if maximum_64 > max_maximum {
                Decoder::errorf_str_str::<*const i8, usize, usize>(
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
                Decoder::errorf_str_str::<*const i8, usize, u32>(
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
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description_4)((*this).tracer, *maximum);
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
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
            Decoder::errorf_str_str_2::<*const i8, u8, u8>(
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
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line_if_non_empty)((*this).tracer);
        }
        // To avoid initializing a {WasmFullDecoder} for the most common
        // expressions, we replicate their decoding and validation here. The
        // manually handled cases correspond to {ConstantExpression}'s kinds.
        // We need to make sure to check that the expression ends in {EXPR_END};
        // otherwise, it is just the first operand of a composite expression, and we
        // fall back to the default case.
        if !Decoder::more(this as *const Decoder) {
            Decoder::error_with_msg(this as *mut Decoder, c"Beyond end of code".as_ptr());
            return ConstantExpression::new();
        }
        match *Decoder::pc(this as *const Decoder) as WasmOpcode {
            EXPR_I32_CONST => {
                let pair { first: value, second: length } = Decoder::read_i32v::<*const i8, FullValidationTag>(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).add(1),
                    c"i32.const".as_ptr(),
                );
                if Decoder::failed(this as *const Decoder) {
                    return ConstantExpression::new();
                }
                if Decoder::lookahead(this as *mut Decoder, 1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                    if !is_subtype_of_value_type(WASM_I32.to_value_type(), expected, module) {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            Decoder::errorf_str_str_str::<*const i8, *const i8>(
                                this as *mut Decoder,
                                Decoder::pc(this as *const Decoder).add(1),
                                c"type error in constant expression[0] (expected %s, got %s)".as_ptr(),
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t_2.p(), &raw const expected.base);
                                    t_2.live()
                                }),
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t_3.p(), WASM_I32_STATIC.p() as *const ValueTypeBase);
                                    t_3.live()
                                }),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    if !(*this).tracer.is_null() {
                        ((**((*this).tracer as *const *const ITracerVtable)).initializer_expression)(
                            (*this).tracer,
                            (*this).base.pc,
                            (*this).base.pc.offset(length as isize).add(2),
                            rt::same_bytes(WASM_I32.to_value_type()),
                        );
                    }
                    Decoder::consume_bytes(this as *mut Decoder, length.wrapping_add(2), c"skip".as_ptr());
                    return ConstantExpression::i32_const(value);
                }
            }
            EXPR_REF_FUNC => {
                let pair { first: index, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).add(1),
                    c"ref.func".as_ptr(),
                );
                if Decoder::failed(this as *const Decoder) {
                    return ConstantExpression::new();
                }
                if Decoder::lookahead(this as *mut Decoder, 1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                    if index as usize >= VectorWasmFunction::size(&raw const (*module).functions) {
                        Decoder::errorf_str_3::<u32>(
                            this as *mut Decoder,
                            Decoder::pc(this as *const Decoder).add(1),
                            c"function index %u out of bounds".as_ptr(),
                            index,
                        );
                        return ConstantExpression::new();
                    }
                    let functype = (*VectorWasmFunction::index(&raw mut (*module).functions, index as usize)).sig_index;
                    let functype_is_shared = (*WasmModule::type_(module, functype)).is_shared;
                    let mut type_ =
                        ValueType::ref_module_type_index(functype, functype_is_shared, RefTypeKind::Function);
                    if (*this).enabled_features.has_custom_descriptors()
                        && (index >= (*module).num_imported_functions
                            || (*VectorWasmFunction::index(&raw mut (*module).functions, index as usize)).exact)
                    {
                        type_ = type_.as_exact(Exactness::Exact);
                    }
                    if !is_subtype_of_value_type(type_, expected, module) {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            Decoder::errorf_str_str_str::<*const i8, *const i8>(
                                this as *mut Decoder,
                                Decoder::pc(this as *const Decoder).add(1),
                                c"type error in constant expression[0] (expected %s, got %s)".as_ptr(),
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t_2.p(), &raw const expected.base);
                                    t_2.live()
                                }),
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t_3.p(), &raw const type_.base);
                                    t_3.live()
                                }),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    (*VectorWasmFunction::index(&raw mut (*module).functions, index as usize)).declared = true;
                    if !(*this).tracer.is_null() {
                        ((**((*this).tracer as *const *const ITracerVtable)).initializer_expression)(
                            (*this).tracer,
                            (*this).base.pc,
                            (*this).base.pc.offset(length as isize).add(2),
                            rt::same_bytes(type_),
                        );
                    }
                    Decoder::consume_bytes(this as *mut Decoder, length.wrapping_add(2), c"skip".as_ptr());
                    return ConstantExpression::ref_func(index);
                }
            }
            EXPR_REF_NULL => {
                let pair { first: mut type_, second: length } = read_heap_type_full_validation_tag(
                    this as *mut Decoder,
                    Decoder::pc(this as *const Decoder).add(1),
                    (*this).enabled_features,
                    (*this).detected_features,
                );
                validate_heap_type::<{ FullValidationTag::VALIDATE }>(
                    this as *mut Decoder,
                    (*this).base.pc,
                    module,
                    type_,
                );
                if Decoder::failed(this as *const Decoder) {
                    return ConstantExpression::new();
                }
                populate(&raw mut type_, module);
                if Decoder::lookahead(this as *mut Decoder, 1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                    if !is_subtype_of_value_type(ValueType::ref_null(type_), expected, module) {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            let mut t_3 = rt::room!(ValueType);
                            rt::temp!(t_4, basic_string<i8>);
                            Decoder::errorf_str_str_str::<*const i8, *const i8>(
                                this as *mut Decoder,
                                Decoder::pc(this as *const Decoder).add(1),
                                c"type error in constant expression[0] (expected %s, got %s)".as_ptr(),
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t_2.p(), &raw const expected.base);
                                    t_2.live()
                                }),
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t_4.p(), {
                                        t_3 = ValueType::ref_null(type_);
                                        &raw const t_3.base
                                    });
                                    t_4.live()
                                }),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    if !(*this).tracer.is_null() {
                        ((**((*this).tracer as *const *const ITracerVtable)).initializer_expression)(
                            (*this).tracer,
                            (*this).base.pc,
                            (*this).base.pc.offset(length as isize).add(2),
                            rt::same_bytes(ValueType::ref_null(type_)),
                        );
                    }
                    Decoder::consume_bytes(this as *mut Decoder, length.wrapping_add(2), c"skip".as_ptr());
                    return ConstantExpression::ref_null(type_);
                }
            }
            _ => {}
        }
        let mut sig = rt::room!(FixedSizeSignature0ValueType1);
        FixedSizeSignature0::<ValueType>::returns(&raw mut sig, expected);
        let body = FunctionBody::new(
            &raw mut sig as *const Signature<ValueType>,
            Decoder::pc_offset(this as *const Decoder),
            (*this).base.pc,
            (*this).base.end,
        );
        let mut detected = WasmDetectedFeatures::new();
        let result: ConstantExpression;
        {
            // We need a scope for the decoder because its destructor resets some Zone
            // elements, which has to be done before we reset the Zone afterwards.
            rt::object!(
                decoder = WasmFullDecoderConstantExpressionInterface::construct_2(
                    &raw mut (*this).init_expr_zone,
                    module,
                    (*this).enabled_features,
                    &raw mut detected,
                    &raw const body,
                    &raw mut module
                )
            );
            let offset = Decoder::pc_offset(this as *const Decoder);
            WasmFullDecoderConstantExpressionInterface::decode_function_body_constant_expression_interface(decoder);
            if !(*this).tracer.is_null() {
                // In case of error, decoder.end() is set to the position right before
                // the byte(s) that caused the error. For debugging purposes, we should
                // print these bytes, but we don't know how many of them there are, so
                // for now we have to guess. For more accurate behavior, we'd have to
                // pass {num_invalid_bytes} to every {decoder->decode_error()} call.
                let end: *const u8 = if Decoder::ok(decoder as *const Decoder) {
                    Decoder::end(decoder as *const Decoder)
                } else {
                    rt::min(Decoder::end(decoder as *const Decoder).add(INVALID_BYTES_GUESS), (*this).base.end)
                };
                ((**((*this).tracer as *const *const ITracerVtable)).initializer_expression)(
                    (*this).tracer,
                    (*this).base.pc,
                    end,
                    rt::same_bytes(expected),
                );
            }
            (*this).base.pc = Decoder::end(decoder as *const Decoder);
            if Decoder::failed(decoder as *const Decoder) {
                Decoder::error_with_offset(
                    this as *mut Decoder,
                    WasmError::offset(Decoder::error(decoder as *const Decoder)),
                    <basic_string<i8>>::c_str(WasmError::message(Decoder::error(decoder as *const Decoder))),
                );
                return ConstantExpression::new();
            }
            if !ConstantExpressionInterface::end_found(WasmFullDecoderConstantExpressionInterface::interface(decoder)) {
                Decoder::error_with_msg(this as *mut Decoder, c"constant expression is missing 'end'".as_ptr());
                return ConstantExpression::new();
            }
            result = ConstantExpression::wire_bytes(
                offset,
                rt::ptr_diff(Decoder::end(decoder as *const Decoder), Decoder::start(decoder as *const Decoder)) as u32,
            );
            if !ends_with_struct_new.is_null() {
                *ends_with_struct_new = ConstantExpressionInterface::ends_with_struct_new(
                    WasmFullDecoderConstantExpressionInterface::interface(decoder),
                );
            }
        }
        // We reset the zone here; its memory is not used anymore, and we do not
        // want memory from all constant expressions to add up.
        Zone::reset(&raw mut (*this).init_expr_zone);
        result
    }
}

/// In case of error, decoder.end() is set to the position right before
/// the byte(s) that caused the error. For debugging purposes, we should
/// print these bytes, but we don't know how many of them there are, so
/// for now we have to guess. For more accurate behavior, we'd have to
/// pass {num_invalid_bytes} to every {decoder->decode_error()} call.
pub const INVALID_BYTES_GUESS: usize = 4;

impl ModuleDecoderImpl {
    /// Read a mutability flag
    #[inline]
    pub unsafe fn consume_mutability(this: *mut Self) -> bool {
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)((*this).tracer, (*this).base.pc, 1);
        }
        let val = Decoder::consume_u8(this as *mut Decoder, c"mutability".as_ptr());
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                if val == 0 {
                    c" immutable".as_ptr()
                } else {
                    (if val == 1 { rt::literal(b" mutable\0") } else { rt::literal(b" invalid\0") }) as *const i8
                },
            );
        }
        if val > 1 {
            Decoder::error_with_pc(this as *mut Decoder, (*this).base.pc.sub(1), c"invalid mutability".as_ptr());
        }
        val != 0
    }

    /// Pass a {module} to get a pre-{populate()}d ValueType. That's safe
    /// when the module's type section has already been fully decoded.
    #[inline]
    pub unsafe fn consume_value_type(this: *mut Self, module: *const WasmModule) -> ValueType {
        let pair { first: mut result, second: length } = read_value_type_full_validation_tag(
            this as *mut Decoder,
            (*this).base.pc,
            (*this).enabled_features,
            (*this).detected_features,
        );
        validate_value_type::<{ FullValidationTag::VALIDATE }>(
            this as *mut Decoder,
            (*this).base.pc,
            (*this).module.get(),
            result,
        );
        if Decoder::ok(this as *const Decoder) && !module.is_null() {
            populate_value_type(&raw mut result, module);
        }
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)((*this).tracer, (*this).base.pc, length);
            ((**((*this).tracer as *const *const ITracerVtable)).description_5)((*this).tracer, rt::same_bytes(result));
        }
        Decoder::consume_bytes(this as *mut Decoder, length, c"value type".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn consume_heap_type(this: *mut Self) -> HeapType {
        let pair { first: heap_type, second: length } = read_heap_type_full_validation_tag(
            this as *mut Decoder,
            (*this).base.pc,
            (*this).enabled_features,
            (*this).detected_features,
        );
        validate_heap_type::<{ FullValidationTag::VALIDATE }>(
            this as *mut Decoder,
            (*this).base.pc,
            (*this).module.get(),
            heap_type,
        );
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)((*this).tracer, (*this).base.pc, length);
            ((**((*this).tracer as *const *const ITracerVtable)).description_6)(
                (*this).tracer,
                rt::same_bytes(heap_type),
            );
        }
        Decoder::consume_bytes(this as *mut Decoder, length, c"heap type".as_ptr());
        heap_type
    }

    #[inline]
    pub unsafe fn consume_storage_type(this: *mut Self) -> ValueType {
        let opcode = Decoder::read_u8::<*const i8, FullValidationTag>(
            this as *mut Decoder,
            Decoder::pc(this as *const Decoder),
            c"expected 1 byte".as_ptr(),
        );
        match opcode {
            I8_CODE => {
                Decoder::consume_bytes_with_tracer(this as *mut Decoder, 1, c" i8".as_ptr(), (*this).tracer);
                WASM_I8.to_value_type()
            }
            I16_CODE => {
                Decoder::consume_bytes_with_tracer(this as *mut Decoder, 1, c" i16".as_ptr(), (*this).tracer);
                WASM_I16.to_value_type()
            }
            _ => {
                // It is not a packed type, so it has to be a value type.
                Self::consume_value_type(this, std::ptr::null::<WasmModule>())
            }
        }
    }

    #[inline]
    pub unsafe fn consume_sig(this: *mut Self) -> *const Signature<ValueType> {
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        // Parse parameter types.
        let param_count = Self::consume_count(this, c"param count".as_ptr(), V8_MAX_WASM_FUNCTION_PARAMS);
        // We don't know the return count yet, so decode the parameters into a
        // temporary SmallVector. This needs to be copied over into the permanent
        // storage later.
        rt::object!(SmallVector<ValueType, 8>, params = <SmallVector<ValueType, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(param_count as usize, rt::zeroed!(allocator<ValueType>)));
        for i in 0..param_count {
            *<SmallVector<ValueType, 8>>::index(params, i as usize) =
                Self::consume_value_type(this, std::ptr::null::<WasmModule>());
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line_if_full)((*this).tracer);
            }
        }
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line_if_non_empty)((*this).tracer);
        }
        // Parse return types.
        let return_count = Self::consume_count(this, c"return count".as_ptr(), V8_MAX_WASM_FUNCTION_RETURNS);
        if return_count > 1 {
            WasmDetectedFeatures::add_multi_value((*this).detected_features);
        }
        // Now that we know the param count and the return count, we can allocate
        // the permanent storage.
        let mut sig_builder = SignatureBuilderFunctionSig::new_wasm_module_signature_storage(
            &raw mut (*(*this).module.arrow()).signature_storage,
            return_count as usize,
            param_count as usize,
        );
        for t in rt::values(<SmallVector<ValueType, 8>>::begin(params), <SmallVector<ValueType, 8>>::end(params)) {
            SignatureBuilderFunctionSig::add_param(&raw mut sig_builder, t);
        }
        for _ in 0..return_count {
            SignatureBuilderFunctionSig::add_return(
                &raw mut sig_builder,
                Self::consume_value_type(this, std::ptr::null::<WasmModule>()),
            );
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line_if_full)((*this).tracer);
            }
        }
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line_if_non_empty)((*this).tracer);
        }
        SignatureBuilderFunctionSig::get(&raw const sig_builder)
    }

    #[inline]
    pub unsafe fn consume_struct(
        this: *mut Self,
        mut is_descriptor: bool,
        mut is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> *const StructType {
        let mut field_count = Self::consume_count(this, c", field count".as_ptr(), V8_MAX_WASM_STRUCT_FIELDS);
        if Decoder::failed(this as *const Decoder) {
            return std::ptr::null::<StructType>();
        }
        let mut fields = WasmModuleSignatureStorage::allocate_array::<ValueType>(
            &raw mut (*(*this).module.arrow()).signature_storage,
            field_count as usize,
        );
        let mut mutabilities = WasmModuleSignatureStorage::allocate_array_bool(
            &raw mut (*(*this).module.arrow()).signature_storage,
            field_count as usize,
        );
        let mut i: u32 = 0;
        while Decoder::ok(this as *const Decoder) && i < field_count {
            *fields.offset(i as isize) = Self::consume_storage_type(this);
            *mutabilities.offset(i as isize) = Self::consume_mutability(this);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            i += 1;
        }
        if Decoder::failed(this as *const Decoder) {
            return std::ptr::null::<StructType>();
        }
        let mut offsets = WasmModuleSignatureStorage::allocate_array::<u32>(
            &raw mut (*(*this).module.arrow()).signature_storage,
            field_count as usize,
        );
        let result = WasmModuleSignatureStorage::make_u32_ref(
            &raw mut (*(*this).module.arrow()).signature_storage,
            &raw mut field_count,
            &raw mut offsets,
            &raw mut fields,
            &raw mut mutabilities,
            &raw mut is_descriptor,
            &raw mut is_shared,
        );
        StructTypeBase::initialize_offsets(result as *mut StructTypeBase);
        result
    }

    #[inline]
    pub unsafe fn consume_array(this: *mut Self, mut is_shared: StrongAlias<SharedFlagTag, bool>) -> *const ArrayType {
        let mut element_type = Self::consume_storage_type(this);
        let mut mutability = Self::consume_mutability(this);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        if Decoder::failed(this as *const Decoder) {
            return std::ptr::null::<ArrayType>();
        }
        WasmModuleSignatureStorage::make_value_type(
            &raw mut (*(*this).module.arrow()).signature_storage,
            &raw mut element_type,
            &raw mut mutability,
            &raw mut is_shared,
        )
    }

    /// Consume the attribute field of an exception.
    #[inline]
    pub unsafe fn consume_exception_attribute(this: *mut Self) -> u32 {
        let pos = (*this).base.pc;
        let attribute = Decoder::consume_u32v(this as *mut Decoder, c"exception attribute".as_ptr());
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).bytes)(
                (*this).tracer,
                pos,
                rt::ptr_diff((*this).base.pc, pos) as u32,
            );
        }
        if attribute != EXCEPTION_ATTRIBUTE {
            Decoder::errorf_str_3::<u32>(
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
        let non_active_mask: u8 = 1 << 0;
        // The mask for the bit in the flag which indicates:
        // - for active tables, if the segment has an explicit table index field.
        // - for non-active tables, whether the table is declarative (vs. passive).
        let has_table_index_or_is_declarative_mask: u8 = 1 << 1;
        // The mask for the bit in the flag which indicates if the functions of this
        // segment are defined as function indices (0) or constant expressions (1).
        let expressions_as_elements_mask: u8 = 1 << 2;
        // The mask for the bit which denotes whether this segment is shared.
        let shared_flag: u8 = 1 << 3;
        let full_mask: u8 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3);
        let flag = Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"flag".as_ptr(), (*this).tracer);
        if (flag & full_mask as u32) != flag {
            Decoder::errorf_str_3::<u32>(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return WasmElemSegment::new();
        }
        let is_shared = StrongAlias::<SharedFlagTag, bool>::from_move((flag & shared_flag as u32) != 0);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) && !(*this).enabled_features.has_shared()
        {
            Decoder::errorf_str_3::<u32>(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return WasmElemSegment::new();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) {
            // TODO(42204563): Support shared element segments.
            Decoder::error_with_pc(
                this as *mut Decoder,
                pos,
                c"shared element segments are not supported yet.".as_ptr(),
            );
            return WasmElemSegment::new();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) {
            (*(*this).module.arrow()).has_shared_part = true;
        }
        let status: WasmElemSegmentStatus = if (flag & non_active_mask as u32) != 0 {
            if (flag & has_table_index_or_is_declarative_mask as u32) != 0 {
                WasmElemSegmentStatus::StatusDeclarative
            } else {
                WasmElemSegmentStatus::StatusPassive
            }
        } else {
            WasmElemSegmentStatus::StatusActive
        };
        let is_active = matches!(status, WasmElemSegmentStatus::StatusActive);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                if matches!(status, WasmElemSegmentStatus::StatusActive) {
                    c"active".as_ptr()
                } else if matches!(status, WasmElemSegmentStatus::StatusPassive) {
                    c"passive,".as_ptr()
                } else {
                    c"declarative,".as_ptr()
                },
            );
        }
        let element_type: ElementType = if (flag & expressions_as_elements_mask as u32) != 0 {
            ElementType::ExpressionElements
        } else {
            ElementType::FunctionIndexElements
        };
        let has_table_index = is_active && (flag & has_table_index_or_is_declarative_mask as u32) != 0;
        let mut table_index: u32 = 0;
        if has_table_index {
            table_index =
                Decoder::consume_u32v_with_tracer(this as *mut Decoder, c", table index".as_ptr(), (*this).tracer);
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description_3)((*this).tracer, table_index);
            }
        }
        if is_active && table_index as usize >= VectorWasmTable::size(&raw const (*(*this).module.arrow()).tables) {
            // If `has_table_index`, we have an explicit table index. Otherwise, we
            // always have the implicit table index 0.
            Decoder::errorf_str_str_str::<*const i8, u32>(
                this as *mut Decoder,
                pos,
                c"out of bounds%s table index %u".as_ptr(),
                if has_table_index { rt::EMPTY.as_ptr() } else { c" implicit".as_ptr() },
                table_index,
            );
            return WasmElemSegment::new();
        }
        let table_type: ValueType = if is_active {
            (*VectorWasmTable::index(&raw mut (*(*this).module.arrow()).tables, table_index as usize)).type_
        } else {
            WASM_BOTTOM.base.to_value_type()
        };
        let mut offset = ConstantExpression::new();
        if is_active {
            if !(*this).tracer.is_null() {
                ((**((*this).tracer as *const *const ITracerVtable)).description)(
                    (*this).tracer,
                    c", offset:".as_ptr(),
                );
                ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
            }
            offset = Self::consume_init_expr(
                this,
                (*this).module.get(),
                (if WasmTable::is_table64(VectorWasmTable::index(
                    &raw mut (*(*this).module.arrow()).tables,
                    table_index as usize,
                )) {
                    WASM_I64
                } else {
                    WASM_I32
                })
                .to_value_type(),
                std::ptr::null_mut::<bool>(),
            );
            // Failed to parse offset initializer, return early.
            if Decoder::failed(this as *const Decoder) {
                return WasmElemSegment::new();
            }
        }
        // Denotes an active segment without table index, type, or element kind.
        let backwards_compatible_mode = is_active && (flag & has_table_index_or_is_declarative_mask as u32) == 0;
        let type_: ValueType;
        if matches!(element_type, ElementType::ExpressionElements) {
            if backwards_compatible_mode {
                type_ = WASM_FUNC_REF.base.to_value_type();
            } else {
                if !(*this).tracer.is_null() {
                    ((**((*this).tracer as *const *const ITracerVtable)).description)(
                        (*this).tracer,
                        c" element type:".as_ptr(),
                    );
                }
                type_ = Self::consume_value_type(this, (*this).module.get());
                if Decoder::failed(this as *const Decoder) {
                    return WasmElemSegment::new();
                }
            }
        } else {
            if !backwards_compatible_mode {
                // We have to check that there is an element kind of type Function. All
                // other element kinds are not valid yet.
                if !(*this).tracer.is_null() {
                    ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c" ".as_ptr());
                }
                let val = Decoder::consume_u8_with_tracer(
                    this as *mut Decoder,
                    c"element type: function".as_ptr(),
                    (*this).tracer,
                );
                if val != EXTERNAL_FUNCTION {
                    Decoder::errorf_str_str_str::<u8, ImportExportKindCode>(
                        this as *mut Decoder,
                        pos,
                        c"illegal element kind 0x%x. Must be 0x%x".as_ptr(),
                        val,
                        EXTERNAL_FUNCTION,
                    );
                    return WasmElemSegment::new();
                }
            }
            type_ = WASM_FUNC_REF.as_non_null().base.to_value_type();
        }
        if is_active && !is_subtype_of_value_type(type_, table_type, (*this).module.get()) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Decoder::errorf_str_str_2::<*const i8, u32, *const i8>(
                    this as *mut Decoder,
                    pos,
                    c"Element segment of type %s is not a subtype of referenced table %u (of type %s)".as_ptr(),
                    <basic_string<i8>>::c_str({
                        ValueTypeBase::name(t.p(), &raw const type_.base);
                        t.live()
                    }),
                    table_index,
                    <basic_string<i8>>::c_str({
                        ValueTypeBase::name(t_2.p(), &raw const table_type.base);
                        t_2.live()
                    }),
                );
            }
            return WasmElemSegment::new();
        }
        // TODO(14616): Is this too restrictive?
        if is_active
            && !strong_alias::eq::<SharedFlagTag>(
                is_shared,
                (*VectorWasmTable::index(&raw mut (*(*this).module.arrow()).tables, table_index as usize)).shared,
            )
        {
            Decoder::error_with_pc(
                this as *mut Decoder,
                pos,
                c"Shared (resp. non-shared) element segments must refer to shared (resp. non-shared) tables".as_ptr(),
            );
            return WasmElemSegment::new();
        }
        let num_elem = Self::consume_count(this, c" number of elements".as_ptr(), max_table_init_entries() as usize);
        if is_active {
            WasmElemSegment::with_shared(
                is_shared,
                type_,
                table_index,
                offset,
                element_type,
                num_elem,
                Decoder::pc_offset(this as *const Decoder),
            )
        } else {
            WasmElemSegment::with_status(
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
    pub unsafe fn consume_data_segment_header(this: *mut Self) -> DataSegmentHeader {
        let pos = Decoder::pc(this as *const Decoder);
        let flag = Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"flag".as_ptr(), (*this).tracer);
        if (flag & !0b1011) != 0 {
            Decoder::errorf_str_3::<u32>(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        let status_flag = flag & 3;
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c": ".as_ptr());
            ((**((*this).tracer as *const *const ITracerVtable)).description)(
                (*this).tracer,
                if status_flag == SegmentFlags::ActiveNoIndex as u32 {
                    c"active no index".as_ptr()
                } else if status_flag == SegmentFlags::Passive as u32 {
                    c"passive".as_ptr()
                } else if status_flag == SegmentFlags::ActiveWithIndex as u32 {
                    c"active with index".as_ptr()
                } else {
                    c"unknown".as_ptr()
                },
            );
        }
        if status_flag != SegmentFlags::ActiveNoIndex as u32
            && status_flag != SegmentFlags::Passive as u32
            && status_flag != SegmentFlags::ActiveWithIndex as u32
        {
            Decoder::errorf_str_3::<u32>(this as *mut Decoder, pos, c"illegal flag value %u".as_ptr(), flag);
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        let is_shared = StrongAlias::<SharedFlagTag, bool>::from_move((flag & 8) != 0);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) && !(*this).enabled_features.has_shared()
        {
            Decoder::errorf_str_3::<u32>(this as *mut Decoder, pos, c"illegal flag value %u.".as_ptr(), flag);
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) {
            // TODO(42204563): Support shared data segments.
            Decoder::error_with_pc(this as *mut Decoder, pos, c"shared data segments are not supported yet.".as_ptr());
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) {
            (*(*this).module.arrow()).has_shared_part = true;
        }
        if !(*this).tracer.is_null() {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) {
                ((**((*this).tracer as *const *const ITracerVtable)).description)((*this).tracer, c" shared".as_ptr());
            }
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        let is_active =
            status_flag == SegmentFlags::ActiveNoIndex as u32 || status_flag == SegmentFlags::ActiveWithIndex as u32;
        let mem_index: u32 = if status_flag == SegmentFlags::ActiveWithIndex as u32 {
            Decoder::consume_u32v_with_tracer(this as *mut Decoder, c"memory index".as_ptr(), (*this).tracer)
        } else {
            0
        };
        let mut offset = ConstantExpression::new();
        if is_active {
            let num_memories = VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories);
            if mem_index as usize >= num_memories {
                Decoder::errorf_str_str_2::<u32, usize, *const i8>(
                    this as *mut Decoder,
                    pos,
                    c"invalid memory index %u for data section (having %zu memor%s)".as_ptr(),
                    mem_index,
                    num_memories,
                    if num_memories == 1 { c"y".as_ptr() } else { c"ies".as_ptr() },
                );
                return DataSegmentHeader {
                    is_active: false,
                    is_shared: rt::zeroed!(StrongAlias<SharedFlagTag, bool>),
                    memory_index: 0,
                    dest_addr: ConstantExpression::new(),
                };
            }
            let expected_type = (if WasmMemory::is_memory64(VectorWasmMemory::index(
                &raw mut (*(*this).module.arrow()).memories,
                mem_index as usize,
            )) {
                WASM_I64
            } else {
                WASM_I32
            })
            .to_value_type();
            offset = Self::consume_init_expr(this, (*this).module.get(), expected_type, std::ptr::null_mut::<bool>());
        }
        DataSegmentHeader { is_active, is_shared, memory_index: mem_index, dest_addr: offset }
    }

    #[inline]
    pub unsafe fn consume_element_func_index(this: *mut Self, module: *mut WasmModule, expected: ValueType) -> u32 {
        let mut func: *mut WasmFunction = std::ptr::null_mut::<WasmFunction>();
        let initial_pc = Decoder::pc(this as *const Decoder);
        let index = Self::consume_func_index(this, module, &raw mut func);
        if !(*this).tracer.is_null() {
            ((**((*this).tracer as *const *const ITracerVtable)).next_line)((*this).tracer);
        }
        if Decoder::failed(this as *const Decoder) {
            return index;
        }
        let entry_type = ValueType::ref_module_type_index(
            (*func).sig_index,
            (*WasmModule::type_(module, (*func).sig_index)).is_shared,
            RefTypeKind::Function,
        );
        if !(WASM_FUNC_REF.base.eq(expected) && !(*this).enabled_features.has_shared()) {
            if !is_subtype_of_value_type(entry_type, expected, module) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    Decoder::errorf_str_str_str::<*const i8, *const i8>(
                        this as *mut Decoder,
                        initial_pc,
                        c"Invalid type in element entry: expected %s, got %s instead.".as_ptr(),
                        <basic_string<i8>>::c_str({
                            ValueTypeBase::name(t.p(), &raw const expected.base);
                            t.live()
                        }),
                        <basic_string<i8>>::c_str({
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImplVtable {
    pub destroy: unsafe fn(*mut ModuleDecoderImpl),
    pub delete: unsafe fn(*mut ModuleDecoderImpl),
    pub on_first_error: unsafe fn(*mut ModuleDecoderImpl),
}

impl rt::Destroy for ModuleDecoderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleDecoderImpl) { ModuleDecoderImpl::destroy(this) }
}

pub static MODULE_DECODER_IMPL_VTABLE: rt::Const<(rt::VTable<ModuleDecoderImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleDecoderImplVtable {
            destroy: ModuleDecoderImpl::destroy,
            delete: |p0| unsafe {
                ModuleDecoderImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: ModuleDecoderImpl::on_first_error,
        },
    },));

impl Call<WasmExport, WasmExport, bool> for DecodeExportSectionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: WasmExport, b: WasmExport) -> bool {
        DecodeExportSectionClosure::call(this, a, b)
    }
}
