// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder-impl.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{fwrite, stderr};
use crate::lib::algorithm::stable_sort;
use crate::lib::array::array;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{CompilationPriorities, MapU32PairCallTargetVector, MapU32PairU8};
use crate::lib::memory::{allocator, make_shared, shared_ptr};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::{TreeNodeCompilationPriority, TreeNodeU32PairCallTargetVector, TreeNodeU32PairU8};
use crate::lib::tuple::{get_mut_0, get_mut_1, get_mut_2_2, tuple};
use crate::lib::unordered_map::BranchHintInfo;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorU32PairU32, VectorU32Tuple, vector};
use crate::src::base::strong_alias;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::small_vector::{CallTargetVector, SmallVector};
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig, SignatureBuilder};
use crate::src::common::globals::{BITS_PER_BYTE, BranchHint, MAX_UINT32, MAX_UINT64};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::strings::unicode::{Utf8, Utf8Variant, Wtf8};
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::printf;
use crate::src::wasm::module_decoder;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::constant_expression_interface::{ConstantExpressionInterface, ConstantExpressionInterfaceValue};
use crate::src::wasm::decoder::{Decoder, FullValidationTag, ITracer, NO_TRACE};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::{
    DecodingMode, WasmFullDecoder, populate, populate_value_type, read_heap_type_full_validation_tag,
    read_value_type_full_validation_tag, validate_heap_type, validate_value_type,
};
use crate::src::wasm::module_decoder::{is_valid_section_code, section_name};
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{
    Exactness, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, TypeIndex, ValueType, WASM_BOTTOM, WASM_FUNC_REF,
    WASM_I16, WASM_I32, WASM_I32_STATIC, WASM_I64, WASM_I8,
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
    AddressType, CompilationPriority, ElementType, TruncatedUserString, TypeDefinition, WasmDebugSymbols,
    WasmDebugSymbolsType, WasmElemSegment, WasmElemSegmentStatus, WasmExport, WasmFunction, WasmGlobal, WasmImport,
    WasmMemory, WasmModule, WasmTable, WasmTag, WireBytesRef, get_wire_bytes_hash, update_computed_information,
};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_CONST, EXPR_REF_FUNC, EXPR_REF_NULL, WasmOpcode};
use crate::src::wasm::wasm_result::{Result, VoidResult, WasmError};
use crate::src::wasm::wasm_subtyping::{is_subtype_of_value_type, valid_subtype_definition};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

macro_rules! trace {
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_DECODER.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_DECODER.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2));
        }
    };
}
pub(crate) use trace;

#[inline]
pub unsafe fn external_kind_name(kind: ImportExportKindCode) -> Ptr<i8> {
    match kind {
        EXTERNAL_FUNCTION => return c"function".p(),
        EXTERNAL_TABLE => return c"table".p(),
        EXTERNAL_MEMORY => return c"memory".p(),
        EXTERNAL_GLOBAL => return c"global".p(),
        EXTERNAL_TAG => return c"tag".p(),
        EXTERNAL_EXACT_FUNCTION => return c"exact function".p(),
        _ => {}
    }
    c"unknown".p()
}

#[inline]
pub unsafe fn validate_utf8(decoder: Ptr<Decoder>, string: WireBytesRef) -> bool {
    // All callers call `consume_string()` first, which checks the length.
    rt::dcheck!(string.length() as usize <= V8_MAX_WASM_STRING_LENGTH);
    Utf8::validate_encoding(
        decoder.start().offset(decoder.get_buffer_relative_offset(string.offset()) as isize),
        string.length() as usize,
    )
}

/// Reads a length-prefixed string, checking that it is within bounds. Returns
/// the offset of the string, and the length as an out parameter.
#[inline]
pub unsafe fn consume_string_with_tracer(
    decoder: Ptr<Decoder>,
    grammar: Utf8Variant,
    name: Ptr<i8>,
    tracer: Ptr<ITracer>,
) -> WireBytesRef {
    if !tracer.is_null() {
        tracer.description(name);
        tracer.description(c" ".p());
    }
    let length_start = decoder.pc();
    let length = decoder.consume_u32v_with_tracer(c"length".p(), tracer);
    if !tracer.is_null() {
        tracer.description(c": ".p());
        tracer.description_u32(length);
        tracer.next_line();
    }
    if length as usize > V8_MAX_WASM_STRING_LENGTH {
        decoder.errorf_str_with_2_args(
            length_start,
            c"Invalid string length %d, must be less than %d\n".p(),
            length,
            V8_MAX_WASM_STRING_LENGTH,
        );
    }
    let offset = decoder.pc_offset();
    let string_start = decoder.pc();
    // Consume bytes before validation to guarantee that the string is not oob.
    if length > 0 {
        if !tracer.is_null() {
            tracer.bytes(decoder.pc(), length);
            tracer.description(name);
            tracer.description(c": ".p());
            tracer.description_with_length(decoder.pc().cast(), length as usize);
            tracer.next_line();
        }
        decoder.consume_bytes(length, name);
        if decoder.ok() {
            match grammar {
                Utf8Variant::LossyUtf8 => {}
                Utf8Variant::Utf8 => {
                    if !Utf8::validate_encoding(string_start, length as usize) {
                        decoder.errorf_str_with_arg(string_start, c"%s: no valid UTF-8 string".p(), name);
                    }
                }
                Utf8Variant::Wtf8 => {
                    if !Wtf8::validate_encoding(string_start, length as usize) {
                        decoder.errorf_str_with_arg(string_start, c"%s: no valid WTF-8 string".p(), name);
                    }
                }
                Utf8Variant::Utf8NoTrap => {
                    unreachable!();
                }
            }
        }
    }
    WireBytesRef::with_offset(offset, if decoder.failed() { 0 } else { length })
}

#[inline]
pub unsafe fn consume_string(decoder: Ptr<Decoder>, grammar: Utf8Variant, name: Ptr<i8>) -> WireBytesRef {
    consume_string_with_tracer(decoder, grammar, name, *NO_TRACE.p())
}

#[inline]
pub unsafe fn consume_utf8_string(decoder: Ptr<Decoder>, name: Ptr<i8>, tracer: Ptr<ITracer>) -> WireBytesRef {
    consume_string_with_tracer(decoder, Utf8Variant::Utf8, name, tracer)
}

#[inline]
pub unsafe fn identify_unknown_section_internal(decoder: Ptr<Decoder>, tracer: Ptr<ITracer>) -> SectionCode {
    let string = consume_utf8_string(decoder, c"section name".p(), tracer);
    if decoder.failed() {
        return UNKNOWN_SECTION_CODE;
    }
    let section_name_start = decoder.start().offset(decoder.get_buffer_relative_offset(string.offset()) as isize);
    if FlagValues::TRACE_WASM_DECODER.to_value() {
        printf(
            c"  +%d  section name        : \"%.*s\"\n".p(),
            rt::va!(
                rt::ptr_diff(section_name_start, decoder.start()) as i32,
                if string.length() < 20 { string.length() } else { 20u32 },
                section_name_start
            ),
        );
    }
    let name_vec = string_view::with_value(section_name_start.cast(), string.length() as usize);
    for special_section in rt::each_in(SPECIAL_SECTIONS.p()) {
        if eq(name_vec, special_section.first) {
            return special_section.second;
        }
    }
    UNKNOWN_SECTION_CODE
}

pub static SPECIAL_SECTIONS: rt::Const<[pair<string_view, SectionCode>; 10]> = rt::Const::new([
    pair::<string_view, SectionCode> {
        first: string_view { __data: NAME_STRING.p().cast(), __size: rt::len(NAME_STRING.p()) - 1, _of: PhantomData },
        second: NAME_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: SOURCE_MAPPING_URL_STRING.p().cast(),
            __size: rt::len(SOURCE_MAPPING_URL_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: SOURCE_MAPPING_URL_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: INST_TRACE_STRING.p().cast(),
            __size: rt::len(INST_TRACE_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: INST_TRACE_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: BRANCH_HINTS_STRING.p().cast(),
            __size: rt::len(BRANCH_HINTS_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: BRANCH_HINTS_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: COMPILATION_PRIORITY_STRING.p().cast(),
            __size: rt::len(COMPILATION_PRIORITY_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: COMPILATION_PRIORITY_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: INSTRUCTION_FREQUENCIES_STRING.p().cast(),
            __size: rt::len(INSTRUCTION_FREQUENCIES_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: INST_FREQUENCIES_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: CALL_TARGETS_STRING.p().cast(),
            __size: rt::len(CALL_TARGETS_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: CALL_TARGETS_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: DEBUG_INFO_STRING.p().cast(),
            __size: rt::len(DEBUG_INFO_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: DEBUG_INFO_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: EXTERNAL_DEBUG_INFO_STRING.p().cast(),
            __size: rt::len(EXTERNAL_DEBUG_INFO_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: EXTERNAL_DEBUG_INFO_SECTION_CODE,
    },
    pair::<string_view, SectionCode> {
        first: string_view {
            __data: BUILD_ID_STRING.p().cast(),
            __size: rt::len(BUILD_ID_STRING.p()) - 1,
            _of: PhantomData,
        },
        second: BUILD_ID_SECTION_CODE,
    },
]);

/// An iterator over the sections in a wasm binary module.
/// Automatically skips all unknown sections.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSectionIterator {
    pub decoder: Ptr<Decoder>,
    pub tracer: Ptr<ITracer>,
    pub section_code: SectionCode,
    pub section_start: Ptr<u8>,
    pub payload_start: Ptr<u8>,
    pub section_end: Ptr<u8>,
}

impl WasmSectionIterator {
    #[inline]
    pub unsafe fn new(decoder: Ptr<Decoder>, tracer: Ptr<ITracer>) -> Self {
        let this = Self {
            decoder,
            tracer,
            section_code: UNKNOWN_SECTION_CODE,
            section_start: decoder.pc(),
            payload_start: Ptr::null(),
            section_end: decoder.pc(),
        };
        this.next();
        this
    }

    #[inline]
    pub unsafe fn more(&self) -> bool { self.decoder.ok() && self.decoder.more() }

    #[inline]
    pub unsafe fn section_code(&self) -> SectionCode { self.section_code }

    #[inline]
    pub unsafe fn section_start(&self) -> Ptr<u8> { self.section_start }

    #[inline]
    pub unsafe fn section_length(&self) -> u32 { rt::ptr_diff(self.section_end, self.section_start) as u32 }

    #[inline]
    pub unsafe fn payload(&self) -> Vector<u8> { Vector::with_data(self.payload_start, self.payload_length() as usize) }

    #[inline]
    pub unsafe fn payload_length(&self) -> u32 { rt::ptr_diff(self.section_end, self.payload_start) as u32 }

    /// Advances to the next section, checking that decoding the current section
    /// stopped at {section_end_}.
    #[inline]
    pub unsafe fn advance(&self, move_to_section_end: bool) {
        if move_to_section_end && self.decoder.pc() < self.section_end {
            self.decoder.consume_bytes(rt::ptr_diff(self.section_end, self.decoder.pc()) as u32, c"skip".p());
        }
        if self.decoder.pc() != self.section_end {
            let msg: Ptr<i8> = if self.decoder.pc() < self.section_end { c"shorter".p() } else { c"longer".p() };
            self.decoder.errorf_str_with_3_args(
                self.decoder.pc(),
                c"section was %s than expected size (%u bytes expected, %zu decoded)".p(),
                msg,
                self.section_length(),
                rt::ptr_diff(self.decoder.pc(), self.section_start) as usize,
            );
        }
        self.next();
    }

    /// Reads the section code/name at the current position and sets up
    /// the embedder fields.
    #[inline]
    pub unsafe fn next(&self) {
        if !self.decoder.more() {
            self.m().section_code = UNKNOWN_SECTION_CODE;
            return;
        }
        self.m().section_start = self.decoder.pc();
        // Empty line before next section.
        if !self.tracer.is_null() {
            self.tracer.next_line();
        }
        let mut section_code = self.decoder.consume_u8_with_tracer(c"section kind".p(), self.tracer);
        if !self.tracer.is_null() {
            self.tracer.description(c": ".p());
            self.tracer.description(section_name(section_code as SectionCode));
            self.tracer.next_line();
        }
        // Read and check the section size.
        let section_length = self.decoder.consume_u32v_with_tracer(c"section length".p(), self.tracer);
        if !self.tracer.is_null() {
            self.tracer.description_u32(section_length);
            self.tracer.next_line();
        }
        self.m().payload_start = self.decoder.pc();
        self.m().section_end = self.payload_start.offset(section_length as isize);
        if section_length > self.decoder.available_bytes() {
            self.decoder.errorf_str_with_4_args(
                self.section_start,
                c"section (code %u, \"%s\") extends past end of the module (length %u, remaining bytes %u)".p(),
                section_code,
                section_name(section_code as SectionCode),
                section_length,
                self.decoder.available_bytes(),
            );
            self.m().section_end = self.payload_start;
        }
        if section_code as i32 == UNKNOWN_SECTION_CODE as i32 {
            // Check for known custom sections.
            // To identify the unknown section we set the end of the decoder bytes to
            // the end of the custom section, so that we do not read the section name
            // beyond the end of the section.
            let module_end = self.decoder.end();
            self.decoder.set_end(self.section_end);
            section_code = identify_unknown_section_internal(self.decoder, self.tracer) as u8;
            if self.decoder.ok() {
                self.decoder.set_end(module_end);
            }
            // As a side effect, the above function will forward the decoder to after
            // the identifier string.
            self.m().payload_start = self.decoder.pc();
        } else if !is_valid_section_code(section_code) {
            self.decoder.errorf_str_with_arg(self.decoder.pc(), c"unknown section code #0x%02x".p(), section_code);
        }
        self.m().section_code = if self.decoder.failed() { UNKNOWN_SECTION_CODE } else { section_code as SectionCode };
        if self.section_code == UNKNOWN_SECTION_CODE && self.section_end > self.decoder.pc() {
            // Skip to the end of the unknown section.
            let remaining = rt::ptr_diff(self.section_end, self.decoder.pc()) as u32;
            self.decoder.consume_bytes_with_tracer(remaining, c"section payload".p(), self.tracer);
        }
    }
}

#[inline]
pub unsafe fn dump_module(module_bytes: Vector<u8>, ok: bool) {
    rt::scoped!(string, path = string::new());
    if !V8_FLAGS.dump_wasm_module_path.to_value().is_null() {
        path.assign_str_2(V8_FLAGS.dump_wasm_module_path.to_value());
        if path.size() != 0 && !OS::is_directory_separator(*path.index_mut(path.size().wrapping_sub(1))) {
            path.add_assign_i8(OS::directory_separator());
        }
    }
    // File are named `<hash>.{ok,failed}.wasm`.
    // Limit the hash to 8 characters (32 bits).
    let hash = get_wire_bytes_hash(module_bytes) as u32;
    rt::local!(buf, array<i8, 32>);
    snprintf(span::from_array_mut(buf), c"%08x.%s.wasm".p(), rt::va!(hash, if ok { c"ok".p() } else { c"failed".p() }));
    path.add_assign_2(buf.data_mut());
    let mut rv: usize = 0;
    let file = OS::f_open(path.c_str(), c"wb".p());
    if !file.is_null() {
        rv = fwrite(module_bytes.begin().raw() as *const rt::c_void, module_bytes.size(), 1, file.raw());
        fclose(file);
    }
    if rv != 1 {
        rt::object!(os = OFStream::construct(*stderr.p()));
        print_string(print_str(os.cast(), c"Error while dumping wasm file to ".p()), path.p()).shl(Some(endl_plain));
    }
}

/// The main logic for decoding the bytes of a module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDecoderImpl {
    pub base: Decoder,
    pub enabled_features: WasmEnabledFeatures,
    pub detected_features: Ptr<WasmDetectedFeatures>,
    pub module: shared_ptr<WasmModule>,
    pub module_start: Ptr<u8>,
    pub module_end: Ptr<u8>,
    pub tracer: Ptr<ITracer>,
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
    pub inst_traces: VectorU32Tuple,
}

rt::derives!(ModuleDecoderImpl, base: Decoder);
// We store next_ordered_section_ as uint8_t instead of SectionCode so that
// we can increment it. This static_assert should make sure that SectionCode
// does not get bigger than uint8_t accidentally.
const _: () = assert!(size_of::<u8>() == size_of::<SectionCode>(), "type mismatch");
const _: () =
    assert!(BITS_PER_BYTE as usize * size_of::<u32>() > LAST_KNOWN_MODULE_SECTION as usize, "not enough bits");

impl ModuleDecoderImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ModuleDecoderImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MODULE_DECODER_IMPL_VTABLE));
        self.inst_traces.destroy();
        self.init_expr_zone.destroy();
        self.allocator.destroy();
        self.module.destroy();
        Decoder::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataSegmentHeader {
    pub is_active: bool,
    pub is_shared: SharedFlag,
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
    pub unsafe fn is_shared(self) -> SharedFlag {
        if (self.flags & 2) != 0 { SharedFlag::new(true) } else { SharedFlag::new(false) }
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
        &self,
        enabled_features: WasmEnabledFeatures,
        wire_bytes: Vector<u8>,
        detected_features: Ptr<WasmDetectedFeatures>,
        tracer: Ptr<ITracer>,
    ) {
        *self.p().cast::<Decoder>().m() = Decoder::new(wire_bytes, 0);
        self.m().vptr = Ptr::new(rt::table!(MODULE_DECODER_IMPL_VTABLE));
        self.m().enabled_features = enabled_features;
        self.m().detected_features = detected_features;
        self.m().module = make_shared::<WasmModule>();
        self.m().module_start = wire_bytes.begin();
        self.m().module_end = wire_bytes.end();
        self.m().tracer = tracer;
        self.m().next_ordered_section = FIRST_SECTION_IN_MODULE as u8;
        self.m().seen_unordered_sections = 0;
        self.allocator.construct();
        self.init_expr_zone.construct(self.allocator.p(), c"constant expr. zone".p());
        self.m().inst_traces = VectorU32Tuple::new();
    }

    #[inline]
    pub unsafe fn on_first_error(&self) {
        self.m().pc = self.end; // On error, terminate section decoding loop.
    }

    #[inline]
    pub unsafe fn decode_module_header(&self, bytes: Vector<u8>) {
        if self.failed() {
            return;
        }
        self.reset(bytes, 0);
        let mut pos = self.pc;
        let magic_word = self.consume_u32(c"wasm magic".p(), self.tracer);
        if !self.tracer.is_null() {
            self.tracer.next_line();
        }
        if magic_word != WASM_MAGIC {
            self.errorf_str_u32(
                pos,
                c"expected magic word %02x %02x %02x %02x, found %02x %02x %02x %02x".p(),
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
        pos = self.pc;
        let magic_version = self.consume_u32(c"wasm version".p(), self.tracer);
        if !self.tracer.is_null() {
            self.tracer.next_line();
        }
        if magic_version != WASM_VERSION {
            self.errorf_str_u32(
                pos,
                c"expected version %02x %02x %02x %02x, found %02x %02x %02x %02x".p(),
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
    pub unsafe fn check_section_order(&self, section_code: SectionCode) -> bool {
        // Check the order of ordered sections.
        if section_code >= FIRST_SECTION_IN_MODULE && section_code < FIRST_UNORDERED_SECTION {
            if (section_code as i32) < self.next_ordered_section as i32 {
                self.errorf_str_with_arg::<Ptr<i8>>(
                    self.pc(),
                    c"unexpected section <%s>".p(),
                    section_name(section_code),
                );
                return false;
            }
            self.m().next_ordered_section = (section_code as u8).wrapping_add(1);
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
        rt::dcheck!(FIRST_UNORDERED_SECTION <= section_code);
        rt::dcheck!(LAST_KNOWN_MODULE_SECTION >= section_code);
        // Check that unordered sections don't appear multiple times.
        if self.has_seen_unordered_section(section_code) {
            self.errorf_str_with_arg::<Ptr<i8>>(
                self.pc(),
                c"Multiple %s sections not allowed".p(),
                section_name(section_code),
            );
            return false;
        }
        self.set_seen_unordered_section(section_code);
        // Define a helper to ensure that sections <= {before} appear before the
        // current unordered section, and everything >= {after} appears after it.
        let check_order = move |before: SectionCode, after: SectionCode| -> bool {
            rt::dcheck!(before < after);
            if self.next_ordered_section as i32 > after as i32 {
                self.errorf_str_with_2_args::<Ptr<i8>, Ptr<i8>>(
                    self.pc(),
                    c"The %s section must appear before the %s section".p(),
                    section_name(section_code),
                    section_name(after),
                );
                return false;
            }
            if self.next_ordered_section as i32 <= before as i32 {
                self.m().next_ordered_section = (before as u8).wrapping_add(1);
            }
            true
        };
        // Now check the ordering constraints of specific unordered sections.
        match section_code {
            DATA_COUNT_SECTION_CODE => check_order(ELEMENT_SECTION_CODE, CODE_SECTION_CODE),
            TAG_SECTION_CODE => check_order(MEMORY_SECTION_CODE, GLOBAL_SECTION_CODE),
            STRING_REF_SECTION_CODE => {
                // TODO(12868): If there's a tag section, assert that we're after the
                // tag section.
                check_order(MEMORY_SECTION_CODE, GLOBAL_SECTION_CODE)
            }
            _ => true,
        }
    }

    #[inline]
    pub unsafe fn decode_section(&self, section_code: SectionCode, bytes: Vector<u8>, offset: u32) {
        if self.failed() {
            return;
        }
        self.reset(bytes, offset);
        trace!(c"Section: %s\n".p(), section_name(section_code));
        trace!(c"Decode Section %p - %p\n".p(), bytes.begin(), bytes.end());
        if !self.check_section_order(section_code) {
            return;
        }
        match section_code {
            UNKNOWN_SECTION_CODE => {}
            TYPE_SECTION_CODE => {
                self.decode_type_section();
            }
            IMPORT_SECTION_CODE => {
                self.decode_import_section();
            }
            FUNCTION_SECTION_CODE => {
                self.decode_function_section();
            }
            TABLE_SECTION_CODE => {
                self.decode_table_section();
            }
            MEMORY_SECTION_CODE => {
                self.decode_memory_section();
            }
            GLOBAL_SECTION_CODE => {
                self.decode_global_section();
            }
            EXPORT_SECTION_CODE => {
                self.decode_export_section();
            }
            START_SECTION_CODE => {
                self.decode_start_section();
            }
            CODE_SECTION_CODE => {
                self.decode_code_section();
            }
            ELEMENT_SECTION_CODE => {
                self.decode_element_section();
            }
            DATA_SECTION_CODE => {
                self.decode_data_section();
            }
            NAME_SECTION_CODE => {
                self.decode_name_section();
            }
            SOURCE_MAPPING_URL_SECTION_CODE => {
                self.decode_source_mapping_url_section();
            }
            DEBUG_INFO_SECTION_CODE => {
                *self.module.debug_symbols.index_mut(WasmDebugSymbolsType::EmbeddedDWARF as usize).m() =
                    WasmDebugSymbols { type_: WasmDebugSymbolsType::EmbeddedDWARF, external_url: WireBytesRef::new() };
                self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, c".debug_info".p());
            }
            EXTERNAL_DEBUG_INFO_SECTION_CODE => {
                self.decode_external_debug_info_section();
            }
            BUILD_ID_SECTION_CODE => {
                self.decode_build_id_section();
            }
            INST_TRACE_SECTION_CODE => {
                if self.enabled_features.has_instruction_tracing() {
                    self.decode_inst_trace_section();
                } else {
                    // Ignore this section when feature is disabled. It is an optional
                    // custom section anyways.
                    self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
                }
            }
            BRANCH_HINTS_SECTION_CODE => {
                self.decode_branch_hints_section();
            }
            COMPILATION_PRIORITY_SECTION_CODE => {
                if self.enabled_features.has_compilation_hints() {
                    self.decode_compilation_priority_section();
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
                }
            }
            INST_FREQUENCIES_SECTION_CODE => {
                if self.enabled_features.has_compilation_hints() {
                    self.decode_instruction_frequencies_section();
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
                }
            }
            CALL_TARGETS_SECTION_CODE => {
                if self.enabled_features.has_compilation_hints() {
                    self.decode_call_targets_section();
                } else {
                    // Ignore this section when feature was disabled. It is an optional
                    // custom section anyways.
                    self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
                }
            }
            DATA_COUNT_SECTION_CODE => {
                self.decode_data_count_section();
            }
            TAG_SECTION_CODE => {
                self.decode_tag_section();
            }
            STRING_REF_SECTION_CODE => {
                if self.enabled_features.has_stringref() {
                    self.decode_string_ref_section();
                } else {
                    self.errorf_str_with_arg::<Ptr<i8>>(
                        self.pc(),
                        c"unexpected section <%s> (enable with --wasm-stringref)".p(),
                        section_name(section_code),
                    );
                }
            }
            _ => {
                self.errorf_str_with_arg::<Ptr<i8>>(
                    self.pc(),
                    c"unexpected section <%s>".p(),
                    section_name(section_code),
                );
                return;
            }
        }
        if self.pc() != bytes.end() {
            let msg: Ptr<i8> = if self.pc() < bytes.end() { c"shorter".p() } else { c"longer".p() };
            self.errorf_str_with_3_args::<Ptr<i8>, usize, usize>(
                self.pc(),
                c"section was %s than expected size (%zu bytes expected, %zu decoded)".p(),
                msg,
                bytes.size(),
                rt::ptr_diff(self.pc(), bytes.begin()) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn type_kind_name(kind: u8) -> Ptr<i8> {
        match kind {
            // clang-format off
            WASM_FUNCTION_TYPE_CODE => c"func".p(),
            WASM_STRUCT_TYPE_CODE => c"struct".p(),
            WASM_ARRAY_TYPE_CODE => c"array".p(),
            WASM_CONT_TYPE_CODE => c"cont".p(),
            _ => c"unknown".p(),
        }
    }

    #[inline]
    pub unsafe fn consume_base_type_definition(&self, is_descriptor: bool, is_shared: SharedFlag) -> TypeDefinition {
        let is_final = true;
        let kind = self.consume_u8_with_tracer(c" kind".p(), self.tracer);
        if !self.tracer.is_null() {
            self.tracer.description(c": ".p());
            self.tracer.description(Self::type_kind_name(kind));
        }
        match kind {
            WASM_FUNCTION_TYPE_CODE => {
                let sig = self.consume_sig();
                if sig.is_null() {
                    check!(!self.ok(), c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::with_sig(sig, NO_SUPER_TYPE, is_final, is_shared)
            }
            WASM_STRUCT_TYPE_CODE => {
                self.module.m().is_wasm_gc = true;
                let type_ = self.consume_struct(is_descriptor, is_shared);
                if type_.is_null() {
                    check!(!self.ok(), c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::with_type(type_, NO_SUPER_TYPE, is_final, is_shared)
            }
            WASM_ARRAY_TYPE_CODE => {
                self.module.m().is_wasm_gc = true;
                let type_ = self.consume_array(is_shared);
                if type_.is_null() {
                    check!(!self.ok(), c"!ok()");
                    return TypeDefinition::new();
                }
                TypeDefinition::with_type_array_type(type_, NO_SUPER_TYPE, is_final, is_shared)
            }
            WASM_CONT_TYPE_CODE => {
                if !self.enabled_features.has_wasmfx() {
                    self.error_with_pc(
                        self.pc().sub(1),
                        c"core stack switching not enabled (enable with --wasm-wasmfx)".p(),
                    );
                    return TypeDefinition::new();
                }
                // TODO(clemensb): Clarify whether cont types take a heaptype (s33) or a
                // typeidx (u32v); see
                // https://github.com/WebAssembly/stack-switching/issues/157.
                let pos = self.pc();
                let hp = self.consume_heap_type();
                if !hp.has_index() || hp.is_exact() {
                    self.error_with_pc(pos, c"cont type must refer to a signature index".p());
                    return TypeDefinition::new();
                }
                let type_ = self.module.signature_storage.make(Ptr::to(&mut hp.ref_index()));
                TypeDefinition::with_type_cont_type(type_, NO_SUPER_TYPE, is_final, is_shared)
            }
            _ => {
                if !self.tracer.is_null() {
                    self.tracer.next_line();
                }
                self.errorf_str_with_arg::<u8>(self.pc().sub(1), c"unknown type form: %d".p(), kind);
                TypeDefinition::new()
            }
        }
    }

    #[inline]
    pub unsafe fn consume_described_type(&self, is_descriptor: bool, is_shared: SharedFlag) -> TypeDefinition {
        let kind = self.read_u8::<FullValidationTag, Ptr<i8>>(self.pc(), c"type kind".p());
        if kind == WASM_DESCRIPTOR_CODE {
            if !self.enabled_features.has_custom_descriptors() {
                self.error_with_pc(self.pc(), c"descriptor types need --wasm-custom-descriptors".p());
                return TypeDefinition::new();
            }
            self.detected_features.add_custom_descriptors();
            self.consume_bytes_with_tracer(1, Ptr::new(rt::EMPTY.as_ptr()), self.tracer);
            let pos = self.pc();
            let descriptor = self.consume_u32v_with_tracer(c" descriptor".p(), self.tracer);
            if descriptor as usize >= self.module.types.size() {
                self.errorf_str_with_arg::<u32>(pos, c"descriptor type index %u is out of bounds".p(), descriptor);
                return TypeDefinition::new();
            }
            if !self.tracer.is_null() {
                self.tracer.description_u32(descriptor);
            }
            if !self.tracer.is_null() {
                self.tracer.next_line();
            }
            let mut type_ = self.consume_base_type_definition(is_descriptor, is_shared);
            if type_.kind != TypeDefinition::STRUCT {
                self.error_with_pc(pos.sub(1), c"'descriptor' may only be used with structs".p());
                return TypeDefinition::new();
            }
            type_.descriptor = ModuleTypeIndex { base: TypeIndex { index: descriptor } };
            type_
        } else {
            self.consume_base_type_definition(is_descriptor, is_shared)
        }
    }

    #[inline]
    pub unsafe fn consume_describing_type(&self, current_type_index: usize, is_shared: SharedFlag) -> TypeDefinition {
        let kind = self.read_u8::<FullValidationTag, Ptr<i8>>(self.pc(), c"type kind".p());
        if kind == WASM_DESCRIBES_CODE {
            if !self.enabled_features.has_custom_descriptors() {
                self.error_with_pc(self.pc(), c"descriptor types need --wasm-custom-descriptors".p());
                return TypeDefinition::new();
            }
            self.detected_features.add_custom_descriptors();
            self.consume_bytes_with_tracer(1, Ptr::new(rt::EMPTY.as_ptr()), self.tracer);
            let pos = self.pc();
            let describes = self.consume_u32v_with_tracer(c" describes".p(), self.tracer);
            if describes as usize >= current_type_index {
                self.error_with_pc(pos, c"types can only describe previously-declared types".p());
                return TypeDefinition::new();
            }
            if !self.tracer.is_null() {
                self.tracer.description_u32(describes);
            }
            if !self.tracer.is_null() {
                self.tracer.next_line();
            }
            let mut type_ = self.consume_described_type(true, is_shared);
            if type_.kind != TypeDefinition::STRUCT {
                self.error_with_pc(pos.sub(1), c"'describes' may only be used with structs".p());
                return TypeDefinition::new();
            }
            type_.describes = ModuleTypeIndex { base: TypeIndex { index: describes } };
            type_
        } else {
            self.consume_described_type(false, is_shared)
        }
    }

    #[inline]
    pub unsafe fn consume_shared_type(&self, current_type_index: usize) -> TypeDefinition {
        let kind = self.read_u8::<FullValidationTag, Ptr<i8>>(self.pc(), c"type kind".p());
        if kind == SHARED_FLAG_CODE {
            if !self.enabled_features.has_shared() {
                self.errorf_str_with_arg::<u8>(
                    self.pc().sub(1),
                    c"unknown type form: %d, enable with --wasm-shared".p(),
                    kind,
                );
                return TypeDefinition::new();
            }
            self.module.m().has_shared_part = true;
            self.consume_bytes_with_tracer(1, c" shared".p(), self.tracer);
            let type_ = self.consume_describing_type(current_type_index, SharedFlag::new(true));
            // DCHECK(type.is_shared || failed());
            if type_.kind == TypeDefinition::FUNCTION || type_.kind == TypeDefinition::CONT {
                // TODO(42204563): Support shared functions/continuations.
                self.error_with_pc(self.pc().sub(1), c"shared functions/continuations are not supported yet".p());
                return TypeDefinition::new();
            }
            type_
        } else {
            self.consume_describing_type(current_type_index, SharedFlag::new(false))
        }
    }

    /// {current_type_index} is the index of the type that's being decoded.
    /// Any supertype must have a lower index.
    #[inline]
    pub unsafe fn consume_subtype_definition(&self, current_type_index: usize) -> TypeDefinition {
        let kind = self.read_u8::<FullValidationTag, Ptr<i8>>(self.pc(), c"type kind".p());
        if kind == WASM_SUBTYPE_CODE || kind == WASM_SUBTYPE_FINAL_CODE {
            self.module.m().is_wasm_gc = true;
            let is_final = kind == WASM_SUBTYPE_FINAL_CODE;
            self.consume_bytes_with_tracer(
                1,
                if is_final { c" subtype final, ".p() } else { c" subtype extensible, ".p() },
                self.tracer,
            );
            let maximum_supertypes: u32 = 1;
            let supertype_count = self.consume_count(c"supertype count".p(), maximum_supertypes as usize);
            let mut supertype = NO_SUPER_TYPE.index;
            if supertype_count == 1 {
                supertype = self.consume_u32v_with_tracer(c"supertype".p(), self.tracer);
                if supertype as usize >= current_type_index {
                    self.errorf_with_2_args::<usize, u32>(
                        c"type %u: invalid supertype %u".p(),
                        current_type_index,
                        supertype,
                    );
                    return TypeDefinition::new();
                }
                if !self.tracer.is_null() {
                    self.tracer.description_u32(supertype);
                    self.tracer.next_line();
                }
            }
            let mut type_ = self.consume_shared_type(current_type_index);
            type_.supertype = ModuleTypeIndex { base: TypeIndex { index: supertype } };
            type_.is_final = is_final;
            type_
        } else {
            self.consume_shared_type(current_type_index)
        }
    }

    #[inline]
    pub unsafe fn decode_type_section(&self) {
        let type_canon = get_type_canonicalizer();
        let types_count = self.consume_count(c"types count".p(), V8_MAX_WASM_TYPES);
        let mut i: u32 = 0;
        while self.ok() && i < types_count {
            trace!(c"DecodeType[%d] module+%d\n".p(), i, rt::ptr_diff(self.pc, self.start) as i32);
            let kind = self.read_u8::<FullValidationTag, Ptr<i8>>(self.pc(), c"type kind".p());
            let initial_size = self.module.types.size();
            let mut group_size: u32 = 1;
            if kind == WASM_RECURSIVE_TYPE_GROUP_CODE {
                self.module.m().is_wasm_gc = true;
                let rec_group_offset = self.pc_offset();
                self.consume_bytes_with_tracer(1, c"rec. group definition".p(), self.tracer);
                if !self.tracer.is_null() {
                    self.tracer.next_line();
                }
                group_size = self.consume_count(c"recursive group size".p(), V8_MAX_WASM_TYPES);
                if !self.tracer.is_null() {
                    self.tracer.rec_group_offset(rec_group_offset, group_size);
                }
            }
            if initial_size.wrapping_add(group_size as usize) > V8_MAX_WASM_TYPES {
                self.errorf_str_with_arg::<usize>(
                    self.pc(),
                    c"Type definition count exceeds maximum %zu".p(),
                    V8_MAX_WASM_TYPES,
                );
                return;
            }
            // We need to resize types before decoding the type definitions in this
            // group, so that the correct type size is visible to type definitions.
            self.module.types.resize(initial_size.wrapping_add(group_size as usize));
            for j in 0..group_size {
                if !self.tracer.is_null() {
                    self.tracer.type_offset(self.pc_offset());
                }
                let type_ = self.consume_subtype_definition(initial_size.wrapping_add(j as usize));
                if self.failed() {
                    return;
                }
                *self.module.types.index_mut(initial_size.wrapping_add(j as usize)).m() = type_;
            }
            self.finalize_recgroup(group_size, type_canon);
            if kind == WASM_RECURSIVE_TYPE_GROUP_CODE && !self.tracer.is_null() {
                self.tracer.description(c"end of rec. group".p());
                self.tracer.next_line();
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn finalize_recgroup(&self, group_size: u32, type_canon: Ptr<TypeCanonicalizer>) {
        // Now that we have decoded the entire recgroup, check its validity,
        // initialize additional data, and canonicalize it:
        // - check supertype validity
        // - propagate subtyping depths
        // - validate is_shared bits and set up RefTypeKind fields
        let module = self.module.get();
        let end_index = module.types.size() as u32;
        let start_index = end_index.wrapping_sub(group_size);
        let mut i = start_index;
        while self.ok() && i < end_index {
            let type_def = self.module.types.index_mut(i as usize);
            let is_shared = type_def.is_shared;
            match type_def.kind {
                TypeDefinition::FUNCTION => {
                    let all = type_def.function_sig.all();
                    let count = all.size();
                    let storage = all.begin();
                    let mut j: u32 = 0;
                    while (j as usize) < count {
                        populate_value_type(storage.offset(j as isize), module);
                        let type_ = *storage.offset(j as isize);
                        if *is_shared.to_ref() && !*type_.is_shared().to_ref() {
                            rt::dcheck!(self.enabled_features.has_shared());
                            let retcount = type_def.function_sig.return_count() as u32;
                            let param_or_return: Ptr<i8> = if j < retcount { c"return".p() } else { c"parameter".p() };
                            let index: u32 = if j < retcount { j } else { j.wrapping_sub(retcount) };
                            // {pc} isn't very accurate, it's pointing at the end of the
                            // recgroup. So to ease debugging, we print the type's index.
                            {
                                let pc = self.pc;
                                rt::object!(string, t = type_.name());
                                self.errorf_str::<u32, Ptr<i8>, u32>(
                                    pc,
                                    c"Type %u: shared signature must have shared %s types, actual type for %s %d is %s"
                                        .p(),
                                    i,
                                    param_or_return,
                                    param_or_return,
                                    index,
                                    t.c_str(),
                                );
                            }
                            return;
                        }
                        j = j.wrapping_add(1);
                    }
                }
                TypeDefinition::STRUCT => {
                    let count = (*type_def.struct_type()).field_count() as usize;
                    let storage = (*type_def.struct_type()).fields().begin_2();
                    let mut j: u32 = 0;
                    while (j as usize) < count {
                        populate_value_type(storage.offset(j as isize), module);
                        let type_ = *storage.offset(j as isize);
                        if *is_shared.to_ref() && !*type_.is_shared().to_ref() {
                            {
                                let pc = self.pc;
                                rt::object!(string, t = type_.name());
                                self.errorf_str_with_3_args::<u32, u32, Ptr<i8>>(pc, c"Type %u: shared struct must have shared field types, actual type for field %d is %s".p(), i, j, t.c_str());
                            }
                            return;
                        }
                        j += 1;
                    }
                    if type_def.descriptor.valid() {
                        let descriptor = module.type_(type_def.descriptor);
                        if descriptor.describes.index != i {
                            let d = type_def.descriptor.index;
                            self.errorf_str_with_4_args::<u32, u32, u32, u32>(
                                self.pc,
                                c"Type %u has descriptor %u but %u doesn't describe %u".p(),
                                i,
                                d,
                                d,
                                i,
                            );
                            return;
                        }
                        if !strong_alias::eq(descriptor.is_shared, type_def.is_shared) {
                            self.errorf_str_with_2_args::<u32, u32>(
                                self.pc,
                                c"Type %u and its descriptor %u must have same sharedness".p(),
                                i,
                                type_def.descriptor.index,
                            );
                            return;
                        }
                        if descriptor.is_final != type_def.is_final {
                            self.errorf_str_with_2_args::<u32, u32>(
                                self.pc,
                                c"Type %u and its descriptor %u must have same finality".p(),
                                i,
                                type_def.descriptor.index,
                            );
                            return;
                        }
                    }
                    if type_def.describes.valid() {
                        if module.type_(type_def.describes).descriptor.index != i {
                            let d = type_def.describes.index;
                            self.errorf_str_with_4_args::<u32, u32, u32, u32>(
                                self.pc,
                                c"Type %u describes %u but %u isn't a descriptor for %u".p(),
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
                    populate_value_type((*type_def.array_type()).element_type_writable_ptr(), module);
                    let type_ = (*type_def.array_type()).element_type();
                    if *is_shared.to_ref() && !*type_.is_shared().to_ref() {
                        {
                            let pc = self.pc;
                            rt::object!(string, t = type_.name());
                            self.errorf_str_with_2_args::<u32, Ptr<i8>>(
                                pc,
                                c"Type %u: shared array must have shared element type, actual element type is %s".p(),
                                i,
                                t.c_str(),
                            );
                        }
                        return;
                    }
                }
                TypeDefinition::CONT => {
                    let contfun_typeid = (*type_def.cont_type()).contfun_typeindex();
                    let contfun_type = *self.module.types.index_mut(contfun_typeid.index as usize);
                    if contfun_type.kind != TypeDefinition::FUNCTION {
                        {
                            let pc = self.pc;
                            rt::object!(string, t = self.module.heap_type(contfun_typeid).name());
                            self.errorf_str_with_2_args::<u32, Ptr<i8>>(
                                pc,
                                c"Type %u: cont type must refer to a signature index, actual type is %s".p(),
                                i,
                                t.c_str(),
                            );
                        }
                        return;
                    }
                    if *is_shared.to_ref() && !*contfun_type.is_shared.to_ref() {
                        {
                            let pc = self.pc;
                            rt::object!(string, t = self.module.heap_type(contfun_typeid).name());
                            self.errorf_str_with_arg::<Ptr<i8>>(
                                pc,
                                c"Type %u: shared cont type must refer to a shared signature, actual type is %s".p(),
                                t.c_str(),
                            );
                        }
                        return;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        module.isorecursive_canonical_type_ids.resize(end_index as usize);
        type_canon.add_recursive_group_wasm_module(module, group_size);
        let mut i = start_index;
        while self.ok() && i < end_index {
            'next: {
                let type_def = self.module.types.index_mut(i as usize);
                let explicit_super = type_def.supertype;
                if !explicit_super.valid() {
                    // No supertype.
                    break 'next;
                }
                rt::dcheck!(explicit_super.index < i); // Checked during decoding.
                let depth = (module.type_(explicit_super).subtyping_depth as u32).wrapping_add(1);
                type_def.m().subtyping_depth = depth as u8;
                rt::dcheck!(depth >= 0);
                if depth > V8_MAX_RTT_SUBTYPING_DEPTH {
                    self.errorf_with_arg::<u32>(c"type %u: subtyping depth is greater than allowed".p(), i);
                    return;
                }
                // This check is technically redundant; we include for the improved error
                // message.
                if module.type_(explicit_super).is_final {
                    self.errorf_with_2_args::<u32, u32>(c"type %u extends final type %u".p(), i, explicit_super.index);
                    return;
                }
                if !valid_subtype_definition(ModuleTypeIndex { base: TypeIndex { index: i } }, explicit_super, module) {
                    self.errorf_with_2_args::<u32, u32>(
                        c"type %u has invalid explicit supertype %u".p(),
                        i,
                        explicit_super.index,
                    );
                    return;
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn get_import_group_count(&self, is_compact_encoding_by_type: bool) -> u32 {
        let count: u32 =
            if is_compact_encoding_by_type { self.consume_count(c"count".p(), V8_MAX_WASM_IMPORTS) } else { 1 };
        if self.module.import_table.size().wrapping_add(count as usize) > V8_MAX_WASM_IMPORTS {
            self.errorf_str_with_arg::<usize>(
                self.pc,
                c"Exceeding maximum number of imports (%u)".p(),
                V8_MAX_WASM_IMPORTS,
            );
            return 0;
        }
        // We don't know the cumulative size of import groups up front. Usually,
        // a std::vector's exponential growth behavior should do a good job;
        // in case of very large import groups we can help it with an explicit
        // reservation.
        let table = self.module.import_table.p();
        if count as usize > table.capacity() {
            table.reserve(table.capacity().wrapping_add(count as usize));
        }
        count
    }

    #[inline]
    pub unsafe fn add_import(
        &self,
        module_name: WireBytesRef,
        field_name: WireBytesRef,
        kind: ImportExportKindCode,
        is_compact_encoding_by_type: bool,
    ) -> Ptr<WasmImport> {
        if !self.tracer.is_null() && is_compact_encoding_by_type {
            self.tracer.import_offset(self.pc_offset());
        }
        let name: WireBytesRef = if is_compact_encoding_by_type {
            consume_utf8_string(self.p().cast(), c"field name".p(), self.tracer)
        } else {
            field_name
        };
        self.module.import_table.push_back(Ptr::to(&mut WasmImport { module_name, field_name: name, kind, index: 0 }));
        self.module.import_table.back_mut()
    }

    #[inline]
    pub unsafe fn decode_single_or_group_import(
        &self,
        module_name: WireBytesRef,
        field_name: WireBytesRef,
        kind: ImportExportKindCode,
        is_compact_encoding_by_type: bool,
    ) {
        if !self.tracer.is_null() {
            self.tracer.description(c": ".p());
            self.tracer.description(external_kind_name(kind));
        }
        match kind {
            EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => 'switch: {
                // ===== Imported function ===========================================
                if kind == EXTERNAL_EXACT_FUNCTION && !self.enabled_features.has_custom_descriptors() {
                    self.errorf_str_with_arg::<ImportExportKindCode>(
                        self.pc.sub(1),
                        c"Invalid import kind %d, enable with --wasm-custom-descriptors".p(),
                        kind,
                    );
                    break 'switch;
                }
                let mut sig = Ptr::<FunctionSig>::null();
                let sig_index = self.consume_sig_index(self.module.get(), sig.p());
                let count = self.get_import_group_count(is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while self.ok() && i < count {
                    let import = self.add_import(module_name, field_name, kind, is_compact_encoding_by_type);
                    import.m().index = self.module.functions.size() as u32;
                    let p = self.module.num_imported_functions.p();
                    *p.m() = (*p).wrapping_add(1);
                    self.module.functions.push_back(Ptr::to(&mut WasmFunction {
                        sig,
                        func_index: import.index,
                        sig_index,
                        code: WireBytesRef::new(),
                        imported: true,
                        exported: false,
                        declared: false,
                        exact: false,
                    }));
                    if kind == EXTERNAL_EXACT_FUNCTION {
                        self.module.functions.back_mut().m().exact = true;
                        self.detected_features.add_custom_descriptors();
                    }
                    i += 1;
                }
            }
            EXTERNAL_TABLE => 'switch: {
                // ===== Imported table ==============================================
                let type_position = self.pc();
                let type_ = self.consume_value_type(self.module.get());
                if !type_.is_ref() {
                    {
                        rt::object!(string, t = type_.name());
                        self.errorf_str_with_arg::<Ptr<i8>>(type_position, c"Invalid table type %s".p(), t.c_str());
                    }
                    break 'switch;
                }
                let mut table_template = WasmTable {
                    type_,
                    initial_size: 0,
                    maximum_size: 0,
                    has_maximum_size: false,
                    address_type: AddressType::I32,
                    shared: SharedFlag::new(false),
                    imported: true,
                    exported: false,
                    initial_value: ConstantExpression::new(),
                };
                let start_table_import_index = self.module.tables.size() as u32;
                self.consume_table_flags(table_template.p());
                // DCHECK_IMPLIES(table_template.shared, enabled_features.has_shared() || !ok());
                if *table_template.shared.to_ref() && self.enabled_features.has_shared() {
                    self.module.m().has_shared_part = true;
                    if !*type_.is_shared().to_ref() {
                        {
                            rt::object!(string, t = type_.name());
                            self.errorf_str_with_2_args::<u32, Ptr<i8>>(
                                type_position,
                                c"Shared table %i must have shared element type, actual type %s".p(),
                                start_table_import_index,
                                t.c_str(),
                            );
                        }
                        return;
                    }
                }
                let no_maximum = MAX_UINT64;
                self.consume_resizable_limits(
                    c"table".p(),
                    c"elements".p(),
                    max_table_size(),
                    table_template.initial_size.p(),
                    table_template.has_maximum_size,
                    no_maximum,
                    table_template.maximum_size.p(),
                    if table_template.is_table64() {
                        ResizableLimitsType::_64BitLimits
                    } else {
                        ResizableLimitsType::_32BitLimits
                    },
                );
                let count = self.get_import_group_count(is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while self.ok() && i < count {
                    let import = self.add_import(module_name, field_name, kind, is_compact_encoding_by_type);
                    import.m().index = self.module.tables.size() as u32;
                    let p = self.module.num_imported_tables.p();
                    *p.m() = (*p).wrapping_add(1);
                    self.module.tables.push_back_copy_3(table_template.p());
                    i += 1;
                }
            }
            EXTERNAL_MEMORY => 'switch: {
                // ===== Imported memory =============================================
                let mut memory_template = WasmMemory::new();
                self.consume_memory_flags(memory_template.p());
                let max_pages =
                    if memory_template.is_memory64() { SPEC_MAX_MEMORY64_PAGES } else { SPEC_MAX_MEMORY32_PAGES }
                        as u32;
                self.consume_resizable_limits(
                    c"memory".p(),
                    c"pages".p(),
                    max_pages,
                    memory_template.initial_pages.p(),
                    memory_template.has_maximum_pages,
                    max_pages as usize,
                    memory_template.maximum_pages.p(),
                    if memory_template.is_memory64() {
                        ResizableLimitsType::_64BitLimits
                    } else {
                        ResizableLimitsType::_32BitLimits
                    },
                );
                let count = self.get_import_group_count(is_compact_encoding_by_type);
                const { assert!(V8_MAX_WASM_MEMORIES <= MAX_UINT32 as usize) };
                if self.module.memories.size().wrapping_add(count as usize) > V8_MAX_WASM_MEMORIES {
                    self.errorf_str_with_arg::<usize>(
                        self.pc,
                        c"At most %u imported memories are supported".p(),
                        V8_MAX_WASM_MEMORIES,
                    );
                    break 'switch;
                }
                let mut i: u32 = 0;
                while self.ok() && i < count {
                    let import = self.add_import(module_name, field_name, kind, is_compact_encoding_by_type);
                    let mem_index = self.module.memories.size() as u32;
                    import.m().index = mem_index;
                    self.module.memories.push_back_copy_3(memory_template.p());
                    let memory = self.module.memories.back_mut();
                    memory.m().index = mem_index;
                    memory.m().imported = true;
                    i += 1;
                }
            }
            EXTERNAL_GLOBAL => 'switch: {
                // ===== Imported global =============================================
                let type_ = self.consume_value_type(self.module.get());
                let pair { first: mutability, second: shared } = self.consume_global_flags();
                if self.failed() {
                    break 'switch;
                }
                if *shared.to_ref() && !*type_.is_shared().to_ref() {
                    self.error_with_msg(c"shared imported global must have shared type".p());
                    break 'switch;
                }
                let count = self.get_import_group_count(is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while self.ok() && i < count {
                    let import = self.add_import(module_name, field_name, kind, is_compact_encoding_by_type);
                    import.m().index = self.module.globals.size() as u32;
                    // set later in calculate_global_offsets
                    self.module.globals.push_back(Ptr::to(&mut {
                        let mut v = rt::room!(WasmGlobal);
                        v.type_ = type_;
                        v.mutability = mutability;
                        v.init = ConstantExpression::new();
                        *v.index_in_buffer().m() = 0;
                        v.shared = shared;
                        v.imported = true;
                        v.exported = false;
                        v.initializer_ends_with_struct_new = false;
                        v
                    }));
                    let p = self.module.num_imported_globals.p();
                    *p.m() = (*p).wrapping_add(1);
                    if *shared.to_ref() {
                        self.module.m().has_shared_part = true;
                    }
                    if mutability {
                        let p_2 = self.module.num_imported_mutable_globals.p();
                        *p_2.m() = (*p_2).wrapping_add(1);
                    }
                    if !self.tracer.is_null() {
                        self.tracer.next_line();
                    }
                    i += 1;
                }
            }
            EXTERNAL_TAG => {
                // ===== Imported tag ================================================
                let mut tag_sig: Ptr<FunctionSig> = Ptr::null();
                self.consume_exception_attribute(); // Attribute ignored for now.
                let sig_index = self.consume_tag_sig_index(self.module.get(), tag_sig.p());
                let count = self.get_import_group_count(is_compact_encoding_by_type);
                let mut i: u32 = 0;
                while self.ok() && i < count {
                    let import = self.add_import(module_name, field_name, kind, is_compact_encoding_by_type);
                    import.m().index = self.module.tags.size() as u32;
                    let p = self.module.num_imported_tags.p();
                    *p.m() = (*p).wrapping_add(1);
                    self.module.tags.emplace_back_with_2_args_3(tag_sig, sig_index);
                    i += 1;
                }
            }
            _ => {
                self.errorf_str_with_arg::<ImportExportKindCode>(self.pc, c"unknown import kind 0x%02x".p(), kind);
            }
        }
    }

    #[inline]
    pub unsafe fn decode_import_section(&self) {
        let import_table_count = self.consume_count(c"imports count".p(), V8_MAX_WASM_IMPORTS);
        let mut i: u32 = 0;
        while self.ok() && i < import_table_count {
            trace!(c"DecodeImportTable[%d] module+%d\n".p(), i, rt::ptr_diff(self.pc, self.start) as i32);
            let start_offset = self.pc_offset();
            let module_name = consume_utf8_string(self.p().cast(), c"module name".p(), self.tracer);
            let field_name = consume_utf8_string(self.p().cast(), c"field name".p(), self.tracer);
            let kind = self.consume_u8_with_tracer(c"kind or compact flag".p(), self.tracer);
            if kind == COMPACT_IMPORT_BY_MODULE && field_name.length() == 0 {
                if !self.enabled_features.has_compact_imports() {
                    self.errorf_str_with_arg::<u8>(
                        self.pc.sub(1),
                        c"Invalid import kind %d, enable with --wasm-compact-imports".p(),
                        kind,
                    );
                    break;
                }
                let compact_import_table_count =
                    self.consume_count(c"compact_imports_1 count".p(), V8_MAX_WASM_IMPORTS);
                let mut ic: u32 = 0;
                while self.ok() && ic < compact_import_table_count {
                    if !self.tracer.is_null() {
                        self.tracer.import_offset(self.pc_offset());
                    }
                    let field_name_compact = consume_utf8_string(self.p().cast(), c"field name".p(), self.tracer);
                    let kind_compact = self.consume_u8_with_tracer(c"kind".p(), self.tracer);
                    self.decode_single_or_group_import(module_name, field_name_compact, kind_compact, false);
                    ic += 1;
                }
            } else if kind == COMPACT_IMPORT_BY_MODULE_AND_TYPE && field_name.length() == 0 {
                if !self.enabled_features.has_compact_imports() {
                    self.errorf_str_with_arg::<u8>(
                        self.pc.sub(1),
                        c"Invalid import kind %d, enable with --wasm-compact-imports".p(),
                        kind,
                    );
                    break;
                }
                let kind_compact = self.consume_u8_with_tracer(c"kind".p(), self.tracer);
                self.decode_single_or_group_import(module_name, WireBytesRef::new(), kind_compact, true);
            } else {
                // Process uncompacted import format
                self.decode_single_or_group_import(module_name, field_name, kind, false);
                if !self.tracer.is_null() {
                    // TODO(491514514) this is still not really correct in the hexdump
                    // output. Will print "Import #" at the end of the import,
                    // not at the start.
                    self.tracer.import_offset(start_offset);
                }
            }
            i += 1;
        }
        if self.module.memories.size() > 1 {
            self.detected_features.add_multi_memory();
        }
        if self.module.num_imported_mutable_globals > 0 {
            self.detected_features.add_mutable_globals();
        }
        self.update_computed_memory_information();
        self.module.type_feedback.well_known_imports.initialize(self.module.num_imported_functions as i32);
        if !self.tracer.is_null() {
            self.tracer.imports_done(self.module.get());
        }
    }

    #[inline]
    pub unsafe fn decode_function_section(&self) {
        let functions_count =
            self.consume_count(c"functions count".p(), V8_FLAGS.max_wasm_functions.to_value() as usize);
        // DCHECK_EQ(module->functions.size(), module->num_imported_functions);
        let total_function_count = self.module.num_imported_functions.wrapping_add(functions_count);
        self.module.functions.resize(total_function_count as usize);
        self.module.m().num_declared_functions = functions_count;
        let mut func_index = self.module.num_imported_functions;
        while func_index < total_function_count {
            let function = self.module.functions.index_mut(func_index as usize);
            function.m().func_index = func_index;
            if !self.tracer.is_null() {
                self.tracer.function_name(func_index);
            }
            function.m().sig_index = self.consume_sig_index(self.module.get(), function.sig.p());
            if !self.ok() {
                return;
            }
            func_index += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_table_section(&self) {
        const { assert!(V8_MAX_WASM_TABLES <= MAX_UINT32 as usize) };
        let table_count = self.consume_count(c"table count".p(), V8_MAX_WASM_TABLES);
        let mut i: u32 = 0;
        while self.ok() && i < table_count {
            if !self.tracer.is_null() {
                self.tracer.table_offset(self.pc_offset());
            }
            self.module.tables.emplace_back();
            let table = self.module.tables.back_mut();
            let mut type_position = self.pc();
            let mut has_initializer = false;
            if self.read_u8::<FullValidationTag, Ptr<i8>>(self.pc(), c"table-with-initializer byte".p()) == 0x40 {
                self.consume_bytes_with_tracer(1, c"with-initializer ".p(), self.tracer);
                has_initializer = true;
                type_position = type_position.add(1);
                let reserved = self.consume_u8_with_tracer(c"reserved-byte".p(), self.tracer);
                if reserved != 0 {
                    self.error_with_pc(type_position, c"Reserved byte must be 0x00".p());
                    break;
                }
                type_position = type_position.add(1);
            }
            let table_type = self.consume_value_type(self.module.get());
            if !table_type.is_ref() {
                self.error_with_pc(type_position, c"Only reference types can be used as table types".p());
                break;
            }
            if !has_initializer && !table_type.is_defaultable() {
                {
                    rt::object!(string, t = table_type.name());
                    self.errorf_str_with_arg::<Ptr<i8>>(
                        type_position,
                        c"Table of non-defaultable table %s needs initial value".p(),
                        t.c_str(),
                    );
                }
                break;
            }
            table.m().type_ = table_type;
            self.consume_table_flags(table);
            // DCHECK_IMPLIES(table->shared, enabled_features.has_shared() || !ok());
            if *table.shared.to_ref() && self.enabled_features.has_shared() {
                self.module.m().has_shared_part = true;
                if !*table_type.is_shared().to_ref() {
                    {
                        let a = i.wrapping_add(self.module.num_imported_tables);
                        rt::object!(string, t = table_type.name());
                        self.errorf_str_with_2_args::<u32, Ptr<i8>>(
                            type_position,
                            c"Shared table %i must have shared element type, actual type %s".p(),
                            a,
                            t.c_str(),
                        );
                    }
                    break;
                }
            }
            // Note that we should not throw an error if the declared maximum size is
            // oob. We will instead fail when growing at runtime.
            let no_maximum = MAX_UINT64;
            self.consume_resizable_limits(
                c"table".p(),
                c"elements".p(),
                max_table_size(),
                table.initial_size.p(),
                table.has_maximum_size,
                no_maximum,
                table.maximum_size.p(),
                if table.is_table64() { ResizableLimitsType::_64BitLimits } else { ResizableLimitsType::_32BitLimits },
            );
            if has_initializer {
                table.m().initial_value = self.consume_init_expr(self.module.get(), table_type, Ptr::null());
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_memory_section(&self) {
        let mem_count_pc = self.pc();
        const { assert!(V8_MAX_WASM_MEMORIES <= MAX_UINT32 as usize) };
        // Use {V8_MAX_WASM_MEMORIES} here, but only allow for >1 memory if
        // multi-memory is enabled (checked below). This allows for better error
        // messages.
        let memory_count = self.consume_count(c"memory count".p(), V8_MAX_WASM_MEMORIES);
        let imported_memories = self.module.memories.size();
        rt::dcheck!(V8_MAX_WASM_MEMORIES >= imported_memories);
        if memory_count as usize > V8_MAX_WASM_MEMORIES.wrapping_sub(imported_memories) {
            self.errorf_str_with_3_args::<usize, u32, usize>(
                mem_count_pc,
                c"Exceeding maximum number of memories (%u; declared %u, imported %zu)".p(),
                V8_MAX_WASM_MEMORIES,
                memory_count,
                imported_memories,
            );
        }
        self.module.memories.resize(imported_memories.wrapping_add(memory_count as usize));
        let mut i: u32 = 0;
        while self.ok() && i < memory_count {
            let memory = self.module.memories.data_mut().add(imported_memories).offset(i as isize);
            memory.m().index = (imported_memories as u32).wrapping_add(i);
            if !self.tracer.is_null() {
                self.tracer.memory_offset(self.pc_offset());
            }
            self.consume_memory_flags(memory);
            let max_pages = if memory.is_memory64() { SPEC_MAX_MEMORY64_PAGES } else { SPEC_MAX_MEMORY32_PAGES } as u32;
            self.consume_resizable_limits(
                c"memory".p(),
                c"pages".p(),
                max_pages,
                memory.initial_pages.p(),
                memory.has_maximum_pages,
                max_pages as usize,
                memory.maximum_pages.p(),
                if memory.is_memory64() {
                    ResizableLimitsType::_64BitLimits
                } else {
                    ResizableLimitsType::_32BitLimits
                },
            );
            i += 1;
        }
        if self.module.memories.size() > 1 {
            self.detected_features.add_multi_memory();
        }
        self.update_computed_memory_information();
    }

    #[inline]
    pub unsafe fn update_computed_memory_information(&self) {
        let range = self.module.memories.p();
        for memory in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            update_computed_information(memory);
        }
    }

    #[inline]
    pub unsafe fn decode_global_section(&self) {
        let globals_count = self.consume_count(c"globals count".p(), V8_MAX_WASM_GLOBALS);
        let imported_globals = self.module.globals.size() as u32;
        // It is important to not resize the globals vector from the beginning,
        // because we use its current size when decoding the initializer.
        self.module.globals.reserve(imported_globals.wrapping_add(globals_count) as usize);
        let mut i: u32 = 0;
        while self.ok() && i < globals_count {
            trace!(c"DecodeGlobal[%d] module+%d\n".p(), i, rt::ptr_diff(self.pc, self.start) as i32);
            if !self.tracer.is_null() {
                self.tracer.global_offset(self.pc_offset());
            }
            let pos = self.pc;
            let type_ = self.consume_value_type(self.module.get());
            let pair { first: mutability, second: shared } = self.consume_global_flags();
            if self.failed() {
                return;
            }
            if *shared.to_ref() && !*type_.is_shared().to_ref() {
                check!(self.enabled_features.has_shared(), c"enabled_features_.has_shared()");
                {
                    let a = i.wrapping_add(imported_globals);
                    rt::object!(string, t_2 = type_.name());
                    self.errorf_str_with_2_args::<u32, Ptr<i8>>(
                        pos,
                        c"Shared global %i must have shared type, actual type %s".p(),
                        a,
                        t_2.c_str(),
                    );
                }
                return;
            }
            // Validation that {type} and {shared} are compatible will happen in
            // {consume_init_expr}.
            let mut ends_with_struct_new = false;
            let init = self.consume_init_expr(self.module.get(), type_, ends_with_struct_new.p());
            // set later in calculate_global_offsets
            self.module.globals.push_back(Ptr::to(&mut {
                let mut v = rt::room!(WasmGlobal);
                v.type_ = type_;
                v.mutability = mutability;
                v.init = init;
                *v.index_in_buffer().m() = 0;
                v.shared = shared;
                v.imported = false;
                v.exported = false;
                v.initializer_ends_with_struct_new = ends_with_struct_new;
                v
            }));
            if *shared.to_ref() {
                self.module.m().has_shared_part = true;
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_export_section(&self) {
        let export_table_count = self.consume_count(c"exports count".p(), V8_MAX_WASM_EXPORTS);
        self.module.export_table.reserve(export_table_count as usize);
        let mut i: u32 = 0;
        while self.ok() && i < export_table_count {
            trace!(c"DecodeExportTable[%d] module+%d\n".p(), i, rt::ptr_diff(self.pc, self.start) as i32);
            if !self.tracer.is_null() {
                self.tracer.description(c"export #".p());
                self.tracer.description_u32(i);
                self.tracer.next_line();
            }
            let name = consume_utf8_string(self.p().cast(), c"field name".p(), self.tracer);
            let kind_pos = self.pc();
            let kind = self.consume_u8_with_tracer(c"kind".p(), self.tracer);
            self.module.export_table.push_back_move(WasmExport { name, kind, index: 0 });
            let exp = self.module.export_table.back_mut();
            if !self.tracer.is_null() {
                self.tracer.description(c": ".p());
                self.tracer.description(external_kind_name(exp.kind));
                self.tracer.description(c" ".p());
            }
            match kind {
                EXTERNAL_FUNCTION => 'switch: {
                    let mut func: Ptr<WasmFunction> = Ptr::null();
                    exp.m().index = self.consume_func_index(self.module.get(), func.p());
                    if self.failed() {
                        break 'switch;
                    }
                    rt::dcheck!(!func.is_null());
                    let p = self.module.num_exported_functions.p();
                    *p.m() = (*p).wrapping_add(1);
                    func.m().exported = true;
                    // Exported functions are considered "declared".
                    func.m().declared = true;
                }
                EXTERNAL_TABLE => {
                    let mut table: Ptr<WasmTable> = Ptr::null();
                    exp.m().index = self.consume_table_index(self.module.get(), table.p());
                    if !table.is_null() {
                        table.m().exported = true;
                    }
                }
                EXTERNAL_MEMORY => 'switch: {
                    let index_pos = self.pc();
                    exp.m().index = self.consume_u32v_with_tracer(c"memory index".p(), self.tracer);
                    let num_memories = self.module.memories.size();
                    if exp.index as usize >= self.module.memories.size() {
                        self.errorf_str_with_3_args::<u32, usize, Ptr<i8>>(
                            index_pos,
                            c"invalid exported memory index %u (having %zu memor%s)".p(),
                            exp.index,
                            num_memories,
                            if num_memories == 1 { c"y".p() } else { c"ies".p() },
                        );
                        break 'switch;
                    }
                    self.module.memories.index_mut(exp.index as usize).m().exported = true;
                }
                EXTERNAL_GLOBAL => {
                    let mut global: Ptr<WasmGlobal> = Ptr::null();
                    exp.m().index = self.consume_global_index(self.module.get(), global.p());
                    if !global.is_null() {
                        global.m().exported = true;
                    }
                }
                EXTERNAL_TAG => {
                    let mut tag: Ptr<WasmTag> = Ptr::null();
                    exp.m().index = self.consume_tag_index(self.module.get(), tag.p());
                }
                _ => {
                    self.errorf_str_with_arg::<ImportExportKindCode>(
                        kind_pos,
                        c"invalid export kind 0x%02x".p(),
                        exp.kind,
                    );
                }
            }
            if !self.tracer.is_null() {
                self.tracer.next_line();
            }
            i += 1;
        }
        // Check for duplicate exports.
        if self.ok() && self.module.export_table.size() > 1 {
            rt::scoped!(vector<WasmExport, allocator<WasmExport>>, sorted_exports = vector::new_copy(self.module.export_table.p()));
            let cmp_less = DecodeExportSectionClosure { this_: self.p() };
            stable_sort::<_, _, 128>(sorted_exports.begin_mut(), sorted_exports.end_mut(), cmp_less);
            let it = sorted_exports.begin_mut();
            let mut last = it.post_inc(0).deref();
            let end = sorted_exports.end_mut();
            while !eq_wrap_iter(it, end) {
                // DCHECK(!cmp_less(*it, *last));  // Vector must be sorted.
                if !cmp_less.call(*last, *it.deref()) {
                    let pc = self.start().offset(self.get_buffer_relative_offset(it.name.offset()) as isize);
                    rt::local!(name = TruncatedUserString::construct_with_start(pc, it.name.length() as usize));
                    self.errorf_str_i32(
                        pc,
                        c"Duplicate export name '%.*s' for %s %d and %s %d".p(),
                        name.length(),
                        name.start(),
                        external_kind_name(last.kind),
                        last.index,
                        external_kind_name(it.kind),
                        it.index,
                    );
                    break;
                }
                last = it.post_inc(0).deref();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodeExportSectionClosure {
    pub this_: Ptr<ModuleDecoderImpl>,
}

impl DecodeExportSectionClosure {
    #[inline]
    pub unsafe fn call(&self, a: WasmExport, b: WasmExport) -> bool {
        // Return true if a < b.
        if a.name.length() != b.name.length() {
            return a.name.length() < b.name.length();
        }
        let left = self.this_.start().offset(self.this_.get_buffer_relative_offset(a.name.offset()) as isize);
        let right = self.this_.start().offset(self.this_.get_buffer_relative_offset(b.name.offset()) as isize);
        rt::memcmp(left.cast::<rt::c_void>(), right.cast::<rt::c_void>(), a.name.length() as usize) < 0
    }
}

impl ModuleDecoderImpl {
    #[inline]
    pub unsafe fn decode_start_section(&self) {
        if !self.tracer.is_null() {
            self.tracer.start_offset(self.pc_offset());
        }
        let mut func = Ptr::<WasmFunction>::null();
        let pos = self.pc;
        self.module.m().start_function_index = self.consume_func_index(self.module.get(), func.p()) as i32;
        if !self.tracer.is_null() {
            self.tracer.next_line();
        }
        if !func.is_null() && (func.sig.parameter_count() > 0 || func.sig.return_count() > 0) {
            self.error_with_pc(pos, c"invalid start function: non-zero parameter or return count".p());
        }
    }

    #[inline]
    pub unsafe fn decode_element_section(&self) {
        let segment_count = self.consume_count(c"segment count".p(), max_table_size() as usize);
        for _ in 0..segment_count {
            if !self.tracer.is_null() {
                self.tracer.element_offset(self.pc_offset());
            }
            let mut segment = self.consume_element_segment_header();
            if !self.tracer.is_null() {
                self.tracer.next_line_if_non_empty();
            }
            if self.failed() {
                return;
            }
            rt::dcheck!(!WASM_BOTTOM.base.eq(segment.type_));
            let mut j: u32 = 0;
            while j < segment.element_count {
                // Just run validation on elements; do not store them anywhere. We will
                // decode them again from wire bytes as needed.
                self.consume_element_segment_entry(self.module.get(), segment.p());
                if self.failed() {
                    return;
                }
                j += 1;
            }
            self.module.elem_segments.push_back(segment.p());
        }
    }

    #[inline]
    pub unsafe fn decode_code_section(&self) {
        // Make sure global offset were calculated before they get accessed during
        // function compilation.
        self.calculate_global_offsets(self.module.get());
        let code_section_start = self.pc_offset();
        let functions_count = self.consume_u32v_with_tracer(c"functions count".p(), self.tracer);
        if !self.tracer.is_null() {
            self.tracer.description_u32(functions_count);
            self.tracer.next_line();
        }
        self.check_functions_count(functions_count, code_section_start);
        let inst_traces_it = self.inst_traces.begin_mut();
        rt::scoped!(VectorU32PairU32, inst_traces = VectorU32PairU32::new());
        let mut i: u32 = 0;
        while self.ok() && i < functions_count {
            let function_index = self.module.num_imported_functions.wrapping_add(i) as i32;
            if !self.tracer.is_null() {
                self.tracer.description(c"function #".p());
                self.tracer.function_name(function_index as u32);
                self.tracer.next_line();
            }
            let pos = self.pc();
            let size = self.consume_u32v_with_tracer(c"body size".p(), self.tracer);
            if !self.tracer.is_null() {
                self.tracer.description_u32(size);
                self.tracer.next_line();
            }
            if size as usize > V8_MAX_WASM_FUNCTION_SIZE {
                self.errorf_str_with_2_args::<u32, usize>(
                    pos,
                    c"size %u > maximum function size %zu".p(),
                    size,
                    V8_MAX_WASM_FUNCTION_SIZE,
                );
                return;
            }
            let offset = self.pc_offset();
            self.consume_bytes(size, c"function body".p());
            if self.failed() {
                break;
            }
            self.decode_function_body(function_index as u32, size, offset);
            // Now that the function has been decoded, we can compute module offsets.
            while !eq_wrap_iter(inst_traces_it, self.inst_traces.end_mut()) && *get_mut_0(inst_traces_it.deref()) == i {
                let trace_offset = offset.wrapping_add(*get_mut_1(inst_traces_it.deref()));
                let mark_id = *get_mut_2_2(inst_traces_it.deref());
                let trace_mark = pair::with_u1(trace_offset, mark_id);
                inst_traces.push_back_copy(trace_mark);
                inst_traces_it.inc();
            }
            i += 1;
        }
        // If we have actually decoded traces and they were all decoded without
        // error, then we can move them to the module. If any errors are found, it
        // is safe to throw away all traces.
        if !inst_traces.empty() && eq_wrap_iter(inst_traces_it, self.inst_traces.end_mut()) {
            // This adds an invalid entry at the end of the traces. An invalid entry
            // is defined as having an module offset of 0 and a markid of 0.
            inst_traces.push_back_move(pair::<u32, u32>::with_u1_u32(0, 0));
            self.module.inst_traces.assign_move(inst_traces.p());
        }
        rt::dcheck!(Decoder::pc_offset(self) >= code_section_start);
        self.module.m().code =
            WireBytesRef::with_offset(code_section_start, self.pc_offset().wrapping_sub(code_section_start));
    }

    #[inline]
    pub unsafe fn start_code_section(&self, section_bytes: WireBytesRef) {
        self.check_section_order(CODE_SECTION_CODE);
        // Make sure global offset were calculated before they get accessed during
        // function compilation.
        self.calculate_global_offsets(self.module.get());
        self.module.m().code = section_bytes;
    }

    #[inline]
    pub unsafe fn check_functions_count(&self, functions_count: u32, error_offset: u32) -> bool {
        if functions_count != self.module.num_declared_functions {
            self.errorf_u32_with_2_args_2(
                error_offset,
                c"function body count %u mismatch (%u expected)".p(),
                functions_count,
                self.module.num_declared_functions,
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn decode_function_body(&self, func_index: u32, length: u32, offset: u32) {
        let function = self.module.functions.index_mut(func_index as usize);
        function.m().code = WireBytesRef::with_offset(offset, length);
        let small_function_threshold: u32 = 50;
        if length < small_function_threshold {
            self.module.num_small_functions.inc();
        }
        if !self.tracer.is_null() {
            self.tracer.function_body(
                function,
                self.pc.offset((self.pc_offset().wrapping_sub(offset) as isize).wrapping_neg()),
            );
        }
    }

    #[inline]
    pub unsafe fn check_data_segments_count(&self, data_segments_count: u32) -> bool {
        if self.has_seen_unordered_section(DATA_COUNT_SECTION_CODE)
            && data_segments_count != self.module.num_declared_data_segments
        {
            self.errorf_str_with_2_args::<u32, u32>(
                self.pc(),
                c"data segments count %u mismatch (%u expected)".p(),
                data_segments_count,
                self.module.num_declared_data_segments,
            );
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn decode_data_section(&self) {
        let data_segments_count = self.consume_count(c"data segments count".p(), V8_MAX_WASM_DATA_SEGMENTS);
        if !self.check_data_segments_count(data_segments_count) {
            return;
        }
        self.module.data_segments.reserve(data_segments_count as usize);
        for i in 0..data_segments_count {
            trace!(c"DecodeDataSegment[%d] module+%d\n".p(), i, rt::ptr_diff(self.pc, self.start) as i32);
            if !self.tracer.is_null() {
                self.tracer.data_offset(self.pc_offset());
            }
            let header = self.consume_data_segment_header();
            let source_length = self.consume_u32v_with_tracer(c"source size".p(), self.tracer);
            if !self.tracer.is_null() {
                self.tracer.description_u32(source_length);
                self.tracer.next_line();
            }
            let source_offset = self.pc_offset();
            if !self.tracer.is_null() {
                self.tracer.bytes(self.pc, source_length);
                self.tracer.description(c"segment data".p());
                self.tracer.next_line();
            }
            self.consume_bytes(source_length, c"segment data".p());
            if self.failed() {
                break;
            }
            self.module.data_segments.emplace_back_ref_2::<Ptr<bool>, Ptr<SharedFlag>, Ptr<ConstantExpression>, WireBytesRef, bool, SharedFlag, u32, ConstantExpression, WireBytesRef, u32>(header.is_active, header.is_shared, header.memory_index, header.dest_addr, WireBytesRef::with_offset(source_offset, source_length));
        }
    }

    #[inline]
    pub unsafe fn decode_name_section(&self) {
        if !self.tracer.is_null() {
            self.tracer.name_section(
                self.pc,
                self.end,
                self.buffer_offset.wrapping_add(rt::ptr_diff(self.pc, self.start) as u32),
            );
        }
        // TODO(titzer): find a way to report name errors as warnings.
        // Ignore all but the first occurrence of name section.
        if !self.has_seen_unordered_section(NAME_SECTION_CODE) {
            self.set_seen_unordered_section(NAME_SECTION_CODE);
            self.module.m().name_section =
                WireBytesRef::with_offset(self.buffer_offset, rt::ptr_diff(self.end, self.start) as u32);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
            // Decode all name subsections.
            // Be lenient with their order.
            while inner.ok() && inner.more() {
                let name_type = inner.consume_u8(c"name type".p());
                if (name_type & 0x80) != 0 {
                    inner.error_with_msg(c"name type if not varuint7".p());
                }
                let name_payload_len = inner.consume_u32v(c"name payload length".p());
                if !inner.check_available(name_payload_len) {
                    break;
                }
                // Decode module name, ignore the rest.
                // Function and local names will be decoded when needed.
                if name_type as i32 == NameSectionKindCode::ModuleCode as i32 {
                    let name =
                        consume_string_with_tracer(inner, Utf8Variant::LossyUtf8, c"module name".p(), *NO_TRACE.p());
                    if inner.ok() && validate_utf8(inner, name) {
                        self.module.m().name = name;
                    }
                } else {
                    inner.consume_bytes(name_payload_len, c"name subsection payload".p());
                }
            }
        }
        // Skip the whole names section in the outer decoder.
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_source_mapping_url_section(&self) {
        rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
        let url = consume_utf8_string(inner, c"module name".p(), self.tracer);
        if inner.ok()
            && matches!(
                self.module.debug_symbols.index_mut(WasmDebugSymbolsType::SourceMap as usize).type_,
                WasmDebugSymbolsType::None_
            )
        {
            *self.module.debug_symbols.index_mut(WasmDebugSymbolsType::SourceMap as usize).m() =
                WasmDebugSymbols { type_: WasmDebugSymbolsType::SourceMap, external_url: url };
        }
        self.set_seen_unordered_section(SOURCE_MAPPING_URL_SECTION_CODE);
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_external_debug_info_section(&self) {
        rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
        let url = consume_utf8_string(inner, c"external symbol file".p(), self.tracer);
        if inner.ok() {
            *self.module.debug_symbols.index_mut(WasmDebugSymbolsType::ExternalDWARF as usize).m() =
                WasmDebugSymbols { type_: WasmDebugSymbolsType::ExternalDWARF, external_url: url };
            self.set_seen_unordered_section(EXTERNAL_DEBUG_INFO_SECTION_CODE);
        }
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_build_id_section(&self) {
        rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
        let build_id = consume_string(inner, Utf8Variant::LossyUtf8, c"build_id".p());
        if inner.ok() {
            self.module.m().build_id = build_id;
            self.set_seen_unordered_section(BUILD_ID_SECTION_CODE);
        }
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_inst_trace_section(&self) {
        trace!(c"DecodeInstTrace module+%d\n".p(), rt::ptr_diff(self.pc, self.start) as i32);
        if !self.has_seen_unordered_section(INST_TRACE_SECTION_CODE) {
            self.set_seen_unordered_section(INST_TRACE_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
            rt::scoped!(VectorU32Tuple, inst_traces = VectorU32Tuple::new());
            let func_count = inner.consume_u32v(c"number of functions".p());
            // Keep track of the previous function index to validate the ordering.
            let mut last_func_idx: isize = -1;
            for _ in 0..func_count {
                let func_idx = inner.consume_u32v(c"function index".p());
                if func_idx as isize <= last_func_idx {
                    inner.errorf_with_arg(c"Invalid function index: %d".p(), func_idx);
                    break;
                }
                last_func_idx = func_idx as isize;
                let num_traces = inner.consume_u32v(c"number of trace marks".p());
                trace!(
                    c"DecodeInstTrace[%d] module+%d\n".p(),
                    func_idx,
                    rt::ptr_diff(inner.pc(), inner.start()) as i32
                );
                // Keep track of the previous offset to validate the ordering.
                let mut last_func_off: isize = -1;
                for _ in 0..num_traces {
                    let func_off = inner.consume_u32v(c"function offset".p());
                    let mark_size = inner.consume_u32v(c"mark size".p());
                    let mut trace_mark_id: u32 = 0;
                    // Build the mark id from the individual bytes.
                    for k in 0..mark_size {
                        trace_mark_id |=
                            (inner.consume_u8(c"trace mark id".p()) as i32).wrapping_shl(k.wrapping_mul(8)) as u32;
                    }
                    if func_off as isize <= last_func_off {
                        inner.errorf_with_arg(c"Invalid branch offset: %d".p(), func_off);
                        break;
                    }
                    last_func_off = func_off as isize;
                    if FlagValues::TRACE_WASM_DECODER.to_value() {
                        printf(
                            c"DecodeInstTrace[%d][%d] module+%d\n".p(),
                            rt::va!(func_idx, func_off, rt::ptr_diff(inner.pc(), inner.start()) as i32),
                        );
                    }
                    // Store the function index, function offset, and mark id into a
                    // temporary 3-tuple. This will later be translated to a module
                    // offset and  mark id.
                    let mark_tuple = tuple::with_3_values_0(func_idx, func_off, trace_mark_id);
                    inst_traces.push_back_copy(mark_tuple);
                }
            }
            // Extra unexpected bytes are an error.
            if inner.more() {
                inner.errorf_with_arg(
                    c"Unexpected extra bytes: %d\n".p(),
                    rt::ptr_diff(inner.pc(), inner.start()) as i32,
                );
            }
            // If everything went well, accept the traces for the module.
            if inner.ok() {
                self.inst_traces.assign_move(inst_traces.p());
            }
        }
        // Skip the whole instruction trace section in the outer decoder.
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_branch_hints_section(&self) {
        trace!(c"DecodeBranchHints module+%d\n".p(), rt::ptr_diff(self.pc, self.start) as i32);
        // Per spec, code metadata sections must precede the Code section. Enforcing
        // this is also required for thread safety during streaming compilation,
        // where background workers read hints concurrently once the Code section
        // starts.
        if !self.has_seen_unordered_section(BRANCH_HINTS_SECTION_CODE)
            && self.next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            self.detected_features.add_branch_hinting();
            self.set_seen_unordered_section(BRANCH_HINTS_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
            rt::scoped!(BranchHintInfo, branch_hints = BranchHintInfo::new());
            let func_count = inner.consume_u32v(c"number of functions".p());
            // Keep track of the previous function index to validate the ordering
            let mut last_func_idx: isize = -1;
            for _ in 0..func_count {
                let mut func_idx = inner.consume_u32v(c"function index".p());
                if func_idx as isize <= last_func_idx {
                    inner.errorf_with_arg(c"Invalid function index: %d".p(), func_idx);
                    break;
                }
                last_func_idx = func_idx as isize;
                let num_hints = inner.consume_u32v(c"number of hints".p());
                rt::scoped!(BranchHintMap, func_branch_hints = BranchHintMap::new());
                trace!(
                    c"DecodeBranchHints[%d] module+%d\n".p(),
                    func_idx,
                    rt::ptr_diff(inner.pc(), inner.start()) as i32
                );
                // Keep track of the previous branch offset to validate the ordering
                let mut last_br_off: isize = -1;
                for _ in 0..num_hints {
                    let br_off = inner.consume_u32v(c"branch instruction offset".p());
                    if br_off as isize <= last_br_off {
                        inner.errorf_with_arg(c"Invalid branch offset: %d".p(), br_off);
                        break;
                    }
                    last_br_off = br_off as isize;
                    let data_size = inner.consume_u32v(c"data size".p());
                    if data_size != 1 {
                        inner.errorf_with_arg(c"Invalid data size: %#x. Expected 1.".p(), data_size);
                        break;
                    }
                    let br_dir = inner.consume_u8(c"branch direction".p()) as u32;
                    if FlagValues::TRACE_WASM_DECODER.to_value() {
                        printf(
                            c"DecodeBranchHints[%d][%d] module+%d\n".p(),
                            rt::va!(func_idx, br_off, rt::ptr_diff(inner.pc(), inner.start()) as i32),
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
                            inner.errorf_str_with_arg(inner.pc(), c"Invalid branch hint %#x".p(), br_dir);
                        }
                    }
                    if !inner.ok() {
                        break;
                    }
                    func_branch_hints.insert(br_off, hint);
                }
                if !inner.ok() {
                    break;
                }
                branch_hints.emplace_ref(func_idx.p(), func_branch_hints.p());
            }
            // Extra unexpected bytes are an error.
            if inner.more() {
                inner.errorf_with_arg(
                    c"Unexpected extra bytes: %d\n".p(),
                    rt::ptr_diff(inner.pc(), inner.start()) as i32,
                );
            }
            // If everything went well, accept the hints for the module.
            if inner.ok() {
                self.module.branch_hints.assign_move(branch_hints.p());
            } else if FlagValues::TRACE_WASM_DECODER.to_value() {
                printf(c"DecodeBranchHints error: %s".p(), rt::va!(inner.error().message().c_str()));
            }
        }
        // Skip the whole branch hints section in the outer decoder.
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_compilation_priority_section(&self) {
        trace!(c"DecodeCompilationPriority module+%d\n".p(), rt::ptr_diff(self.pc, self.start) as i32);
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see decode_branch_hints_section).
        if !self.has_seen_unordered_section(COMPILATION_PRIORITY_SECTION_CODE)
            && self.next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            self.detected_features.add_compilation_hints();
            self.set_seen_unordered_section(COMPILATION_PRIORITY_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
            rt::object!(compilation_priorities = CompilationPriorities::construct());
            let func_count = inner.consume_u32v(c"number of functions".p());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let mut func_index = inner.consume_u32v(c"function index".p());
                if func_index as isize <= last_func_index {
                    inner.error_with_msg(c"out of order functions".p());
                    break;
                }
                last_func_index = func_index as isize;
                let byte_offset = inner.consume_u32v(c"byte offset".p());
                if byte_offset != 0 {
                    inner.error_with_msg(c"byte offset has to be 0 (function level only)".p());
                    break;
                }
                let hint_length = inner.consume_u32v(c"hint length".p());
                let pc_after_hint_length = inner.pc();
                let compilation_priority = inner.consume_u32v(c"compilation priority".p());
                if (hint_length as isize) < rt::ptr_diff(inner.pc(), pc_after_hint_length) {
                    inner.error_with_msg(c"Compilation priority longer than declared hint length".p());
                    break;
                }
                let mut optimization_priority = OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL;
                // If we exhausted the declared hint length, do not parse optimization
                // priority.
                if hint_length as isize > rt::ptr_diff(inner.pc(), pc_after_hint_length) {
                    let parsed_priority = inner.consume_u32v(c"optimization priority".p());
                    if parsed_priority as i32 > OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL {
                        inner.error_with_msg(c"Optimization priority too large".p());
                        break;
                    }
                    optimization_priority = parsed_priority as i32;
                    if (hint_length as isize) < rt::ptr_diff(inner.pc(), pc_after_hint_length) {
                        inner.error_with_msg(c"Optimization priority overflows declared hint length".p());
                        break;
                    }
                }
                // Ignore remaining hint bytes.
                inner.consume_bytes(
                    hint_length.wrapping_sub(rt::ptr_diff(inner.pc(), pc_after_hint_length) as u32),
                    c"skip".p(),
                );
                if !inner.ok() {
                    break;
                }
                compilation_priorities.emplace::<Ptr<u32>, CompilationPriority, _, TreeNodeCompilationPriority, ()>(
                    func_index.p(),
                    Ptr::to(&mut CompilationPriority { compilation_priority, optimization_priority }),
                );
            }
            // Extra unexpected bytes are an error.
            if inner.more() {
                inner.errorf_with_arg(
                    c"Unexpected extra bytes: %d\n".p(),
                    rt::ptr_diff(inner.pc(), inner.start()) as i32,
                );
            }
            // If everything went well, accept the compilation priority hints for the
            // module.
            if inner.ok() {
                self.module.compilation_priorities.assign_move::<TreeNodeCompilationPriority>(compilation_priorities);
            } else if FlagValues::TRACE_WASM_DECODER.to_value() || V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                printf(
                    c"DecodeCompilationPriority error, offset %d: %s\n".p(),
                    rt::va!((*inner.error()).offset(), inner.error().message().c_str()),
                );
            }
        }
        // Skip the whole compilation priority section in the outer decoder.
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_instruction_frequencies_section(&self) {
        trace!(c"DecodeInstructionFrequencies module+%d\n".p(), rt::ptr_diff(self.pc, self.start) as i32);
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see decode_branch_hints_section).
        if !self.has_seen_unordered_section(INST_FREQUENCIES_SECTION_CODE)
            && self.next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            self.detected_features.add_compilation_hints();
            self.set_seen_unordered_section(INST_FREQUENCIES_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
            rt::object!(frequencies = MapU32PairU8::construct());
            let func_count = inner.consume_u32v(c"number of functions".p());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let func_index = inner.consume_u32v(c"function index".p());
                if func_index as isize <= last_func_index {
                    inner.error_with_msg(c"out of order functions".p());
                    break;
                }
                last_func_index = func_index as isize;
                let mut last_byte_offset: isize = -1;
                let hints_count = inner.consume_u32v(c"hints count".p());
                for _ in 0..hints_count {
                    let byte_offset = inner.consume_u32v(c"byte offset".p());
                    if byte_offset as isize <= last_byte_offset {
                        inner.error_with_msg(c"out of order hints".p());
                        break;
                    }
                    last_byte_offset = byte_offset as isize;
                    let hint_length = inner.consume_u32v(c"hint length".p());
                    if hint_length == 0 {
                        inner.error_with_msg(c"hint length must be larger than 0".p());
                        break;
                    }
                    let frequency = inner.consume_u8(c"frequency".p());
                    if !(frequency <= 64 || frequency == 127) {
                        inner.error_with_msg(c"invalid frequency".p());
                        break;
                    }
                    // Skip remaining hint bytes.
                    if hint_length > 1 {
                        inner.consume_bytes(hint_length - 1, c"skip".p());
                    }
                    frequencies
                        .index_copy(func_index.p())
                        .emplace_back_with_2_args::<Ptr<u32>, Ptr<u8>, _, _>(byte_offset, frequency);
                }
            }
            // Extra unexpected bytes are an error.
            if inner.more() {
                inner.errorf_with_arg(
                    c"Unexpected extra bytes: %d\n".p(),
                    rt::ptr_diff(inner.pc(), inner.start()) as i32,
                );
            }
            // If everything went well, accept the instruction-frequency hints for the
            // module.
            if inner.ok() {
                self.module.instruction_frequencies.assign_move::<TreeNodeU32PairU8>(frequencies);
            } else if FlagValues::TRACE_WASM_DECODER.to_value() || V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                printf(
                    c"DecodeInstructionFrequencies error, offset %d: %s\n".p(),
                    rt::va!((*inner.error()).offset(), inner.error().message().c_str()),
                );
            }
        }
        // Skip the whole instruction frequencies section in the outer decoder.
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_call_targets_section(&self) {
        trace!(c"DecodeCallTargets module+%d\n".p(), rt::ptr_diff(self.pc, self.start) as i32);
        // Must precede the Code section (for spec compliance and streaming thread
        // safety; see decode_branch_hints_section).
        if !self.has_seen_unordered_section(CALL_TARGETS_SECTION_CODE)
            && self.next_ordered_section as i32 <= CODE_SECTION_CODE as i32
        {
            self.detected_features.add_compilation_hints();
            self.set_seen_unordered_section(CALL_TARGETS_SECTION_CODE);
            // Use an inner decoder so that errors don't fail the outer decoder.
            rt::object!(inner = Decoder::construct(self.start, self.pc, self.end, self.buffer_offset));
            rt::object!(call_targets = MapU32PairCallTargetVector::construct());
            let func_count = inner.consume_u32v(c"number of functions".p());
            let mut last_func_index: isize = -1;
            for _ in 0..func_count {
                let func_index = inner.consume_u32v(c"function index".p());
                if func_index as isize <= last_func_index {
                    inner.error_with_msg(c"out of order functions".p());
                    break;
                }
                last_func_index = func_index as isize;
                let mut last_byte_offset: isize = -1;
                let hints_count = inner.consume_u32v(c"hints count".p());
                for _ in 0..hints_count {
                    let byte_offset = inner.consume_u32v(c"byte offset".p());
                    if byte_offset as isize <= last_byte_offset {
                        inner.error_with_msg(c"out of order hints".p());
                        break;
                    }
                    last_byte_offset = byte_offset as isize;
                    let mut hint_length = inner.consume_u32v(c"hint length".p());
                    if hint_length == 0 {
                        inner.error_with_msg(c"hint length must be greater than 0".p());
                        break;
                    }
                    rt::object!(call_targets_for_offset = CallTargetVector::construct());
                    while hint_length > 0 {
                        let pair { first: mut function_index, second: function_index_length } =
                            inner.read_u32v::<FullValidationTag, Ptr<i8>>(inner.pc(), c"function index".p());
                        if inner.failed() {
                            break;
                        }
                        if function_index_length > hint_length {
                            inner.error_with_msg(c"function length overflows declared hint length".p());
                            break;
                        }
                        hint_length = hint_length.wrapping_sub(function_index_length);
                        inner.consume_bytes(function_index_length, c"skip".p());
                        let pair { first: mut call_frequency, second: call_frequency_length } =
                            inner.read_u32v::<FullValidationTag, Ptr<i8>>(inner.pc(), c"call frequency".p());
                        if inner.failed() {
                            break;
                        }
                        if call_frequency_length > hint_length {
                            inner.error_with_msg(c"call frequency overflows declared hint length".p());
                            break;
                        }
                        if call_frequency > 100 {
                            inner.error_with_msg(c"invalid call frequency percentage".p());
                            break;
                        }
                        hint_length = hint_length.wrapping_sub(call_frequency_length);
                        inner.consume_bytes(call_frequency_length, c"skip".p());
                        call_targets_for_offset
                            .emplace_back_3::<Ptr<u32>, _, _>(function_index.p(), call_frequency.p());
                    }
                    if inner.failed() {
                        break;
                    }
                    rt::dcheck!(hint_length == 0);
                    let mut sum_of_percentages: u32 = 0;
                    for call_target in rt::each(call_targets_for_offset.begin_mut(), call_targets_for_offset.end_mut())
                    {
                        sum_of_percentages = sum_of_percentages.wrapping_add(call_target.call_frequency_percent);
                    }
                    if sum_of_percentages > 100 {
                        inner.error_with_msg(c"percentages must sum to at most 100".p());
                        break;
                    }
                    call_targets.index_copy(func_index.p()).emplace_back_u32(byte_offset, call_targets_for_offset);
                }
                if inner.failed() {
                    break;
                }
            }
            // Extra unexpected bytes are an error.
            if inner.more() {
                inner.errorf_with_arg(
                    c"Unexpected extra bytes: %d\n".p(),
                    rt::ptr_diff(inner.pc(), inner.start()) as i32,
                );
            }
            // If everything went well, accept the call-target hints for the module.
            if inner.ok() {
                self.module.call_targets.assign_move::<TreeNodeU32PairCallTargetVector>(call_targets);
            } else if FlagValues::TRACE_WASM_DECODER.to_value() || V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                printf(
                    c"DecodeCallTargets error, offset %d: %s\n".p(),
                    rt::va!((*inner.error()).offset(), inner.error().message().c_str()),
                );
            }
        }
        // Skip the whole call-targets section in the outer decoder.
        self.consume_bytes(rt::ptr_diff(self.end, self.start) as u32, Ptr::null());
    }

    #[inline]
    pub unsafe fn decode_data_count_section(&self) {
        self.module.m().num_declared_data_segments =
            self.consume_count(c"data segments count".p(), V8_MAX_WASM_DATA_SEGMENTS);
        if !self.tracer.is_null() {
            self.tracer.next_line_if_non_empty();
        }
    }

    #[inline]
    pub unsafe fn decode_tag_section(&self) {
        let tag_count = self.consume_count(c"tag count".p(), V8_MAX_WASM_TAGS);
        let mut i: u32 = 0;
        while self.ok() && i < tag_count {
            trace!(c"DecodeTag[%d] module+%d\n".p(), i, rt::ptr_diff(self.pc, self.start) as i32);
            if !self.tracer.is_null() {
                self.tracer.tag_offset(self.pc_offset());
            }
            let mut tag_sig: Ptr<FunctionSig> = Ptr::null();
            self.consume_exception_attribute(); // Attribute ignored for now.
            let sig_index = self.consume_tag_sig_index(self.module.get(), tag_sig.p());
            self.module.tags.emplace_back_with_2_args_3(tag_sig, sig_index);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn decode_string_ref_section(&self) {
        let deferred = self.consume_count(c"deferred string literal count".p(), V8_MAX_WASM_STRING_LITERALS);
        if deferred != 0 {
            self.errorf_str_with_arg::<u32>(
                self.pc(),
                c"Invalid deferred string literal count %u (expected 0)".p(),
                deferred,
            );
        }
        let immediate = self
            .consume_count(c"string literal count".p(), V8_MAX_WASM_STRING_LITERALS.wrapping_sub(deferred as usize));
        let mut i: u32 = 0;
        while self.ok() && i < immediate {
            trace!(c"DecodeStringLiteral[%d] module+%d\n".p(), i, rt::ptr_diff(self.pc, self.start) as i32);
            if !self.tracer.is_null() {
                self.tracer.string_offset(self.pc_offset());
            }
            // TODO(12868): Throw if the string's utf-16 length > String::MAX_LENGTH.
            let pos =
                consume_string_with_tracer(self.p().cast(), Utf8Variant::Wtf8, c"string literal".p(), self.tracer);
            self.module.stringref_literals.emplace_back_with_arg::<Ptr<WireBytesRef>, _>(pos);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn check_mismatched_counts(&self) -> bool {
        // The declared vs. defined function count is normally checked when
        // decoding the code section, but we have to check it here too in case the
        // code section is absent.
        if self.module.num_declared_functions != 0 {
            // DCHECK_LT(module->num_imported_functions, module->functions.size());
            // We know that the code section has been decoded if the first
            // non-imported function has its code set.
            if !self.module.functions.index_mut(self.module.num_imported_functions as usize).code.is_set() {
                self.errorf_str_with_arg::<u32>(
                    self.pc(),
                    c"function count is %u, but code section is absent".p(),
                    self.module.num_declared_functions,
                );
                return false;
            }
        }
        // Perform a similar check for the DataCount and Data sections, where data
        // segments are declared but the Data section is absent.
        if !self.check_data_segments_count(self.module.data_segments.size() as u32) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn finish_decoding(&self, ret: Ptr<Result<shared_ptr<WasmModule>>>) {
        if self.ok() && self.check_mismatched_counts() {
            // We calculate the global offsets here, because there may not be a
            // global section and code section that would have triggered the
            // calculation before. Even without the globals section the calculation
            // is needed because globals can also be defined in the import section.
            self.calculate_global_offsets(self.module.get());
        }
        if self.module.has_shared_part {
            self.detected_features.add_shared();
        }
        self.to_result_wasm_module(ret, self.module.p());
    }

    /// Decodes an entire module.
    #[inline]
    pub unsafe fn decode_module(&self, ret: Ptr<Result<shared_ptr<WasmModule>>>, validate_functions: bool) {
        // Keep a reference to the wire bytes, in case this decoder gets reset on
        // error.
        let wire_bytes = Vector::with_data(self.start, rt::ptr_diff(self.end, self.start) as usize);
        let max_size = max_module_size();
        if wire_bytes.size() > max_size {
            *ret.m() = {
                Result::<shared_ptr<WasmModule>>::from_wasm_error(Ptr::to(
                    &mut rt::scoped(WasmError::with_offset_and_format(
                        0,
                        c"size > maximum module size (%zu): %zu".p(),
                        rt::va!(max_size, wire_bytes.size()),
                    ))
                    .0,
                ))
            };
            return;
        }
        self.decode_module_header(wire_bytes);
        if self.failed() {
            {
                let mut t: Ptr<rt::c_void> = Ptr::null();
                rt::object!(VoidResult, t_2 = self.to_result::<Ptr<rt::c_void>>(t.p()));
                t_2.to_result(ret);
            }
            return;
        }
        rt::scoped!(
            Decoder,
            section_iterator_decoder =
                Decoder::with_start(self.start.offset(WASM_HEADER_SIZE as isize), self.end, WASM_HEADER_SIZE)
        );
        let section_iter = WasmSectionIterator::new(section_iterator_decoder.p(), self.tracer);
        while self.ok() {
            if section_iter.section_code() != UNKNOWN_SECTION_CODE {
                let offset = rt::ptr_diff(section_iter.payload().begin(), wire_bytes.begin()) as u32;
                self.decode_section(section_iter.section_code(), section_iter.payload(), offset);
                if !self.ok() {
                    break;
                }
            }
            if !section_iter.more() {
                break;
            }
            section_iter.advance(true);
        }
        // Check for module structure errors before validating function bodies, to
        // produce consistent error message independent of whether validation
        // happens here or later.
        if section_iterator_decoder.failed() {
            {
                let mut t: Ptr<rt::c_void> = Ptr::null();
                rt::object!(VoidResult, t_2 = section_iterator_decoder.to_result::<Ptr<rt::c_void>>(t.p()));
                t_2.to_result(ret);
            }
            return;
        }
        self.finish_decoding(ret);
        let _result = rt::guard(ret);
        if !ret.failed() && validate_functions {
            rt::object!(
                WasmError,
                validation_error = module_decoder::validate_functions(
                    self.module.get(),
                    self.enabled_features,
                    wire_bytes,
                    self.detected_features
                )
            );
            if validation_error.to_bool() {
                ret.assign_move(Ptr::to(
                    &mut rt::scoped(Result::<shared_ptr<WasmModule>>::from_wasm_error(Ptr::to(
                        &mut rt::scoped(WasmError::new_copy(validation_error)).0,
                    )))
                    .0,
                ));
            }
        }
        if FlagValues::DUMP_WASM_MODULE.to_value() {
            dump_module(wire_bytes, ret.ok());
        }
        core::mem::forget(_result);
    }
}

pub const WASM_HEADER_SIZE: u32 = 8;

impl ModuleDecoderImpl {
    /// Decodes a single function signature at {start}.
    #[inline]
    pub unsafe fn decode_function_signature_for_testing(&self, start: Ptr<u8>) -> Ptr<FunctionSig> {
        self.m().pc = start;
        if !self.expect_u8(c"type form".p(), WASM_FUNCTION_TYPE_CODE) {
            return Ptr::null();
        }
        let result = self.consume_sig();
        if self.ok() { result } else { Ptr::null() }
    }

    /// Takes a module as parameter so that wasm-disassembler.cc can pass its own
    /// module.
    #[inline]
    pub unsafe fn consume_element_segment_entry(
        &self,
        module: Ptr<WasmModule>,
        segment: Ptr<WasmElemSegment>,
    ) -> ConstantExpression {
        if matches!(segment.element_type, ElementType::ExpressionElements) {
            self.consume_init_expr(module, segment.type_, Ptr::null())
        } else {
            ConstantExpression::ref_func(self.consume_element_func_index(module, segment.type_))
        }
    }

    #[inline]
    pub unsafe fn shared_module(&self) -> Ptr<shared_ptr<WasmModule>> { self.module.p() }

    #[inline]
    pub unsafe fn has_seen_unordered_section(&self, section_code: SectionCode) -> bool {
        (self.seen_unordered_sections & 1i32.wrapping_shl(section_code as u32) as u32) != 0
    }

    #[inline]
    pub unsafe fn set_seen_unordered_section(&self, section_code: SectionCode) {
        self.m().seen_unordered_sections |= 1i32.wrapping_shl(section_code as u32) as u32;
    }

    /// Calculate individual global offsets and total size of globals table. This
    /// function should be called after all globals have been defined, which is
    /// after the import section and the global section, but before the global
    /// offsets are accessed, e.g. by the function compilers. The moment when this
    /// function should be called is not well-defined, as the global section may
    /// not exist. Therefore this function is called multiple times.
    #[inline]
    pub unsafe fn calculate_global_offsets(&self, module: Ptr<WasmModule>) {
        if module.globals.empty() || module.untagged_globals_buffer_size != 0 || module.tagged_globals_buffer_size != 0
        {
            // This function has already been executed before, so we don't have to
            // execute it again.
            return;
        }
        let mut untagged_index: u32 = 0;
        let mut tagged_index: u32 = 0;
        let mut num_imported_mutable_globals: u32 = 0;
        for global in rt::each(module.globals.begin_mut().__i, module.globals.end_mut().__i) {
            if global.mutability && global.imported {
                global.m().mutable_imported_global_index = num_imported_mutable_globals;
                num_imported_mutable_globals = num_imported_mutable_globals.wrapping_add(1);
            } else if global.type_.is_ref() {
                *global.index_in_buffer().m() = tagged_index;
                // All entries in the tagged_globals_buffer have size 1.
                tagged_index = tagged_index.wrapping_add(1);
            } else {
                let size = global.type_.value_kind_size() as i32;
                untagged_index = ((untagged_index as i32).wrapping_add(size).wrapping_sub(1) & !(size - 1)) as u32; // align
                *global.index_in_buffer().m() = untagged_index;
                untagged_index = untagged_index.wrapping_add(size as u32);
            }
        }
        module.m().untagged_globals_buffer_size = untagged_index;
        module.m().tagged_globals_buffer_size = tagged_index;
    }

    #[inline]
    pub unsafe fn consume_sig_index(&self, module: Ptr<WasmModule>, sig: Ptr<Ptr<FunctionSig>>) -> ModuleTypeIndex {
        let pos = self.pc;
        let sig_index = ModuleTypeIndex { base: TypeIndex { index: self.consume_u32v(c"signature index".p()) } };
        if !self.tracer.is_null() {
            self.tracer.bytes(pos, rt::ptr_diff(self.pc, pos) as u32);
        }
        if !module.has_signature(sig_index) {
            self.errorf_str_with_2_args::<u32, i32>(
                pos,
                c"no signature at index %u (%d types)".p(),
                sig_index.index,
                module.types.size() as i32,
            );
            *sig.m() = Ptr::null();
            return ModuleTypeIndex { base: TypeIndex { index: 0 } };
        }
        *sig.m() = module.signature(sig_index);
        if !self.tracer.is_null() {
            self.tracer.description_function_sig(*sig);
            self.tracer.next_line();
        }
        sig_index
    }

    #[inline]
    pub unsafe fn consume_tag_sig_index(&self, module: Ptr<WasmModule>, sig: Ptr<Ptr<FunctionSig>>) -> ModuleTypeIndex {
        let pos = self.pc;
        let sig_index = self.consume_sig_index(module, sig);
        if !self.enabled_features.has_wasmfx() && !(*sig).is_null() && (*sig).return_count() != 0 {
            self.errorf_str_with_arg::<ModuleTypeIndex>(pos, c"tag signature %u has non-void return".p(), sig_index);
            *sig.m() = Ptr::null();
            return ModuleTypeIndex { base: TypeIndex { index: 0 } };
        }
        sig_index
    }

    #[inline]
    pub unsafe fn consume_count(&self, name: Ptr<i8>, maximum: usize) -> u32 {
        let p = self.pc;
        let count = self.consume_u32v_with_tracer(name, self.tracer);
        if !self.tracer.is_null() {
            self.tracer.description_u32(count);
            if count == 1 {
                self.tracer.description(c": ".p());
            } else {
                self.tracer.next_line();
            }
        }
        if count as usize > maximum {
            self.errorf_str_with_3_args::<Ptr<i8>, u32, usize>(
                p,
                c"%s of %u exceeds internal limit of %zu".p(),
                name,
                count,
                maximum,
            );
            return 0;
        }
        count
    }

    #[inline]
    pub unsafe fn consume_func_index(&self, module: Ptr<WasmModule>, func: Ptr<Ptr<WasmFunction>>) -> u32 {
        self.consume_index(c"function".p(), module.functions.p(), func)
    }

    #[inline]
    pub unsafe fn consume_global_index(&self, module: Ptr<WasmModule>, global: Ptr<Ptr<WasmGlobal>>) -> u32 {
        self.consume_index(c"global".p(), module.globals.p(), global)
    }

    #[inline]
    pub unsafe fn consume_table_index(&self, module: Ptr<WasmModule>, table: Ptr<Ptr<WasmTable>>) -> u32 {
        self.consume_index(c"table".p(), module.tables.p(), table)
    }

    #[inline]
    pub unsafe fn consume_tag_index(&self, module: Ptr<WasmModule>, tag: Ptr<Ptr<WasmTag>>) -> u32 {
        self.consume_index(c"tag".p(), module.tags.p(), tag)
    }

    #[inline]
    pub unsafe fn consume_index<T: Copy>(
        &self,
        name: Ptr<i8>,
        vector: Ptr<vector<T, allocator<T>>>,
        ptr: Ptr<Ptr<T>>,
    ) -> u32 {
        let pos = self.pc;
        let index = self.consume_u32v_with_tracer(c"index".p(), self.tracer);
        if !self.tracer.is_null() {
            self.tracer.description(c": ".p());
            self.tracer.description_u32(index);
        }
        if index as usize >= vector.size() {
            self.errorf_str_with_4_args::<Ptr<i8>, u32, i32, Ptr<i8>>(
                pos,
                c"%s index %u out of bounds (%d entr%s)".p(),
                name,
                index,
                vector.size() as i32,
                if vector.size() == 1 { c"y".p() } else { c"ies".p() },
            );
            *ptr.m() = Ptr::null();
            return 0;
        }
        *ptr.m() = vector.index_mut(index as usize);
        index
    }

    #[inline]
    pub unsafe fn consume_limits_byte_memory(&self) -> LimitsByte {
        if !self.tracer.is_null() {
            self.tracer.bytes(self.pc, 1);
        }
        let limits = LimitsByte {
            flags: self.consume_u8(if LimitsByteType::Memory == LimitsByteType::Memory {
                c"memory limits flags".p()
            } else {
                c"table limits flags".p()
            }),
        };
        if !limits.is_valid() {
            self.errorf_str_with_2_args::<Ptr<i8>, u8>(
                self.pc().sub(1),
                c"invalid %s limits flags 0x%x".p(),
                if LimitsByteType::Memory == LimitsByteType::Memory { c"memory".p() } else { c"table".p() },
                limits.flags,
            );
        }
        if *limits.is_shared().to_ref() {
            // V8 does not support shared memory without a maximum.
            if !limits.has_maximum() {
                self.error_with_pc(self.pc().sub(1), c"shared memory must have a maximum defined".p());
            }
            // TODO(42204563): Implement proper handling of shared memories when
            // Shared Everything is enabled.
        }
        if !self.tracer.is_null() {
            if *limits.is_shared().to_ref() {
                self.tracer.description(c" shared".p());
            }
            if limits.is_64bit() {
                self.tracer.description(if LimitsByteType::Memory == LimitsByteType::Memory {
                    c" mem64".p()
                } else {
                    c" table64".p()
                });
            }
            self.tracer.description(if limits.has_maximum() { c" with maximum".p() } else { c" no maximum".p() });
            self.tracer.next_line();
        }
        limits
    }

    #[inline]
    pub unsafe fn consume_limits_byte_table(&self) -> LimitsByte {
        if !self.tracer.is_null() {
            self.tracer.bytes(self.pc, 1);
        }
        let limits = LimitsByte {
            flags: self.consume_u8(if LimitsByteType::Table == LimitsByteType::Memory {
                c"memory limits flags".p()
            } else {
                c"table limits flags".p()
            }),
        };
        if !limits.is_valid() {
            self.errorf_str_with_2_args::<Ptr<i8>, u8>(
                self.pc().sub(1),
                c"invalid %s limits flags 0x%x".p(),
                if LimitsByteType::Table == LimitsByteType::Memory { c"memory".p() } else { c"table".p() },
                limits.flags,
            );
        }
        if *limits.is_shared().to_ref() {
            if !self.enabled_features.has_shared() {
                // table
                self.error_with_pc(self.pc().sub(1), c"invalid table limits flags".p());
            } else {
                // TODO(42204563): Support shared tables.
                self.error_with_pc(self.pc().sub(1), c"shared tables are not supported yet".p());
            }
        }
        if !self.tracer.is_null() {
            if *limits.is_shared().to_ref() {
                self.tracer.description(c" shared".p());
            }
            if limits.is_64bit() {
                self.tracer.description(if LimitsByteType::Table == LimitsByteType::Memory {
                    c" mem64".p()
                } else {
                    c" table64".p()
                });
            }
            self.tracer.description(if limits.has_maximum() { c" with maximum".p() } else { c" no maximum".p() });
            self.tracer.next_line();
        }
        limits
    }

    #[inline]
    pub unsafe fn consume_table_flags(&self, table: Ptr<WasmTable>) {
        let limits = self.consume_limits_byte_table();
        table.m().has_maximum_size = limits.has_maximum();
        table.m().shared = limits.is_shared();
        table.m().address_type = limits.address_type();
        if table.is_table64() {
            self.detected_features.add_memory64();
        }
    }

    #[inline]
    pub unsafe fn consume_memory_flags(&self, memory: Ptr<WasmMemory>) {
        let limits = self.consume_limits_byte_memory();
        memory.m().has_maximum_pages = limits.has_maximum();
        memory.m().is_shared = limits.is_shared();
        memory.m().address_type = limits.address_type();
        if *memory.is_shared.to_ref() {
            self.detected_features.add_shared_memory();
        }
        if memory.is_memory64() {
            self.detected_features.add_memory64();
        }
    }

    #[inline]
    pub unsafe fn consume_global_flags(&self) -> pair<bool, SharedFlag> {
        let flags = self.consume_u8(c"global flags".p());
        if (flags as i32 & !3) != 0 {
            self.errorf_str_with_arg::<u8>(self.pc().sub(1), c"invalid global flags 0x%x".p(), flags);
            return pair::with_u1(false, SharedFlag::new(false));
        }
        let mutability = (flags & 1) != 0;
        let shared = (flags & 2) != 0;
        if !self.tracer.is_null() {
            self.tracer.bytes(self.pc.sub(1), 1); // The flags byte.
            if shared {
                self.tracer.description(c" shared".p());
            }
            self.tracer.description(if mutability { c" mutable".p() } else { c" immutable".p() });
        }
        if shared && !self.enabled_features.has_shared() {
            self.errorf_str_with_arg::<u8>(self.pc().sub(1), c"invalid global flags 0x%x".p(), flags);
            return pair::with_u1(false, SharedFlag::new(false));
        }
        if shared {
            // TODO(42204563): Support shared globals.
            self.error_with_pc(self.pc().sub(1), c"shared globals are not supported yet".p());
            return pair::with_u1(false, SharedFlag::new(false));
        }
        pair::with_u1(mutability, SharedFlag::from_copy(shared))
    }

    #[inline]
    pub unsafe fn consume_resizable_limits(
        &self,
        name: Ptr<i8>,
        units: Ptr<i8>,
        max_initial: u32,
        initial: Ptr<u32>,
        has_maximum: bool,
        max_maximum: usize,
        maximum: Ptr<usize>,
        type_: ResizableLimitsType,
    ) {
        let mut pos = self.pc();
        // Note that even if we read the values as 64-bit value, all V8 limits are
        // still within uint32_t range.
        let initial_64: usize = if matches!(type_, ResizableLimitsType::_64BitLimits) {
            self.consume_u64v(c"initial size".p(), self.tracer)
        } else {
            self.consume_u32v_with_tracer(c"initial size".p(), self.tracer) as usize
        };
        if initial_64 > max_initial as usize {
            self.errorf_str::<Ptr<i8>, usize, u32>(
                pos,
                c"initial %s size (%lu %s) is larger than implementation limit (%u %s)".p(),
                name,
                initial_64,
                units,
                max_initial,
                units,
            );
        }
        *initial.m() = initial_64 as u32;
        if !self.tracer.is_null() {
            self.tracer.description_u32(*initial);
            self.tracer.next_line();
        }
        if has_maximum {
            pos = self.pc();
            let maximum_64: usize = if matches!(type_, ResizableLimitsType::_64BitLimits) {
                self.consume_u64v(c"maximum size".p(), self.tracer)
            } else {
                self.consume_u32v_with_tracer(c"maximum size".p(), self.tracer) as usize
            };
            if maximum_64 > max_maximum {
                self.errorf_str::<Ptr<i8>, usize, usize>(
                    pos,
                    c"maximum %s size (%lu %s) is larger than implementation limit (%lu %s)".p(),
                    name,
                    maximum_64,
                    units,
                    max_maximum,
                    units,
                );
            }
            if maximum_64 < *initial as usize {
                self.errorf_str::<Ptr<i8>, usize, u32>(
                    pos,
                    c"maximum %s size (%lu %s) is less than initial (%u %s)".p(),
                    name,
                    maximum_64,
                    units,
                    *initial,
                    units,
                );
            }
            *maximum.m() = maximum_64;
            if !self.tracer.is_null() {
                self.tracer.description_usize(*maximum);
                self.tracer.next_line();
            }
        } else {
            *maximum.m() = max_initial as usize;
        }
    }

    /// Consumes a byte, and emits an error if it does not equal {expected}.
    #[inline]
    pub unsafe fn expect_u8(&self, name: Ptr<i8>, expected: u8) -> bool {
        let pos = self.pc();
        let value = self.consume_u8(name);
        if value != expected {
            self.errorf_str_with_3_args::<Ptr<i8>, u8, u8>(
                pos,
                c"expected %s 0x%02x, got 0x%02x".p(),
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
        &self,
        mut module: Ptr<WasmModule>,
        expected: ValueType,
        ends_with_struct_new: Ptr<bool>,
    ) -> ConstantExpression {
        if !self.tracer.is_null() {
            self.tracer.next_line_if_non_empty();
        }
        // To avoid initializing a {WasmFullDecoder} for the most common
        // expressions, we replicate their decoding and validation here. The
        // manually handled cases correspond to {ConstantExpression}'s kinds.
        // We need to make sure to check that the expression ends in {EXPR_END};
        // otherwise, it is just the first operand of a composite expression, and we
        // fall back to the default case.
        if !self.more() {
            self.error_with_msg(c"Beyond end of code".p());
            return ConstantExpression::new();
        }
        match *self.pc() as WasmOpcode {
            EXPR_I32_CONST => {
                let pair { first: value, second: length } =
                    self.read_i32v::<FullValidationTag, Ptr<i8>>(self.pc().add(1), c"i32.const".p());
                if self.failed() {
                    return ConstantExpression::new();
                }
                if self.lookahead(1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                    if !is_subtype_of_value_type(WASM_I32.to_value_type(), expected, module) {
                        {
                            let a = self.pc().add(1);
                            rt::object!(string, t_2 = expected.name());
                            let a_2 = t_2.c_str();
                            rt::object!(string, t_3 = WASM_I32_STATIC.p().name());
                            self.errorf_str_with_2_args::<Ptr<i8>, Ptr<i8>>(
                                a,
                                c"type error in constant expression[0] (expected %s, got %s)".p(),
                                a_2,
                                t_3.c_str(),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    if !self.tracer.is_null() {
                        self.tracer.initializer_expression(
                            self.pc,
                            self.pc.offset(length as isize).add(2),
                            WASM_I32.to_value_type(),
                        );
                    }
                    self.consume_bytes(length.wrapping_add(2), c"skip".p());
                    return ConstantExpression::i32_const(value);
                }
            }
            EXPR_REF_FUNC => {
                let pair { first: index, second: length } =
                    self.read_u32v::<FullValidationTag, Ptr<i8>>(self.pc().add(1), c"ref.func".p());
                if self.failed() {
                    return ConstantExpression::new();
                }
                if self.lookahead(1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                    if index as usize >= module.functions.size() {
                        self.errorf_str_with_arg::<u32>(
                            self.pc().add(1),
                            c"function index %u out of bounds".p(),
                            index,
                        );
                        return ConstantExpression::new();
                    }
                    let functype = module.functions.index_mut(index as usize).sig_index;
                    let functype_is_shared = module.type_(functype).is_shared;
                    let mut type_ =
                        ValueType::ref_module_type_index(functype, functype_is_shared, RefTypeKind::Function);
                    if self.enabled_features.has_custom_descriptors()
                        && (index >= module.num_imported_functions || module.functions.index_mut(index as usize).exact)
                    {
                        type_ = type_.as_exact(Exactness::Exact);
                    }
                    if !is_subtype_of_value_type(type_, expected, module) {
                        {
                            let a = self.pc().add(1);
                            rt::object!(string, t_2 = expected.name());
                            let a_2 = t_2.c_str();
                            rt::object!(string, t_3 = type_.name());
                            self.errorf_str_with_2_args::<Ptr<i8>, Ptr<i8>>(
                                a,
                                c"type error in constant expression[0] (expected %s, got %s)".p(),
                                a_2,
                                t_3.c_str(),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    module.functions.index_mut(index as usize).m().declared = true;
                    if !self.tracer.is_null() {
                        self.tracer.initializer_expression(self.pc, self.pc.offset(length as isize).add(2), type_);
                    }
                    self.consume_bytes(length.wrapping_add(2), c"skip".p());
                    return ConstantExpression::ref_func(index);
                }
            }
            EXPR_REF_NULL => {
                let pair { first: mut type_, second: length } = read_heap_type_full_validation_tag(
                    self.p().cast(),
                    self.pc().add(1),
                    self.enabled_features,
                    self.detected_features,
                );
                validate_heap_type::<{ FullValidationTag::VALIDATE }>(self.p().cast(), self.pc, module, type_);
                if self.failed() {
                    return ConstantExpression::new();
                }
                populate(type_.p(), module);
                if self.lookahead(1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                    if !is_subtype_of_value_type(ValueType::ref_null(type_), expected, module) {
                        {
                            let a = self.pc().add(1);
                            rt::object!(string, t_2 = expected.name());
                            let a_2 = t_2.c_str();
                            rt::object!(string, t_3 = ValueType::ref_null(type_).name());
                            self.errorf_str_with_2_args::<Ptr<i8>, Ptr<i8>>(
                                a,
                                c"type error in constant expression[0] (expected %s, got %s)".p(),
                                a_2,
                                t_3.c_str(),
                            );
                        }
                        return ConstantExpression::new();
                    }
                    if !self.tracer.is_null() {
                        self.tracer.initializer_expression(
                            self.pc,
                            self.pc.offset(length as isize).add(2),
                            ValueType::ref_null(type_),
                        );
                    }
                    self.consume_bytes(length.wrapping_add(2), c"skip".p());
                    return ConstantExpression::ref_null(type_);
                }
            }
            _ => {}
        }
        rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut sig = FixedSizeSignature0::<ValueType>::returns(expected));
        let body = FunctionBody::new(sig.p().cast(), self.pc_offset(), self.pc, self.end);
        let mut detected = WasmDetectedFeatures::new();
        let result: ConstantExpression;
        {
            // We need a scope for the decoder because its destructor resets some Zone
            // elements, which has to be done before we reset the Zone afterwards.
            rt::object!(WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>, decoder = <WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>>::construct_wasm_module(self.init_expr_zone.p(), module, self.enabled_features, detected.p(), body.p(), module.p()));
            let offset = self.pc_offset();
            decoder.decode_function_body();
            if !self.tracer.is_null() {
                // In case of error, decoder.end() is set to the position right before
                // the byte(s) that caused the error. For debugging purposes, we should
                // print these bytes, but we don't know how many of them there are, so
                // for now we have to guess. For more accurate behavior, we'd have to
                // pass {num_invalid_bytes} to every {decoder->decode_error()} call.
                let end: Ptr<u8> = if decoder.ok() {
                    decoder.end()
                } else {
                    rt::min(decoder.end().add(INVALID_BYTES_GUESS), self.end)
                };
                self.tracer.initializer_expression(self.pc, end, expected);
            }
            self.m().pc = decoder.end();
            if decoder.failed() {
                self.error_with_offset((*decoder.error()).offset(), decoder.error().message().c_str());
                return ConstantExpression::new();
            }
            if !decoder.interface().end_found() {
                self.error_with_msg(c"constant expression is missing 'end'".p());
                return ConstantExpression::new();
            }
            result = ConstantExpression::wire_bytes(offset, rt::ptr_diff(decoder.end(), decoder.start()) as u32);
            if !ends_with_struct_new.is_null() {
                *ends_with_struct_new.m() = decoder.interface().ends_with_struct_new();
            }
        }
        // We reset the zone here; its memory is not used anymore, and we do not
        // want memory from all constant expressions to add up.
        self.init_expr_zone.reset();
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
    pub unsafe fn consume_mutability(&self) -> bool {
        if !self.tracer.is_null() {
            self.tracer.bytes(self.pc, 1);
        }
        let val = self.consume_u8(c"mutability".p());
        if !self.tracer.is_null() {
            self.tracer.description(if val == 0 {
                c" immutable".p()
            } else {
                (if val == 1 { Ptr::new(rt::literal(b" mutable\0")) } else { Ptr::new(rt::literal(b" invalid\0")) })
                    .cast()
            });
        }
        if val > 1 {
            self.error_with_pc(self.pc.sub(1), c"invalid mutability".p());
        }
        val != 0
    }

    /// Pass a {module} to get a pre-{populate()}d ValueType. That's safe
    /// when the module's type section has already been fully decoded.
    #[inline]
    pub unsafe fn consume_value_type(&self, module: Ptr<WasmModule>) -> ValueType {
        let pair { first: mut result, second: length } = read_value_type_full_validation_tag(
            self.p().cast(),
            self.pc,
            self.enabled_features,
            self.detected_features,
        );
        validate_value_type::<{ FullValidationTag::VALIDATE }>(self.p().cast(), self.pc, self.module.get(), result);
        if self.ok() && !module.is_null() {
            populate_value_type(result.p(), module);
        }
        if !self.tracer.is_null() {
            self.tracer.bytes(self.pc, length);
            self.tracer.description_value_type(result);
        }
        self.consume_bytes(length, c"value type".p());
        result
    }

    #[inline]
    pub unsafe fn consume_heap_type(&self) -> HeapType {
        let pair { first: heap_type, second: length } =
            read_heap_type_full_validation_tag(self.p().cast(), self.pc, self.enabled_features, self.detected_features);
        validate_heap_type::<{ FullValidationTag::VALIDATE }>(self.p().cast(), self.pc, self.module.get(), heap_type);
        if !self.tracer.is_null() {
            self.tracer.bytes(self.pc, length);
            self.tracer.description_heap_type(heap_type);
        }
        self.consume_bytes(length, c"heap type".p());
        heap_type
    }

    #[inline]
    pub unsafe fn consume_storage_type(&self) -> ValueType {
        let opcode = self.read_u8::<FullValidationTag, Ptr<i8>>(self.pc(), c"expected 1 byte".p());
        match opcode {
            I8_CODE => {
                self.consume_bytes_with_tracer(1, c" i8".p(), self.tracer);
                WASM_I8.to_value_type()
            }
            I16_CODE => {
                self.consume_bytes_with_tracer(1, c" i16".p(), self.tracer);
                WASM_I16.to_value_type()
            }
            _ => {
                // It is not a packed type, so it has to be a value type.
                self.consume_value_type(Ptr::null())
            }
        }
    }

    #[inline]
    pub unsafe fn consume_sig(&self) -> Ptr<FunctionSig> {
        if !self.tracer.is_null() {
            self.tracer.next_line();
        }
        // Parse parameter types.
        let param_count = self.consume_count(c"param count".p(), V8_MAX_WASM_FUNCTION_PARAMS);
        // We don't know the return count yet, so decode the parameters into a
        // temporary SmallVector. This needs to be copied over into the permanent
        // storage later.
        rt::object!(SmallVector<ValueType, 8>, params = <SmallVector<ValueType, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(param_count as usize, rt::zeroed!(allocator<ValueType>)));
        for i in 0..param_count {
            *params.index_mut(i as usize).m() = self.consume_value_type(Ptr::null());
            if !self.tracer.is_null() {
                self.tracer.next_line_if_full();
            }
        }
        if !self.tracer.is_null() {
            self.tracer.next_line_if_non_empty();
        }
        // Parse return types.
        let return_count = self.consume_count(c"return count".p(), V8_MAX_WASM_FUNCTION_RETURNS);
        if return_count > 1 {
            self.detected_features.add_multi_value();
        }
        // Now that we know the param count and the return count, we can allocate
        // the permanent storage.
        let sig_builder = SignatureBuilder::<FunctionSig, ValueType>::new_wasm_module_signature_storage(
            self.module.signature_storage.p(),
            return_count as usize,
            param_count as usize,
        );
        for t in rt::values(params.begin_mut(), params.end_mut()) {
            sig_builder.add_param(t);
        }
        for _ in 0..return_count {
            sig_builder.add_return(self.consume_value_type(Ptr::null()));
            if !self.tracer.is_null() {
                self.tracer.next_line_if_full();
            }
        }
        if !self.tracer.is_null() {
            self.tracer.next_line_if_non_empty();
        }
        sig_builder.get()
    }

    #[inline]
    pub unsafe fn consume_struct(&self, mut is_descriptor: bool, mut is_shared: SharedFlag) -> Ptr<StructType> {
        let mut field_count = self.consume_count(c", field count".p(), V8_MAX_WASM_STRUCT_FIELDS);
        if self.failed() {
            return Ptr::null();
        }
        let mut fields = self.module.signature_storage.allocate_array::<ValueType>(field_count as usize);
        let mut mutabilities = self.module.signature_storage.allocate_array::<bool>(field_count as usize);
        let mut i: u32 = 0;
        while self.ok() && i < field_count {
            *fields.offset(i as isize).m() = self.consume_storage_type();
            *mutabilities.offset(i as isize).m() = self.consume_mutability();
            if !self.tracer.is_null() {
                self.tracer.next_line();
            }
            i += 1;
        }
        if self.failed() {
            return Ptr::null();
        }
        let mut offsets = self.module.signature_storage.allocate_array::<u32>(field_count as usize);
        let result = self.module.signature_storage.make_struct_type(
            field_count.p(),
            offsets.p(),
            fields.p(),
            mutabilities.p(),
            is_descriptor.p(),
            is_shared.p(),
        );
        result.initialize_offsets();
        result
    }

    #[inline]
    pub unsafe fn consume_array(&self, mut is_shared: SharedFlag) -> Ptr<ArrayType> {
        let mut element_type = self.consume_storage_type();
        let mut mutability = self.consume_mutability();
        if !self.tracer.is_null() {
            self.tracer.next_line();
        }
        if self.failed() {
            return Ptr::null();
        }
        self.module.signature_storage.make_array_type(element_type.p(), mutability.p(), is_shared.p())
    }

    /// Consume the attribute field of an exception.
    #[inline]
    pub unsafe fn consume_exception_attribute(&self) -> u32 {
        let pos = self.pc;
        let attribute = self.consume_u32v(c"exception attribute".p());
        if !self.tracer.is_null() {
            self.tracer.bytes(pos, rt::ptr_diff(self.pc, pos) as u32);
        }
        if attribute != EXCEPTION_ATTRIBUTE {
            self.errorf_str_with_arg::<u32>(pos, c"exception attribute %u not supported".p(), attribute);
            return 0;
        }
        attribute
    }

    #[inline]
    pub unsafe fn consume_element_segment_header(&self) -> WasmElemSegment {
        let pos = self.pc();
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
        let flag = self.consume_u32v_with_tracer(c"flag".p(), self.tracer);
        if (flag & full_mask as u32) != flag {
            self.errorf_str_with_arg::<u32>(pos, c"illegal flag value %u".p(), flag);
            return WasmElemSegment::new();
        }
        let is_shared = SharedFlag::new((flag & shared_flag as u32) != 0);
        if *is_shared.to_ref() && !self.enabled_features.has_shared() {
            self.errorf_str_with_arg::<u32>(pos, c"illegal flag value %u".p(), flag);
            return WasmElemSegment::new();
        }
        if *is_shared.to_ref() {
            // TODO(42204563): Support shared element segments.
            self.error_with_pc(pos, c"shared element segments are not supported yet.".p());
            return WasmElemSegment::new();
        }
        if *is_shared.to_ref() {
            self.module.m().has_shared_part = true;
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
        if !self.tracer.is_null() {
            self.tracer.description(c": ".p());
            self.tracer.description(if matches!(status, WasmElemSegmentStatus::StatusActive) {
                c"active".p()
            } else if matches!(status, WasmElemSegmentStatus::StatusPassive) {
                c"passive,".p()
            } else {
                c"declarative,".p()
            });
        }
        let element_type: ElementType = if (flag & expressions_as_elements_mask as u32) != 0 {
            ElementType::ExpressionElements
        } else {
            ElementType::FunctionIndexElements
        };
        let has_table_index = is_active && (flag & has_table_index_or_is_declarative_mask as u32) != 0;
        let mut table_index: u32 = 0;
        if has_table_index {
            table_index = self.consume_u32v_with_tracer(c", table index".p(), self.tracer);
            if !self.tracer.is_null() {
                self.tracer.description_u32(table_index);
            }
        }
        if is_active && table_index as usize >= self.module.tables.size() {
            // If `has_table_index`, we have an explicit table index. Otherwise, we
            // always have the implicit table index 0.
            self.errorf_str_with_2_args::<Ptr<i8>, u32>(
                pos,
                c"out of bounds%s table index %u".p(),
                if has_table_index { Ptr::new(rt::EMPTY.as_ptr()) } else { c" implicit".p() },
                table_index,
            );
            return WasmElemSegment::new();
        }
        let table_type: ValueType = if is_active {
            self.module.tables.index_mut(table_index as usize).type_
        } else {
            WASM_BOTTOM.to_value_type()
        };
        let mut offset = ConstantExpression::new();
        if is_active {
            if !self.tracer.is_null() {
                self.tracer.description(c", offset:".p());
                self.tracer.next_line();
            }
            offset = self.consume_init_expr(
                self.module.get(),
                (if self.module.tables.index_mut(table_index as usize).is_table64() { WASM_I64 } else { WASM_I32 })
                    .to_value_type(),
                Ptr::null(),
            );
            // Failed to parse offset initializer, return early.
            if self.failed() {
                return WasmElemSegment::new();
            }
        }
        // Denotes an active segment without table index, type, or element kind.
        let backwards_compatible_mode = is_active && (flag & has_table_index_or_is_declarative_mask as u32) == 0;
        let type_: ValueType;
        if matches!(element_type, ElementType::ExpressionElements) {
            if backwards_compatible_mode {
                type_ = WASM_FUNC_REF.to_value_type();
            } else {
                if !self.tracer.is_null() {
                    self.tracer.description(c" element type:".p());
                }
                type_ = self.consume_value_type(self.module.get());
                if self.failed() {
                    return WasmElemSegment::new();
                }
            }
        } else {
            if !backwards_compatible_mode {
                // We have to check that there is an element kind of type Function. All
                // other element kinds are not valid yet.
                if !self.tracer.is_null() {
                    self.tracer.description(c" ".p());
                }
                let val = self.consume_u8_with_tracer(c"element type: function".p(), self.tracer);
                if val != EXTERNAL_FUNCTION {
                    self.errorf_str_with_2_args::<u8, ImportExportKindCode>(
                        pos,
                        c"illegal element kind 0x%x. Must be 0x%x".p(),
                        val,
                        EXTERNAL_FUNCTION,
                    );
                    return WasmElemSegment::new();
                }
            }
            type_ = WASM_FUNC_REF.as_non_null().to_value_type();
        }
        if is_active && !is_subtype_of_value_type(type_, table_type, self.module.get()) {
            {
                rt::object!(string, t = type_.name());
                let a = t.c_str();
                rt::object!(string, t_2 = table_type.name());
                self.errorf_str_with_3_args::<Ptr<i8>, u32, Ptr<i8>>(
                    pos,
                    c"Element segment of type %s is not a subtype of referenced table %u (of type %s)".p(),
                    a,
                    table_index,
                    t_2.c_str(),
                );
            }
            return WasmElemSegment::new();
        }
        // TODO(14616): Is this too restrictive?
        if is_active && !strong_alias::eq(is_shared, self.module.tables.index_mut(table_index as usize).shared) {
            self.error_with_pc(
                pos,
                c"Shared (resp. non-shared) element segments must refer to shared (resp. non-shared) tables".p(),
            );
            return WasmElemSegment::new();
        }
        let num_elem = self.consume_count(c" number of elements".p(), max_table_init_entries() as usize);
        if is_active {
            WasmElemSegment::with_shared(
                is_shared,
                type_,
                table_index,
                offset,
                element_type,
                num_elem,
                self.pc_offset(),
            )
        } else {
            WasmElemSegment::with_status(status, is_shared, type_, element_type, num_elem, self.pc_offset())
        }
    }

    #[inline]
    pub unsafe fn consume_data_segment_header(&self) -> DataSegmentHeader {
        let pos = self.pc();
        let flag = self.consume_u32v_with_tracer(c"flag".p(), self.tracer);
        if (flag & !0b1011) != 0 {
            self.errorf_str_with_arg::<u32>(pos, c"illegal flag value %u".p(), flag);
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(SharedFlag),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        let status_flag = flag & 3;
        if !self.tracer.is_null() {
            self.tracer.description(c": ".p());
            self.tracer.description(if status_flag == SegmentFlags::ActiveNoIndex as u32 {
                c"active no index".p()
            } else if status_flag == SegmentFlags::Passive as u32 {
                c"passive".p()
            } else if status_flag == SegmentFlags::ActiveWithIndex as u32 {
                c"active with index".p()
            } else {
                c"unknown".p()
            });
        }
        if status_flag != SegmentFlags::ActiveNoIndex as u32
            && status_flag != SegmentFlags::Passive as u32
            && status_flag != SegmentFlags::ActiveWithIndex as u32
        {
            self.errorf_str_with_arg::<u32>(pos, c"illegal flag value %u".p(), flag);
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(SharedFlag),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        let is_shared = SharedFlag::new((flag & 8) != 0);
        if *is_shared.to_ref() && !self.enabled_features.has_shared() {
            self.errorf_str_with_arg::<u32>(pos, c"illegal flag value %u.".p(), flag);
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(SharedFlag),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        if *is_shared.to_ref() {
            // TODO(42204563): Support shared data segments.
            self.error_with_pc(pos, c"shared data segments are not supported yet.".p());
            return DataSegmentHeader {
                is_active: false,
                is_shared: rt::zeroed!(SharedFlag),
                memory_index: 0,
                dest_addr: ConstantExpression::new(),
            };
        }
        if *is_shared.to_ref() {
            self.module.m().has_shared_part = true;
        }
        if !self.tracer.is_null() {
            if *is_shared.to_ref() {
                self.tracer.description(c" shared".p());
            }
            self.tracer.next_line();
        }
        let is_active =
            status_flag == SegmentFlags::ActiveNoIndex as u32 || status_flag == SegmentFlags::ActiveWithIndex as u32;
        let mem_index: u32 = if status_flag == SegmentFlags::ActiveWithIndex as u32 {
            self.consume_u32v_with_tracer(c"memory index".p(), self.tracer)
        } else {
            0
        };
        let mut offset = ConstantExpression::new();
        if is_active {
            let num_memories = self.module.memories.size();
            if mem_index as usize >= num_memories {
                self.errorf_str_with_3_args::<u32, usize, Ptr<i8>>(
                    pos,
                    c"invalid memory index %u for data section (having %zu memor%s)".p(),
                    mem_index,
                    num_memories,
                    if num_memories == 1 { c"y".p() } else { c"ies".p() },
                );
                return DataSegmentHeader {
                    is_active: false,
                    is_shared: rt::zeroed!(SharedFlag),
                    memory_index: 0,
                    dest_addr: ConstantExpression::new(),
                };
            }
            let expected_type =
                (if self.module.memories.index_mut(mem_index as usize).is_memory64() { WASM_I64 } else { WASM_I32 })
                    .to_value_type();
            offset = self.consume_init_expr(self.module.get(), expected_type, Ptr::null());
        }
        DataSegmentHeader { is_active, is_shared, memory_index: mem_index, dest_addr: offset }
    }

    #[inline]
    pub unsafe fn consume_element_func_index(&self, module: Ptr<WasmModule>, expected: ValueType) -> u32 {
        let mut func: Ptr<WasmFunction> = Ptr::null();
        let initial_pc = self.pc();
        let index = self.consume_func_index(module, func.p());
        if !self.tracer.is_null() {
            self.tracer.next_line();
        }
        if self.failed() {
            return index;
        }
        rt::dcheck!(!func.is_null());
        rt::dcheck!(index == func.func_index);
        let entry_type = ValueType::ref_module_type_index(
            func.sig_index,
            module.type_(func.sig_index).is_shared,
            RefTypeKind::Function,
        );
        // DCHECK(module->type(func->sig_index).kind == TypeDefinition::FUNCTION);
        // DCHECK(IsSubtypeOf(entry_type, expected, module));
        if !(WASM_FUNC_REF.eq(expected) && !self.enabled_features.has_shared()) {
            if !is_subtype_of_value_type(entry_type, expected, module) {
                {
                    rt::object!(string, t = expected.name());
                    let a = t.c_str();
                    rt::object!(string, t_2 = entry_type.name());
                    self.errorf_str_with_2_args::<Ptr<i8>, Ptr<i8>>(
                        initial_pc,
                        c"Invalid type in element entry: expected %s, got %s instead.".p(),
                        a,
                        t_2.c_str(),
                    );
                }
                return index;
            }
        }
        func.m().declared = true;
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
    unsafe fn destroy(this: *mut ModuleDecoderImpl) { ModuleDecoderImpl::destroy(&*this) }
}

pub static MODULE_DECODER_IMPL_VTABLE: rt::Const<(rt::VTable<ModuleDecoderImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ModuleDecoderImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { (*p0).on_first_error() },
        },
    },));
