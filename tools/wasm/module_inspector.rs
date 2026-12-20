// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/wasm/module-inspector.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{__errno_location, cerr, cin, cout, isatty, strcmp, strncmp, strtol};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_initialization::V8;
use crate::lib::__atomic::atomic::__atomic_base_ForceState_0;
use crate::lib::__hash_table::{__hash_iterator, __hash_node_06fd};
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_NamesProvider, unique_ptr_OffsetsProvider,
    unique_ptr_WasmModule,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ofstream_0};
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_c4c2, __tree_const_iterator_u32_9018,
    __tree_iterator_c4b4, __tree_node_4bde, __tree_node___value_type_i32_u32_void_ptr,
    __tree_node___value_type_u32_u32_void_ptr,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_a8df9, pair};
use crate::lib::__vector::vector::{
    __Cr_vector_Entry_eddd7, __Cr_vector_LabelInfo_450ce, vector_BigO, vector_ElementOfImplCorpusType, vector_JsType,
    vector_TypeDefinition, vector_WasmDataSegment, vector_WasmElemSegment, vector_WasmFunction, vector_WasmGlobal,
    vector_WasmStringRefLiteral, vector_WasmTable, vector_WasmTag, vector_i32, vector_pair_i32_i32,
    vector_pair_u32_u32,
};
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::iomanip::{__Cr_setprecision_i32_62ece, op_shl___iom_t5_ref, op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{fixed, ios_base, left, right};
use crate::lib::istream::istream;
use crate::lib::map::{
    __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_WasmOpcode_map_i32_u32,
    map_i32_u32, map_u32_u32,
};
use crate::lib::set::set_u32;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_WasmOpcode_Entry};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_0bc23, base_Vector_d161b};
use crate::src::codegen::signature::{FixedSizeSignature_ValueType_1, Signature, internal_FixedSizeSignature_bf14f};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_NamesProvider_0;
use crate::src::libplatform::default_platform::NewDefaultPlatform;
use crate::src::strings::unicode::utf8_variant;
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag, ITracer, ITracer_NoTrace};
use crate::src::wasm::function_body_decoder_impl::{
    ImmI32Immediate, IndexImmediate, Populate_ValueType_ptr, WasmDecoder, read_value_type_FullValidationTag,
};
use crate::src::wasm::module_decoder::{DecodeWasmModuleForDisassembler, SectionName};
use crate::src::wasm::module_decoder_impl::{ModuleDecoderImpl, WasmSectionIterator, consume_string_ITracer_ptr};
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder::{StringBuilder, op_shl, op_shl_i8_ptr, op_shl_string_ref, op_shl_u32};
use crate::src::wasm::string_builder_multiline::{GetNumDigits, LabelInfo, MultiLineStringBuilder};
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, TypeIndex, ValueType};
use crate::src::wasm::wasm_constants::{
    kDataSegmentCode, kElementSegmentCode, kFieldCode, kFunctionCode, kGlobalCode, kLabelCode, kLocalCode, kMemoryCode,
    kModuleCode, kNameSectionCode, kTableCode, kTagCode, kTypeCode,
};
use crate::src::wasm::wasm_disassembler::PrintSignatureOneLine;
use crate::src::wasm::wasm_disassembler_impl::{
    AllocateOffsetsProvider, FunctionBodyDisassembler, FunctionBodyDisassembler_FunctionHeader, Indentation,
    ModuleDisassembler,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, TypeDefinition, WasmFunction, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kExprBlock, kExprEnd, kExprGlobalGet, kExprI32Const, kExprIf, kExprLocalGet, kExprLoop,
    kExprTry,
};
use crate::src::wasm::wasm_result::{Result__shared_ptr_WasmModule, WasmError};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__algorithm::sort::{
    sort_66ce, sort___wrap_iter_Entry_ptr_Lambda, sort___wrap_iter_pair_u32_u32_ptr_fn,
};
use crate::test_::common::copies::lib::__math::logarithms::log10_usize_0;
use crate::test_::common::copies::lib::__numeric::accumulate::accumulate___wrap_iter_usize_ptr_u64;
use crate::tools::wasm::mjsunit_module_disassembler_impl::{MjsunitModuleDis, kHexChars};

pub unsafe fn PrintHelp(argv: *mut *mut i8) -> i32 {
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Usage: Specify an action and a module in any order.\n".as_ptr()), c"The action can be any of:\n".as_ptr()), c" --help\n".as_ptr()), c"     Print this help and exit.\n".as_ptr()), c" --list-functions\n".as_ptr()), c"     List functions in the given module\n".as_ptr()), c" --list-signatures\n".as_ptr()), c"     List signatures with their use counts in the given module\n".as_ptr()), c" --section-stats\n".as_ptr()), c"     Show information about sections in the given module\n".as_ptr()), c" --instruction-stats\n".as_ptr()), c"     Show information about instructions in the given module\n".as_ptr()), c" --function-stats [bucket_size] [bucket_count]\n".as_ptr()), c"    Show distribution of function sizes in the given module.\n".as_ptr()), c"    An optional bucket size and bucket count can be passed.\n".as_ptr()), c" --type-stats\n".as_ptr()), c"    Show information about types defined in the module\n".as_ptr()), c" --single-wat FUNC_INDEX\n".as_ptr()), c"     Print function FUNC_INDEX in .wat format\n".as_ptr()), c" --full-wat\n".as_ptr()), c"     Print full module in .wat format\n".as_ptr()), c" --single-hexdump FUNC_INDEX\n".as_ptr()), c"     Print function FUNC_INDEX in annotated hex format\n".as_ptr()), c" --full-hexdump\n".as_ptr()), c"     Print full module in annotated hex format\n".as_ptr()), c" --mjsunit\n".as_ptr()), c"     Print full module in mjsunit/wasm-module-builder.js syntax\n".as_ptr()), c" --strip\n".as_ptr()), c"     Dump the module, in binary format, without its Name".as_ptr()), c" section (requires using -o as well)\n".as_ptr()), c"\n".as_ptr()), c"Options:\n".as_ptr()), c" --offsets\n".as_ptr()), c"     Include module-relative offsets in output\n".as_ptr()), c" -o OUTFILE or --output OUTFILE\n".as_ptr()), c"     Send output to OUTFILE instead of <stdout>\n".as_ptr());
    1
}

pub type OutputMode = i32;
pub mod output_mode {
    pub const kWat: i32 = 0;
    pub const kHexDump: i32 = 1;
}

pub unsafe fn PrintHexBytesCore(mut ptr: *mut i8, num_bytes: u32, start: *const u8) -> *mut i8 {
    for i in 0..num_bytes {
        let b = *start.offset(i as isize);
        let v_1 = ptr;
        ptr = v_1.add(1);
        *v_1 = b'0' as i8;
        let v_2 = ptr;
        ptr = v_2.add(1);
        *v_2 = b'x' as i8;
        let v_3 = ptr;
        ptr = v_3.add(1);
        *v_3 = *(kHexChars.p() as *const i8).offset((b as i32 >> 4) as isize);
        let v_4 = ptr;
        ptr = v_4.add(1);
        *v_4 = *(kHexChars.p() as *const i8).offset((b & 0xF) as isize);
        let v_5 = ptr;
        ptr = v_5.add(1);
        *v_5 = b',' as i8;
        let v_6 = ptr;
        ptr = v_6.add(1);
        *v_6 = b' ' as i8;
    }
    ptr
}

pub unsafe fn WriteEscaped(out: *mut StringBuilder, text: *const i8, length: usize) {
    for i in 0..length {
        let c = *text.add(i) as u8;
        if c >= 32 && c != 92 {
            op_shl(out, c as i8);
            continue;
        }
        match c {
            // C/C++ also knows '\a', but JS does not, and we want to be language
            // agnostic, so play it safe and fall through to the hex escape.
            // clang-format off
            8 => {
                op_shl_i8_ptr(out, c"\\b".as_ptr());
            }
            b'\t' => {
                op_shl_i8_ptr(out, c"\\t".as_ptr());
            }
            b'\n' => {
                op_shl_i8_ptr(out, c"\\n".as_ptr());
            }
            11 => {
                op_shl_i8_ptr(out, c"\\v".as_ptr());
            }
            12 => {
                op_shl_i8_ptr(out, c"\\f".as_ptr());
            }
            b'\r' => {
                op_shl_i8_ptr(out, c"\\r".as_ptr());
            }
            b'\\' => {
                op_shl_i8_ptr(out, c"\\\\".as_ptr());
            }
            _ => {
                op_shl(
                    op_shl(
                        op_shl_i8_ptr(out, c"\\x".as_ptr()),
                        *(kHexChars.p() as *const i8).offset((c as i32 >> 4) as isize),
                    ),
                    *(kHexChars.p() as *const i8).offset((c & 0xf) as isize),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatistics {
    pub entries: unordered_map_WasmOpcode_Entry,
    pub immediates: map_WasmOpcode_map_i32_u32,
    pub total_code_size_: usize,
    pub locals_count_: u32,
    pub locals_size_: u32,
}

impl rt::Destroy for InstructionStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionStatistics) { InstructionStatistics::dtor(this) }
}

impl InstructionStatistics {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).entries = unordered_map_WasmOpcode_Entry::new();
        map_WasmOpcode_map_i32_u32::ctor(&raw mut (*this).immediates);
        (*this).total_code_size_ = 0;
        (*this).locals_count_ = 0;
        (*this).locals_size_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_WasmOpcode_map_i32_u32::__Cr_dtor_47fff(&raw mut (*this).immediates);
        unordered_map_WasmOpcode_Entry::__Cr_dtor_0fbf7(&raw mut (*this).entries);
    }

    #[inline]
    pub unsafe fn Record(this: *mut Self, opcode: WasmOpcode, size: u32) {
        let entry =
            unordered_map_WasmOpcode_Entry::op_index_WasmOpcode_ref(&raw mut (*this).entries, &raw const opcode);
        (*entry).opcode = opcode;
        (*entry).count = (*entry).count.wrapping_add(1);
        (*entry).total_size = (*entry).total_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn RecordImmediate(this: *mut Self, opcode: WasmOpcode, imm_value: i32) {
        let map = map_WasmOpcode_map_i32_u32::op_index_WasmOpcode_ref(&raw mut (*this).immediates, &raw const opcode);
        let p_1 = map_i32_u32::__Cr_op_index_i32_ref_36e8c(map, &raw const imm_value);
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn RecordCodeSize(this: *mut Self, chunk: usize) {
        (*this).total_code_size_ = (*this).total_code_size_.wrapping_add(chunk);
    }

    #[inline]
    pub unsafe fn RecordLocals(this: *mut Self, count: u32, size: u32) {
        (*this).locals_count_ = (*this).locals_count_.wrapping_add(count);
        (*this).locals_size_ = (*this).locals_size_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn WriteTo(this: *mut Self, out: *mut ostream) {
        // Sort by number of occurrences.
        let mut sorted = __Cr_vector_Entry_eddd7::new();
        let _sorted = rt::guard(&raw mut sorted);
        __Cr_vector_Entry_eddd7::__Cr_reserve_usize_4df19(
            &raw mut sorted,
            unordered_map_WasmOpcode_Entry::size(&raw const (*this).entries),
        );
        let mut begin_1 = unordered_map_WasmOpcode_Entry::begin(&raw mut (*this).entries);
        let end_1 = unordered_map_WasmOpcode_Entry::end(&raw mut (*this).entries);
        while !__Cr_op_eq_T_T_95895::<WasmOpcode, InstructionStatistics_Entry>(begin_1, end_1) {
            let e = begin_1.op_deref() as *const pair<WasmOpcode, InstructionStatistics_Entry>;
            __Cr_vector_Entry_eddd7::__Cr_push_back_T_7444b(&raw mut sorted, (*e).second);
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_06fd>>::op_inc(&raw mut begin_1);
        }
        sort___wrap_iter_Entry_ptr_Lambda(
            __Cr_vector_Entry_eddd7::begin(&raw mut sorted),
            __Cr_vector_Entry_eddd7::end(&raw mut sorted),
            InstructionStatistics_WriteTo_Lambda_148 { _empty: 0 },
        );
        // Prepare column widths.
        let mut longest_mnemo: i32 = 0;
        for e in rt::each(
            __Cr_vector_Entry_eddd7::begin(&raw mut sorted).__i_,
            __Cr_vector_Entry_eddd7::end(&raw mut sorted).__i_,
        ) {
            let s = rt::strlen(WasmOpcodes::OpcodeName((*e).opcode)) as i32;
            if s > longest_mnemo {
                longest_mnemo = s;
            }
        }
        let kSpacing: i32 = 2;
        longest_mnemo = longest_mnemo.max(11).wrapping_add(kSpacing);
        let highest_count = (*__Cr_vector_Entry_eddd7::op_index(&raw mut sorted, 0)).count;
        let mut count_digits = GetNumDigits(highest_count);
        count_digits = count_digits.max(5);
        // Print headline.
        op_shl_char_traits_i8_i8_ptr(
            ostream::__Cr_op_shl_fn_912af(op_shl_i8_char_traits_i8(out, setw(longest_mnemo)), Some(left)),
            c"Instruction".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::__Cr_op_shl_fn_912af(op_shl_i8_char_traits_i8(out, setw(count_digits)), Some(right)),
            c"count".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(kSpacing)), c" ".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(8)), c"tot.size".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(kSpacing)), c" ".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(8)), c"avg.size".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(kSpacing)), c" ".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(8)), c"% of code\n".as_ptr());
        // Print instruction counts.
        let PrintLine = InstructionStatistics_WriteTo_Lambda_175 {
            out,
            longest_mnemo: &raw mut longest_mnemo,
            count_digits: &raw mut count_digits,
            this_: this,
        };
        for e in rt::each(
            __Cr_vector_Entry_eddd7::begin(&raw mut sorted).__i_,
            __Cr_vector_Entry_eddd7::end(&raw mut sorted).__i_,
        ) {
            InstructionStatistics_WriteTo_Lambda_175::call(
                &raw const PrintLine,
                WasmOpcodes::OpcodeName((*e).opcode),
                (*e).count,
                (*e).total_size,
            );
        }
        op_shl_char_traits_i8_i8_ptr(out, c"\n".as_ptr());
        InstructionStatistics_WriteTo_Lambda_175::call(
            &raw const PrintLine,
            c"locals".as_ptr(),
            (*this).locals_count_,
            (*this).locals_size_,
        );
        // Print most common immediate values.
        let mut begin_4 = map_WasmOpcode_map_i32_u32::begin::<__tree_node_4bde>(&raw mut (*this).immediates);
        let end_4 = map_WasmOpcode_map_i32_u32::end::<__tree_node_4bde>(&raw mut (*this).immediates);
        while __Cr_op_ne_T_T_c0603::<WasmOpcode, map_i32_u32, __tree_node_4bde>(begin_4, end_4) {
            {
                let imm = __map_iterator::<__tree_iterator_c4b4>::__Cr_op_deref_const_c8ca7(&raw const begin_4)
                    as *const pair<WasmOpcode, map_i32_u32>;
                let opcode = (*imm).first;
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(out, c"\nMost common immediates for ".as_ptr()),
                        WasmOpcodes::OpcodeName(opcode),
                    ),
                    c":\n".as_ptr(),
                );
                let mut counts = vector_pair_i32_i32::new();
                let _counts = rt::guard(&raw mut counts);
                vector_pair_i32_i32::__Cr_reserve_usize_4df19(
                    &raw mut counts,
                    map_i32_u32::size(&raw const (*imm).second),
                );
                let mut begin_5 =
                    map_i32_u32::begin_const::<__tree_node___value_type_i32_u32_void_ptr>(&raw const (*imm).second);
                let end_5 =
                    map_i32_u32::end_const::<__tree_node___value_type_i32_u32_void_ptr>(&raw const (*imm).second);
                while __Cr_op_ne_T_T_02a41::<i32, u32, __tree_node___value_type_i32_u32_void_ptr>(begin_5, end_5) {
                    let pair = __map_const_iterator::<__tree_const_iterator_c4c2>::__Cr_op_deref_const_cfabb(
                        &raw const begin_5,
                    );
                    vector_pair_i32_i32::__Cr_push_back_T_780bf(
                        &raw mut counts,
                        pair::<i32, i32>::new_i32_u32_0(__Cr_make_pair_T_T_525_a8df9::<i32, u32>(
                            (*pair).first,
                            (*pair).second,
                        )),
                    );
                    __map_const_iterator::<__tree_const_iterator_c4c2>::op_inc(&raw mut begin_5);
                }
                sort_66ce(
                    vector_pair_i32_i32::begin(&raw mut counts),
                    vector_pair_i32_i32::end(&raw mut counts),
                    InstructionStatistics_WriteTo_Lambda_205 { _empty: 0 },
                );
                let kImmLen: i32 = 9; // Length of "Immediate".
                let count_len = GetNumDigits((*vector_pair_i32_i32::op_index(&raw mut counts, 0)).second as u32).max(5);
                // How many most-common values to show.
                let print_top = vector_pair_i32_i32::size(&raw const counts).min(10);
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(kImmLen)), c"Immediate".as_ptr());
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(kSpacing)), c" ".as_ptr());
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(count_len)), c"count".as_ptr()),
                    c"\n".as_ptr(),
                );
                for i in 0..print_top {
                    ostream::op_shl_i32(
                        op_shl_i8_char_traits_i8(out, setw(kImmLen)),
                        (*vector_pair_i32_i32::op_index(&raw mut counts, i)).first,
                    );
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, setw(kSpacing)), c" ".as_ptr());
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_i8_char_traits_i8(out, setw(count_len)),
                            (*vector_pair_i32_i32::op_index(&raw mut counts, i)).second,
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            __map_iterator::<__tree_iterator_c4b4>::op_inc(&raw mut begin_4);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatistics_WriteTo_Lambda_148 {
    pub _empty: u8,
}

impl InstructionStatistics_WriteTo_Lambda_148 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: InstructionStatistics_Entry, b: InstructionStatistics_Entry) -> bool {
        a.count > b.count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatistics_WriteTo_Lambda_175 {
    pub out: *mut ostream,
    pub longest_mnemo: *mut i32,
    pub count_digits: *mut i32,
    pub this_: *mut InstructionStatistics,
}

impl InstructionStatistics_WriteTo_Lambda_175 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, count: u32, total_size: u32) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::__Cr_op_shl_fn_912af(
                op_shl_i8_char_traits_i8((*this).out, setw(*(*this).longest_mnemo)),
                Some(left),
            ),
            name,
        );
        ostream::op_shl_u32(
            ostream::__Cr_op_shl_fn_912af(
                op_shl_i8_char_traits_i8((*this).out, setw(*(*this).count_digits)),
                Some(right),
            ),
            count,
        );
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8((*this).out, setw(2)), c" ".as_ptr());
        ostream::op_shl_u32(op_shl_i8_char_traits_i8((*this).out, setw(8)), total_size);
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8((*this).out, setw(2)), c" ".as_ptr());
        ostream::op_shl_f64(
            op_shl_i8_char_traits_i8(
                op_shl___iom_t5_ref(
                    ostream::__Cr_op_shl_fn_912af((*this).out, Some(fixed)),
                    __Cr_setprecision_i32_62ece(2),
                ),
                setw(8),
            ),
            total_size as f64 / count as f64,
        );
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8((*this).out, setw(2)), c" ".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f64(
                op_shl_i8_char_traits_i8(
                    op_shl___iom_t5_ref(
                        ostream::__Cr_op_shl_fn_912af((*this).out, Some(fixed)),
                        __Cr_setprecision_i32_62ece(1),
                    ),
                    setw(8),
                ),
                100.0 * total_size as f64 / (*(*this).this_).total_code_size_ as f64,
            ),
            c"%\n".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatistics_WriteTo_Lambda_205 {
    pub _empty: u8,
}

impl InstructionStatistics_WriteTo_Lambda_205 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: pair<i32, u32>, b: pair<i32, u32>) -> bool { a.second > b.second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatistics_Entry {
    pub opcode: WasmOpcode,
    pub count: u32,
    pub total_size: u32,
}

impl InstructionStatistics_Entry {
    #[inline]
    pub unsafe fn new() -> Self { Self { opcode: 0, count: 0, total_size: 0 } }
}

/// A variant of FunctionBodyDisassembler that can produce "annotated hex dump"
/// format, e.g.:
///     0xfb, 0x07, 0x01,  // struct.new $type1
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedFunctionDis {
    pub base: FunctionBodyDisassembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedFunctionDis_vtable {
    pub destroy: unsafe fn(*mut ExtendedFunctionDis),
    pub delete: unsafe fn(*mut ExtendedFunctionDis),
    pub onFirstError: unsafe fn(*mut ExtendedFunctionDis),
}

impl rt::Destroy for ExtendedFunctionDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtendedFunctionDis) { ExtendedFunctionDis::dtor(this) }
}

pub static ExtendedFunctionDis_VTABLE: rt::Const<(rt::VTable<ExtendedFunctionDis_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExtendedFunctionDis_vtable {
            destroy: ExtendedFunctionDis::dtor,
            delete: |p0| unsafe {
                ExtendedFunctionDis::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
        },
    },));

impl ExtendedFunctionDis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FunctionBodyDisassembler::dtor(this as *mut FunctionBodyDisassembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        func_index: u32,
        detected: *mut WasmDetectedFeatures,
        sig: *const Signature<ValueType>,
        start: *const u8,
        end: *const u8,
        offset: u32,
        wire_bytes: ModuleWireBytes,
        names: *mut NamesProvider,
    ) {
        FunctionBodyDisassembler::ctor(
            this as *mut FunctionBodyDisassembler,
            zone,
            module,
            func_index,
            detected,
            sig,
            start,
            end,
            offset,
            wire_bytes,
            names,
        );
        *(this as *mut *const rt::Table) = &raw const ExtendedFunctionDis_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn HexDump(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        include_header: FunctionBodyDisassembler_FunctionHeader,
    ) {
        (*this).base.out_ = out;
        if !Decoder::more(this as *const Decoder) {
            // Fuzzers...
            return;
        }
        // Print header.
        if include_header == FunctionBodyDisassembler::kPrintHeader {
            op_shl_i8_ptr(out as *mut StringBuilder, c"  // func ".as_ptr());
            NamesProvider::PrintFunctionName(
                (*this).base.names_,
                out as *mut StringBuilder,
                (*this).base.func_index_,
                NamesProvider::kDevTools,
                NamesProvider::kDontPrintIndex,
            );
            PrintSignatureOneLine(
                out as *mut StringBuilder,
                (*this).base.base.sig_,
                (*this).base.func_index_,
                (*this).base.names_,
                true,
                NamesProvider::kIndexAsComment,
            );
            MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
        }
        // Decode and print locals.
        WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_DecodeLocals_u8_ptr_7ae77(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
            (*(this as *mut Decoder)).pc_,
        );
        if Decoder::failed(this as *const Decoder) {
            // TODO(jkummerow): Better error handling.
            op_shl(
                op_shl_string_ref(
                    op_shl_i8_ptr(out as *mut StringBuilder, c"Failed to decode locals: ".as_ptr()),
                    WasmError::message(Decoder::error(this as *const Decoder)),
                ),
                b'\n' as i8,
            );
            return;
        }
        let mut parts = Decoder::read_u32v_FullValidationTag(
            this as *mut Decoder,
            (*(this as *mut Decoder)).pc_,
            c"LEB32".as_ptr(),
        );
        let entries = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
        let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
        Self::PrintHexBytes(this, out as *mut StringBuilder, *length, (*(this as *mut Decoder)).pc_, 4);
        op_shl_i8_ptr(
            op_shl_u32(op_shl_i8_ptr(out as *mut StringBuilder, c" // ".as_ptr()), *entries),
            c" entries in locals list".as_ptr(),
        );
        (*(this as *mut Decoder)).pc_ = (*(this as *mut Decoder)).pc_.offset(*length as isize);
        MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
        while {
            let v_1 = *entries;
            *entries = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            let mut parts_2 = Decoder::read_u32v_FullValidationTag(
                this as *mut Decoder,
                (*(this as *mut Decoder)).pc_,
                c"LEB32".as_ptr(),
            );
            let count = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_2);
            let count_length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts_2);
            let mut parts_3 = read_value_type_FullValidationTag(
                this as *mut Decoder,
                (*(this as *mut Decoder)).pc_.offset(*count_length as isize),
                WasmEnabledFeatures::All(),
                (*this).base.base.detected_,
            );
            let type_ = __Cr_get_T_610_8d36b::<ValueType, u32>(&raw mut parts_3);
            let type_length = __Cr_get_T_610_04e97::<ValueType, u32>(&raw mut parts_3);
            Populate_ValueType_ptr(type_, (*this).base.base.module_);
            Self::PrintHexBytes(
                this,
                out as *mut StringBuilder,
                (*count_length).wrapping_add(*type_length),
                (*(this as *mut Decoder)).pc_,
                4,
            );
            op_shl_i8_ptr(
                op_shl_i8_ptr(
                    op_shl_u32(op_shl_i8_ptr(out as *mut StringBuilder, c" // ".as_ptr()), *count),
                    if *count != 1 { c" locals".as_ptr() } else { c" local".as_ptr() },
                ),
                c" of type ".as_ptr(),
            );
            NamesProvider::PrintValueType((*this).base.names_, out as *mut StringBuilder, *type_);
            (*(this as *mut Decoder)).pc_ =
                (*(this as *mut Decoder)).pc_.offset((*count_length).wrapping_add(*type_length) as isize);
            MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
        }
        // Main loop.
        while (*(this as *mut Decoder)).pc_ < (*(this as *mut Decoder)).end_ && Decoder::ok(this as *const Decoder) {
            let opcode = FunctionBodyDisassembler::GetOpcode(this as *mut FunctionBodyDisassembler);
            (*this).base.current_opcode_ = opcode; // Some immediates need to know this.
            rt::local!(immediates, StringBuilder);
            StringBuilder::ctor(immediates);
            let _immediates = rt::guard(immediates);
            let opcode_length = FunctionBodyDisassembler::PrintImmediatesAndGetLength(
                this as *mut FunctionBodyDisassembler,
                immediates,
            );
            Self::PrintHexBytes(this, out as *mut StringBuilder, opcode_length, (*(this as *mut Decoder)).pc_, 4);
            if opcode == kExprEnd {
                op_shl_i8_ptr(out as *mut StringBuilder, c" // end".as_ptr());
                if __Cr_vector_LabelInfo_450ce::size(&raw const (*this).base.label_stack_) > 0 {
                    let label =
                        __Cr_vector_LabelInfo_450ce::back(&raw mut (*this).base.label_stack_) as *const LabelInfo;
                    if !(*label).start.is_null() {
                        op_shl_i8_ptr(out as *mut StringBuilder, c" ".as_ptr());
                        StringBuilder::write(out as *mut StringBuilder, (*label).start, (*label).length);
                    }
                    __Cr_vector_LabelInfo_450ce::__Cr_pop_back_a6347(&raw mut (*this).base.label_stack_);
                }
            } else {
                op_shl_i8_ptr(
                    op_shl_i8_ptr(out as *mut StringBuilder, c" // ".as_ptr()),
                    WasmOpcodes::OpcodeName(opcode),
                );
            }
            StringBuilder::write(
                out as *mut StringBuilder,
                StringBuilder::start(immediates),
                StringBuilder::length(immediates),
            );
            if opcode == kExprBlock || opcode == kExprIf || opcode == kExprLoop || opcode == kExprTry {
                __Cr_vector_LabelInfo_450ce::emplace_back_usize_usize_u32(
                    &raw mut (*this).base.label_stack_,
                    MultiLineStringBuilder::line_number(out),
                    StringBuilder::length(out as *const StringBuilder),
                    {
                        let v_2 = (*this).base.label_occurrence_index_;
                        (*this).base.label_occurrence_index_ = v_2.wrapping_add(1);
                        v_2
                    },
                );
            }
            (*(this as *mut Decoder)).pc_ = (*(this as *mut Decoder)).pc_.offset(opcode_length as isize);
            MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
        }
        if (*(this as *mut Decoder)).pc_ != (*(this as *mut Decoder)).end_ {
            // TODO(jkummerow): Better error handling.
            op_shl_i8_ptr(out as *mut StringBuilder, c"Beyond end of code\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn HexdumpConstantExpression(this: *mut Self, out: *mut MultiLineStringBuilder) {
        while (*(this as *mut Decoder)).pc_ < (*(this as *mut Decoder)).end_ && Decoder::ok(this as *const Decoder) {
            let opcode = FunctionBodyDisassembler::GetOpcode(this as *mut FunctionBodyDisassembler);
            (*this).base.current_opcode_ = opcode; // Some immediates need to know this.
            rt::local!(immediates, StringBuilder);
            StringBuilder::ctor(immediates);
            let _immediates = rt::guard(immediates);
            let mut length = FunctionBodyDisassembler::PrintImmediatesAndGetLength(
                this as *mut FunctionBodyDisassembler,
                immediates,
            );
            // Don't print the final "end" separately.
            if (*(this as *mut Decoder)).pc_.offset(length as isize).add(1) == (*(this as *mut Decoder)).end_
                && *(*(this as *mut Decoder)).pc_.offset(length as isize) as i32 == kExprEnd as i32
            {
                length = length.wrapping_add(1);
            }
            Self::PrintHexBytes(this, out as *mut StringBuilder, length, (*(this as *mut Decoder)).pc_, 4);
            op_shl_i8_ptr(op_shl_i8_ptr(out as *mut StringBuilder, c" // ".as_ptr()), WasmOpcodes::OpcodeName(opcode));
            StringBuilder::write(
                out as *mut StringBuilder,
                StringBuilder::start(immediates),
                StringBuilder::length(immediates),
            );
            (*(this as *mut Decoder)).pc_ = (*(this as *mut Decoder)).pc_.offset(length as isize);
            MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
        }
    }

    #[inline]
    pub unsafe fn PrintHexBytes(
        this: *mut Self,
        out: *mut StringBuilder,
        num_bytes: u32,
        start: *const u8,
        fill_to_minimum: u32,
    ) {
        let kCharsPerByte: i32 = 6; // Length of "0xFF, ".
        let max = num_bytes.max(fill_to_minimum).wrapping_mul(kCharsPerByte as u32).wrapping_add(2);
        let mut ptr = StringBuilder::allocate(out, max as usize);
        let v_1 = ptr;
        ptr = v_1.add(1);
        *v_1 = b' ' as i8;
        let v_2 = ptr;
        ptr = v_2.add(1);
        *v_2 = b' ' as i8;
        ptr = PrintHexBytesCore(ptr, num_bytes, start);
        if fill_to_minimum > num_bytes {
            rt::memset(
                ptr as *mut rt::c_void,
                b' ' as i32,
                fill_to_minimum.wrapping_sub(num_bytes).wrapping_mul(kCharsPerByte as u32) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn CollectInstructionStats(this: *mut Self, stats: *mut InstructionStatistics) {
        let locals_length = WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_DecodeLocals_u8_ptr_7ae77(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
            (*(this as *mut Decoder)).pc_,
        );
        if Decoder::failed(this as *const Decoder) {
            return;
        }
        InstructionStatistics::RecordLocals(
            stats,
            WasmDecoder::<Decoder_FullValidationTag, 0>::num_locals(
                this as *const WasmDecoder<Decoder_FullValidationTag, 0>,
            ),
            locals_length,
        );
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        while (*(this as *mut Decoder)).pc_ < (*(this as *mut Decoder)).end_ && Decoder::ok(this as *const Decoder) {
            let opcode = FunctionBodyDisassembler::GetOpcode(this as *mut FunctionBodyDisassembler);
            if opcode == kExprI32Const {
                rt::local!(imm, ImmI32Immediate);
                ImmI32Immediate::ctor_NoValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*(this as *mut Decoder)).pc_.add(1),
                    Decoder::kNoValidation,
                );
                InstructionStatistics::RecordImmediate(stats, opcode, (*imm).value);
            } else if opcode == kExprLocalGet || opcode == kExprGlobalGet {
                rt::local!(imm, IndexImmediate);
                IndexImmediate::ctor_NoValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*(this as *mut Decoder)).pc_.add(1),
                    rt::EMPTY.as_ptr(),
                    Decoder::kNoValidation,
                );
                InstructionStatistics::RecordImmediate(stats, opcode, (*imm).index as i32);
            }
            let length = WasmDecoder::<Decoder_FullValidationTag, 0>::OpcodeLength_WasmDecoder_FullValidationTag_ptr(
                this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
                (*(this as *mut Decoder)).pc_,
            );
            InstructionStatistics::Record(stats, opcode, length);
            (*(this as *mut Decoder)).pc_ = (*(this as *mut Decoder)).pc_.offset(length as isize);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpingModuleDecoder {
    pub base: ModuleDecoderImpl,
    pub unused_detected_features_: WasmDetectedFeatures,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpingModuleDecoder_vtable {
    pub destroy: unsafe fn(*mut DumpingModuleDecoder),
    pub delete: unsafe fn(*mut DumpingModuleDecoder),
    pub onFirstError: unsafe fn(*mut DumpingModuleDecoder),
}

pub static DumpingModuleDecoder_VTABLE: rt::Const<(rt::VTable<DumpingModuleDecoder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DumpingModuleDecoder_vtable {
            destroy: DumpingModuleDecoder::dtor,
            delete: |p0| unsafe {
                DumpingModuleDecoder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: DumpingModuleDecoder::onFirstError,
        },
    },));

impl DumpingModuleDecoder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ModuleDecoderImpl::dtor(this as *mut ModuleDecoderImpl); }

    #[inline]
    pub unsafe fn onFirstError(this: *mut Self) {
        // Pretend we've reached the end of the section, but contrary to the
        // superclass implementation do so without moving {pc_}, so whatever
        // bytes caused the failure can still be dumped correctly.
        (*this).base.base.end_ = (*this).base.base.pc_;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HexDumpModuleDis_vtable {
    pub TypeOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub ImportOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub ImportsDone: unsafe fn(*mut HexDumpModuleDis, *const WasmModule),
    pub TableOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub MemoryOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub TagOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub GlobalOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub StartOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub ElementOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub DataOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub StringOffset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub RecGroupOffset: unsafe fn(*mut HexDumpModuleDis, u32, u32),
    pub Bytes: unsafe fn(*mut HexDumpModuleDis, *const u8, u32),
    pub Description: unsafe fn(*mut HexDumpModuleDis, *const i8),
    pub Description_2: unsafe fn(*mut HexDumpModuleDis, *const i8, usize),
    pub Description_3: unsafe fn(*mut HexDumpModuleDis, u32),
    pub Description_4: unsafe fn(*mut HexDumpModuleDis, usize),
    pub Description_5: unsafe fn(*mut HexDumpModuleDis, u32),
    pub Description_6: unsafe fn(*mut HexDumpModuleDis, u32),
    pub Description_7: unsafe fn(*mut HexDumpModuleDis, *const Signature<ValueType>),
    pub NextLine: unsafe fn(*mut HexDumpModuleDis),
    pub NextLineIfFull: unsafe fn(*mut HexDumpModuleDis),
    pub NextLineIfNonEmpty: unsafe fn(*mut HexDumpModuleDis),
    pub InitializerExpression: unsafe fn(*mut HexDumpModuleDis, *const u8, *const u8, u32),
    pub FunctionBody: unsafe fn(*mut HexDumpModuleDis, *const WasmFunction, *const u8),
    pub FunctionName: unsafe fn(*mut HexDumpModuleDis, u32),
    pub NameSection: unsafe fn(*mut HexDumpModuleDis, *const u8, *const u8, u32),
    pub destroy: unsafe fn(*mut HexDumpModuleDis),
    pub delete: unsafe fn(*mut HexDumpModuleDis),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HexDumpModuleDis {
    pub base: ITracer,
    pub out_: *mut MultiLineStringBuilder,
    pub module_: *const WasmModule,
    pub names_: *mut NamesProvider,
    pub wire_bytes_: ModuleWireBytes,
    pub zone_: Zone,
    pub description_: StringBuilder,
    pub queue_: *const u8,
    pub queue_length_: u32,
    pub line_bytes_: u32,
    pub total_bytes_: usize,
    pub decoder_: DumpingModuleDecoder,
    pub next_type_index_: u32,
    pub next_import_index_: u32,
    pub next_table_index_: u32,
    pub next_global_index_: u32,
    pub next_tag_index_: u32,
    pub next_segment_index_: u32,
    pub next_data_segment_index_: u32,
    pub next_string_index_: u32,
}

impl rt::Destroy for HexDumpModuleDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut HexDumpModuleDis) { HexDumpModuleDis::dtor(this) }
}

pub static HexDumpModuleDis_VTABLE: rt::Const<(rt::VTable<HexDumpModuleDis_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HexDumpModuleDis_vtable {
        TypeOffset: HexDumpModuleDis::TypeOffset,
        ImportOffset: HexDumpModuleDis::ImportOffset,
        ImportsDone: HexDumpModuleDis::ImportsDone,
        TableOffset: HexDumpModuleDis::TableOffset,
        MemoryOffset: HexDumpModuleDis::MemoryOffset,
        TagOffset: HexDumpModuleDis::TagOffset,
        GlobalOffset: HexDumpModuleDis::GlobalOffset,
        StartOffset: HexDumpModuleDis::StartOffset,
        ElementOffset: HexDumpModuleDis::ElementOffset,
        DataOffset: HexDumpModuleDis::DataOffset,
        StringOffset: HexDumpModuleDis::StringOffset,
        RecGroupOffset: HexDumpModuleDis::RecGroupOffset,
        Bytes: HexDumpModuleDis::Bytes,
        Description: HexDumpModuleDis::Description_i8_ptr,
        Description_2: HexDumpModuleDis::Description_i8_ptr_usize,
        Description_3: HexDumpModuleDis::Description,
        Description_4: HexDumpModuleDis::Description_usize,
        Description_5: |p0, p1| unsafe { HexDumpModuleDis::Description_ValueType(p0, rt::same_bytes(p1)) },
        Description_6: |p0, p1| unsafe { HexDumpModuleDis::Description_HeapType(p0, rt::same_bytes(p1)) },
        Description_7: HexDumpModuleDis::Description_FunctionSig_ptr,
        NextLine: HexDumpModuleDis::NextLine,
        NextLineIfFull: HexDumpModuleDis::NextLineIfFull,
        NextLineIfNonEmpty: HexDumpModuleDis::NextLineIfNonEmpty,
        InitializerExpression: |p0, p1, p2, p3| unsafe {
            HexDumpModuleDis::InitializerExpression(p0, p1, p2, rt::same_bytes(p3))
        },
        FunctionBody: HexDumpModuleDis::FunctionBody,
        FunctionName: HexDumpModuleDis::FunctionName,
        NameSection: HexDumpModuleDis::NameSection,
        destroy: HexDumpModuleDis::dtor,
        delete: |p0| unsafe {
            HexDumpModuleDis::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl HexDumpModuleDis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const HexDumpModuleDis_VTABLE.0.0.slots as *const rt::Table;
        DumpingModuleDecoder::dtor(&raw mut (*this).decoder_);
        StringBuilder::dtor(&raw mut (*this).description_);
        Zone::dtor(&raw mut (*this).zone_);
        ITracer::dtor(this as *mut ITracer);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        module: *const WasmModule,
        names: *mut NamesProvider,
        wire_bytes: ModuleWireBytes,
        allocator: *mut AccountingAllocator,
    ) {
        *(this as *mut ITracer) = ITracer::new();
        (*this).base.vptr = &raw const HexDumpModuleDis_VTABLE.0.0.slots as *const rt::Table;
        (*this).out_ = out;
        (*this).module_ = module;
        (*this).names_ = names;
        (*this).wire_bytes_ = wire_bytes;
        Zone::ctor(&raw mut (*this).zone_, allocator, c"disassembler".as_ptr());
        StringBuilder::ctor(&raw mut (*this).description_);
        (*this).queue_ = std::ptr::null::<u8>();
        (*this).queue_length_ = 0;
        (*this).line_bytes_ = 0;
        (*this).total_bytes_ = 0;
        DumpingModuleDecoder::ctor(&raw mut (*this).decoder_, wire_bytes, this);
        (*this).next_type_index_ = 0;
        (*this).next_import_index_ = 0;
        (*this).next_table_index_ = 0;
        (*this).next_global_index_ = 0;
        (*this).next_tag_index_ = 0;
        (*this).next_segment_index_ = 0;
        (*this).next_data_segment_index_ = 0;
        (*this).next_string_index_ = 0;
    }

    /// Public entrypoint.
    #[inline]
    pub unsafe fn PrintModule(this: *mut Self) {
        // If the module failed validation, create fakes to allow us to print
        // what we can.
        let mut fake_module = unique_ptr_WasmModule::new_157();
        let _fake_module = rt::guard(&raw mut fake_module);
        let mut names_provider = unique_ptr_NamesProvider::new_157();
        let _names_provider = rt::guard(&raw mut names_provider);
        let original_names = (*this).names_;
        if (*this).names_.is_null() {
            let p_1 = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
            WasmModule::ctor(p_1);
            unique_ptr_WasmModule::reset_WasmModule_ptr(&raw mut fake_module, p_1);
            let p_2 = rt::operator_new(size_of::<NamesProvider>()) as *mut NamesProvider;
            NamesProvider::ctor(p_2, fake_module.get(), (*this).wire_bytes_.module_bytes());
            unique_ptr_NamesProvider::reset_NamesProvider_ptr(&raw mut names_provider, p_2);
            (*this).names_ = names_provider.get();
        }
        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"[".as_ptr());
        MultiLineStringBuilder::NextLine((*this).out_, 0);
        let kNoVerifyFunctions = false;
        {
            rt::temp!(t_3, Result__shared_ptr_WasmModule);
            ModuleDecoderImpl::DecodeModule(t_3.p(), &raw mut (*this).decoder_.base, kNoVerifyFunctions);
            t_3.live();
        }
        Self::NextLine(this);
        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"]".as_ptr());
        if (*this).total_bytes_ != (*this).wire_bytes_.length() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                cerr.p(),
                                c"WARNING: OUTPUT INCOMPLETE. Disassembled ".as_ptr(),
                            ),
                            (*this).total_bytes_,
                        ),
                        c" out of ".as_ptr(),
                    ),
                    (*this).wire_bytes_.length(),
                ),
                c" bytes.\n".as_ptr(),
            );
        }
        // Reset members that we set to point to locals above.
        (*this).names_ = original_names;
    }

    /// Tracer hooks.
    #[inline]
    pub unsafe fn Bytes(this: *mut Self, start: *const u8, count: u32) {
        if count > Self::kMaxBytesPerLine {
            (*this).queue_ = start;
            (*this).queue_length_ = count;
            (*this).total_bytes_ = (*this).total_bytes_.wrapping_add(count as usize);
            return;
        }
        if (*this).line_bytes_ == 0 && count > 0 {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"  ".as_ptr());
        }
        Self::PrintHexBytes(this, (*this).out_ as *mut StringBuilder, count, start);
        (*this).line_bytes_ = (*this).line_bytes_.wrapping_add(count);
        (*this).total_bytes_ = (*this).total_bytes_.wrapping_add(count as usize);
    }

    #[inline]
    pub unsafe fn Description_i8_ptr(this: *mut Self, desc: *const i8) {
        op_shl_i8_ptr(&raw mut (*this).description_, desc);
    }

    #[inline]
    pub unsafe fn Description_i8_ptr_usize(this: *mut Self, desc: *const i8, length: usize) {
        // Arbitrary strings from the wire bytes go through here. We could pass
        // them through as they are, but it's nice to escape control characters.
        WriteEscaped(&raw mut (*this).description_, desc, length);
    }

    #[inline]
    pub unsafe fn Description(this: *mut Self, number: u32) {
        if StringBuilder::length(&raw const (*this).description_) != 0 {
            op_shl_i8_ptr(&raw mut (*this).description_, c" ".as_ptr());
        }
        op_shl_u32(&raw mut (*this).description_, number);
    }

    #[inline]
    pub unsafe fn Description_usize(this: *mut Self, number: usize) {
        if StringBuilder::length(&raw const (*this).description_) != 0 {
            op_shl_i8_ptr(&raw mut (*this).description_, c" ".as_ptr());
        }
        crate::src::wasm::wasm_disassembler_impl::op_shl(&raw mut (*this).description_, number);
    }

    #[inline]
    pub unsafe fn Description_ValueType(this: *mut Self, type_: ValueType) {
        if StringBuilder::length(&raw const (*this).description_) != 0 {
            op_shl_i8_ptr(&raw mut (*this).description_, c" ".as_ptr());
        }
        NamesProvider::PrintValueType((*this).names_, &raw mut (*this).description_, type_);
    }

    #[inline]
    pub unsafe fn Description_HeapType(this: *mut Self, type_: HeapType) {
        if StringBuilder::length(&raw const (*this).description_) != 0 {
            op_shl_i8_ptr(&raw mut (*this).description_, c" ".as_ptr());
        }
        NamesProvider::PrintHeapType((*this).names_, &raw mut (*this).description_, type_);
    }

    #[inline]
    pub unsafe fn Description_FunctionSig_ptr(this: *mut Self, sig: *const Signature<ValueType>) {
        // ignored
        PrintSignatureOneLine(
            &raw mut (*this).description_,
            sig,
            0,
            (*this).names_,
            false,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn FunctionName(this: *mut Self, func_index: u32) {
        op_shl_i8_ptr(op_shl_u32(&raw mut (*this).description_, func_index), c" ".as_ptr());
        NamesProvider::PrintFunctionName(
            (*this).names_,
            &raw mut (*this).description_,
            func_index,
            NamesProvider::kDevTools,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn NextLineIfFull(this: *mut Self) {
        if !(*this).queue_.is_null() || (*this).line_bytes_ >= Self::kPadBytes {
            Self::NextLine(this);
        }
    }

    #[inline]
    pub unsafe fn NextLineIfNonEmpty(this: *mut Self) {
        if !(*this).queue_.is_null() || (*this).line_bytes_ > 0 {
            Self::NextLine(this);
        }
    }

    #[inline]
    pub unsafe fn NextLine(this: *mut Self) {
        if !(*this).queue_.is_null() {
            // Print queued hex bytes first, unless there have also been unqueued
            // bytes.
            if (*this).line_bytes_ > 0 {
                // Keep the queued bytes together on the next line.
                while (*this).line_bytes_ < Self::kPadBytes {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"      ".as_ptr());
                    (*this).line_bytes_ = (*this).line_bytes_.wrapping_add(1);
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" // ".as_ptr());
                StringBuilder::write(
                    (*this).out_ as *mut StringBuilder,
                    StringBuilder::start(&raw const (*this).description_),
                    StringBuilder::length(&raw const (*this).description_),
                );
                MultiLineStringBuilder::NextLine((*this).out_, Self::pc_offset_u8_ptr(this, (*this).queue_));
            }
            while (*this).queue_length_ > Self::kMaxBytesPerLine {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"  ".as_ptr());
                Self::PrintHexBytes(this, (*this).out_ as *mut StringBuilder, Self::kMaxBytesPerLine, (*this).queue_);
                (*this).queue_length_ = (*this).queue_length_.wrapping_sub(Self::kMaxBytesPerLine);
                (*this).queue_ = (*this).queue_.offset(Self::kMaxBytesPerLine as isize);
                MultiLineStringBuilder::NextLine((*this).out_, Self::pc_offset_u8_ptr(this, (*this).queue_));
            }
            if (*this).queue_length_ > 0 {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"  ".as_ptr());
                Self::PrintHexBytes(this, (*this).out_ as *mut StringBuilder, (*this).queue_length_, (*this).queue_);
            }
            if (*this).line_bytes_ == 0 {
                if (*this).queue_length_ > Self::kPadBytes {
                    MultiLineStringBuilder::NextLine(
                        (*this).out_,
                        Self::pc_offset_u8_ptr(this, (*this).queue_.offset((*this).queue_length_ as isize)),
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"                           // ".as_ptr());
                } else {
                    for _ in (*this).queue_length_..Self::kPadBytes {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"      ".as_ptr());
                    }
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" // ".as_ptr());
                }
                StringBuilder::write(
                    (*this).out_ as *mut StringBuilder,
                    StringBuilder::start(&raw const (*this).description_),
                    StringBuilder::length(&raw const (*this).description_),
                );
            }
            (*this).queue_ = std::ptr::null::<u8>();
        } else {
            // No queued bytes; just write the accumulated description.
            if StringBuilder::length(&raw const (*this).description_) != 0 {
                if (*this).line_bytes_ == 0 {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"  ".as_ptr());
                }
                while (*this).line_bytes_ < Self::kPadBytes {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"      ".as_ptr());
                    (*this).line_bytes_ = (*this).line_bytes_.wrapping_add(1);
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" // ".as_ptr());
                StringBuilder::write(
                    (*this).out_ as *mut StringBuilder,
                    StringBuilder::start(&raw const (*this).description_),
                    StringBuilder::length(&raw const (*this).description_),
                );
            }
        }
        MultiLineStringBuilder::NextLine((*this).out_, Self::pc_offset(this));
        (*this).line_bytes_ = 0;
        StringBuilder::rewind_to_start(&raw mut (*this).description_);
    }

    /// We don't care about offsets, but we can use these hooks to provide
    /// helpful indexing comments in long lists.
    #[inline]
    pub unsafe fn TypeOffset(this: *mut Self, offset: u32) {
        if (*this).module_.is_null() || vector_TypeDefinition::size(&raw const (*(*this).module_).types) > 3 {
            op_shl_i8_ptr(
                op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"type #".as_ptr()), (*this).next_type_index_),
                c" ".as_ptr(),
            );
            NamesProvider::PrintTypeName(
                (*this).names_,
                &raw mut (*this).description_,
                (*this).next_type_index_,
                NamesProvider::kDontPrintIndex,
            );
            (*this).next_type_index_ = (*this).next_type_index_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ImportOffset(this: *mut Self, offset: u32) {
        op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"import #".as_ptr()), {
            let v_1 = (*this).next_import_index_;
            (*this).next_import_index_ = v_1.wrapping_add(1);
            v_1
        });
        Self::NextLine(this);
    }

    #[inline]
    pub unsafe fn ImportsDone(this: *mut Self, module: *const WasmModule) {
        (*this).next_table_index_ = vector_WasmTable::size(&raw const (*module).tables) as u32;
        (*this).next_global_index_ = vector_WasmGlobal::size(&raw const (*module).globals) as u32;
        (*this).next_tag_index_ = vector_WasmTag::size(&raw const (*module).tags) as u32;
    }

    #[inline]
    pub unsafe fn TableOffset(this: *mut Self, offset: u32) {
        if (*this).module_.is_null() || vector_WasmTable::size(&raw const (*(*this).module_).tables) > 3 {
            op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"table #".as_ptr()), {
                let v_1 = (*this).next_table_index_;
                (*this).next_table_index_ = v_1.wrapping_add(1);
                v_1
            });
        }
    }

    #[inline]
    pub unsafe fn MemoryOffset(this: *mut Self, offset: u32) {}

    #[inline]
    pub unsafe fn TagOffset(this: *mut Self, offset: u32) {
        if (*this).module_.is_null() || vector_WasmTag::size(&raw const (*(*this).module_).tags) > 3 {
            op_shl_i8_ptr(
                op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"tag #".as_ptr()), {
                    let v_1 = (*this).next_tag_index_;
                    (*this).next_tag_index_ = v_1.wrapping_add(1);
                    v_1
                }),
                c":".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn GlobalOffset(this: *mut Self, offset: u32) {
        op_shl_i8_ptr(
            op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"global #".as_ptr()), {
                let v_1 = (*this).next_global_index_;
                (*this).next_global_index_ = v_1.wrapping_add(1);
                v_1
            }),
            c":".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn StartOffset(this: *mut Self, offset: u32) {}

    #[inline]
    pub unsafe fn ElementOffset(this: *mut Self, offset: u32) {
        if (*this).module_.is_null() || vector_WasmElemSegment::size(&raw const (*(*this).module_).elem_segments) > 3 {
            op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"segment #".as_ptr()), {
                let v_1 = (*this).next_segment_index_;
                (*this).next_segment_index_ = v_1.wrapping_add(1);
                v_1
            });
            Self::NextLine(this);
        }
    }

    #[inline]
    pub unsafe fn DataOffset(this: *mut Self, offset: u32) {
        if (*this).module_.is_null() || vector_WasmDataSegment::size(&raw const (*(*this).module_).data_segments) > 3 {
            op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"data segment #".as_ptr()), {
                let v_1 = (*this).next_data_segment_index_;
                (*this).next_data_segment_index_ = v_1.wrapping_add(1);
                v_1
            });
            Self::NextLine(this);
        }
    }

    #[inline]
    pub unsafe fn StringOffset(this: *mut Self, offset: u32) {
        if (*this).module_.is_null()
            || vector_WasmStringRefLiteral::size(&raw const (*(*this).module_).stringref_literals) > 3
        {
            op_shl_u32(op_shl_i8_ptr(&raw mut (*this).description_, c"string literal #".as_ptr()), {
                let v_1 = (*this).next_string_index_;
                (*this).next_string_index_ = v_1.wrapping_add(1);
                v_1
            });
            Self::NextLine(this);
        }
    }

    /// We handle recgroups via {Description()} hooks.
    #[inline]
    pub unsafe fn RecGroupOffset(this: *mut Self, offset: u32, group_size: u32) {}

    /// The following two hooks give us an opportunity to call the hex-dumping
    /// function body disassembler for initializers and functions.
    #[inline]
    pub unsafe fn InitializerExpression(this: *mut Self, start: *const u8, end: *const u8, expected_type: ValueType) {
        let mut detected = WasmDetectedFeatures::new();
        let mut sig = rt::room!(FixedSizeSignature_ValueType_1);
        internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut sig, expected_type);
        let offset = Decoder::pc_offset(&raw const (*this).decoder_.base.base);
        let mut module = (*this).module_;
        if module.is_null() {
            module = (*ModuleDecoderImpl::shared_module(&raw const (*this).decoder_.base)).get();
        }
        rt::local!(d, ExtendedFunctionDis);
        ExtendedFunctionDis::ctor(
            d,
            &raw mut (*this).zone_,
            module,
            0,
            &raw mut detected,
            &raw mut sig as *const Signature<ValueType>,
            start,
            end,
            offset,
            (*this).wire_bytes_,
            (*this).names_,
        );
        let _d = rt::guard(d);
        ExtendedFunctionDis::HexdumpConstantExpression(d, (*this).out_);
        (*this).total_bytes_ = (*this).total_bytes_.wrapping_add(rt::ptr_diff(end, start) as usize);
    }

    #[inline]
    pub unsafe fn FunctionBody(this: *mut Self, func: *const WasmFunction, start: *const u8) {
        let end = start.offset((*func).code.length() as isize);
        let mut detected = WasmDetectedFeatures::new();
        let offset = Self::pc_offset(this);
        let mut module = (*this).module_;
        if module.is_null() {
            module = (*ModuleDecoderImpl::shared_module(&raw const (*this).decoder_.base)).get();
        }
        rt::local!(d, ExtendedFunctionDis);
        ExtendedFunctionDis::ctor(
            d,
            &raw mut (*this).zone_,
            module,
            (*func).func_index,
            &raw mut detected,
            (*func).sig,
            start,
            end,
            offset,
            (*this).wire_bytes_,
            (*this).names_,
        );
        let _d = rt::guard(d);
        ExtendedFunctionDis::HexDump(d, (*this).out_, FunctionBodyDisassembler::kSkipHeader);
        (*this).total_bytes_ = (*this).total_bytes_.wrapping_add((*func).code.length() as usize);
    }

    /// We have to do extra work for the name section here, because the regular
    /// decoder mostly just skips over it.
    #[inline]
    pub unsafe fn NameSection(this: *mut Self, start: *const u8, end: *const u8, offset: u32) {
        rt::local!(decoder, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u32(decoder, start, end, offset);
        let _decoder = rt::guard(decoder);
        while Decoder::ok(decoder) && Decoder::more(decoder) {
            let name_type = Decoder::consume_u8_ITracer_ptr(decoder, c"name type: ".as_ptr(), this as *mut ITracer);
            Self::Description_i8_ptr(this, Self::NameTypeName(name_type));
            Self::NextLine(this);
            let payload_length =
                Decoder::consume_u32v_ITracer_ptr(decoder, c"payload length:".as_ptr(), this as *mut ITracer);
            Self::Description(this, payload_length);
            Self::NextLine(this);
            if !Decoder::checkAvailable(decoder, payload_length) {
                break;
            }
            match name_type {
                kModuleCode => {
                    consume_string_ITracer_ptr(
                        decoder,
                        utf8_variant::kLossyUtf8,
                        c"module name".as_ptr(),
                        this as *mut ITracer,
                    );
                }
                kFunctionCode | kTypeCode | kTableCode | kMemoryCode | kGlobalCode | kElementSegmentCode
                | kDataSegmentCode | kTagCode => {
                    Self::DumpNameMap(this, decoder);
                }
                kLocalCode | kLabelCode | kFieldCode => {
                    Self::DumpIndirectNameMap(this, decoder);
                }
                _ => {
                    Self::Bytes(this, Decoder::pc(decoder), payload_length);
                    Self::NextLine(this);
                    Decoder::consume_bytes(decoder, payload_length, c"skip".as_ptr());
                }
            }
        }
    }

    pub const kMaxBytesPerLine: u32 = 8;

    pub const kPadBytes: u32 = 4;

    #[inline]
    pub unsafe fn PrintHexBytes(this: *mut Self, out: *mut StringBuilder, num_bytes: u32, start: *const u8) {
        let ptr = StringBuilder::allocate(out, num_bytes.wrapping_mul(6) as usize);
        PrintHexBytesCore(ptr, num_bytes, start);
    }

    #[inline]
    pub unsafe fn DumpNameMap(this: *mut Self, decoder: *mut Decoder) {
        let count = Decoder::consume_u32v_ITracer_ptr(decoder, c"names count".as_ptr(), this as *mut ITracer);
        Self::Description(this, count);
        Self::NextLine(this);
        for _ in 0..count {
            let index = Decoder::consume_u32v_ITracer_ptr(decoder, c"index".as_ptr(), this as *mut ITracer);
            Self::Description(this, index);
            Self::Description_i8_ptr(this, c" ".as_ptr());
            consume_string_ITracer_ptr(decoder, utf8_variant::kLossyUtf8, c"name".as_ptr(), this as *mut ITracer);
            if !Decoder::ok(decoder) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn DumpIndirectNameMap(this: *mut Self, decoder: *mut Decoder) {
        let outer_count = Decoder::consume_u32v_ITracer_ptr(decoder, c"outer count".as_ptr(), this as *mut ITracer);
        Self::Description(this, outer_count);
        Self::NextLine(this);
        for _ in 0..outer_count {
            let outer_index = Decoder::consume_u32v_ITracer_ptr(decoder, c"outer index".as_ptr(), this as *mut ITracer);
            Self::Description(this, outer_index);
            let inner_count =
                Decoder::consume_u32v_ITracer_ptr(decoder, c" inner count".as_ptr(), this as *mut ITracer);
            Self::Description(this, inner_count);
            Self::NextLine(this);
            for _ in 0..inner_count {
                let inner_index =
                    Decoder::consume_u32v_ITracer_ptr(decoder, c"inner index".as_ptr(), this as *mut ITracer);
                Self::Description(this, inner_index);
                Self::Description_i8_ptr(this, c" ".as_ptr());
                consume_string_ITracer_ptr(decoder, utf8_variant::kLossyUtf8, c"name".as_ptr(), this as *mut ITracer);
                if !Decoder::ok(decoder) {
                    break;
                }
            }
            if !Decoder::ok(decoder) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn NameTypeName(name_type: u8) -> *const i8 {
        match name_type {
            // clang-format off
            kModuleCode => c"module".as_ptr(),
            kFunctionCode => c"function".as_ptr(),
            kTypeCode => c"type".as_ptr(),
            kTableCode => c"table".as_ptr(),
            kMemoryCode => c"memory".as_ptr(),
            kGlobalCode => c"global".as_ptr(),
            kElementSegmentCode => c"element segment".as_ptr(),
            kDataSegmentCode => c"data segment".as_ptr(),
            kTagCode => c"tag".as_ptr(),
            kLocalCode => c"local".as_ptr(),
            kLabelCode => c"label".as_ptr(),
            kFieldCode => c"field".as_ptr(),
            _ => c"unknown".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn pc_offset(this: *mut Self) -> u32 { (*this).total_bytes_ as u32 }

    #[inline]
    pub unsafe fn pc_offset_u8_ptr(this: *mut Self, pc: *const u8) -> u32 {
        rt::ptr_diff(pc, (*this).wire_bytes_.start()) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionStatistics {
    pub bucket_size_: usize,
    pub buckets_: vector_ElementOfImplCorpusType,
    pub total_bytes_: usize,
}

impl rt::Destroy for FunctionStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionStatistics) { FunctionStatistics::dtor(this) }
}

impl FunctionStatistics {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).buckets_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, bucket_size: usize, bucket_count: usize) {
        (*this).bucket_size_ = bucket_size;
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(&raw mut (*this).buckets_, bucket_count);
        (*this).total_bytes_ = 0;
    }

    #[inline]
    pub unsafe fn addFunction(this: *mut Self, size: usize) {
        let mut index: usize = rt::div(size, (*this).bucket_size_);
        index = vector_ElementOfImplCorpusType::size(&raw const (*this).buckets_).wrapping_sub(1).min(index);
        let p_1 = vector_ElementOfImplCorpusType::op_index(&raw mut (*this).buckets_, index);
        *p_1 = (*p_1).wrapping_add(1);
        (*this).total_bytes_ = (*this).total_bytes_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn WriteTo(this: *mut Self, out: *mut ostream) {
        let fct_count = accumulate___wrap_iter_usize_ptr_u64(
            vector_ElementOfImplCorpusType::begin(&raw mut (*this).buckets_),
            vector_ElementOfImplCorpusType::end(&raw mut (*this).buckets_),
            0,
        ) as usize;
        if fct_count == 0 {
            op_shl_char_traits_i8_i8_ptr(out, c"No functions found in module.\n".as_ptr());
            return;
        }
        let max_w: i32 = rt::f64_to_i32(
            log10_usize_0(
                (*this)
                    .bucket_size_
                    .wrapping_mul(vector_ElementOfImplCorpusType::size(&raw const (*this).buckets_))
                    .wrapping_sub(1),
            ) + 1.0,
        );
        op_shl_char_traits_i8_i8_ptr(out, c"Function distribution:\n".as_ptr());
        let mut i: usize = 0;
        while i < vector_ElementOfImplCorpusType::size(&raw const (*this).buckets_) {
            let lower = i.wrapping_mul((*this).bucket_size_);
            let upper = i.wrapping_add(1).wrapping_mul((*this).bucket_size_).wrapping_sub(1);
            let last = i.wrapping_add(1) == vector_ElementOfImplCorpusType::size(&raw const (*this).buckets_);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(op_shl_i8_char_traits_i8(out, setw(max_w)), lower),
                c" - ".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8(
                    ostream::op_shl_usize(op_shl_i8_char_traits_i8(out, setw(max_w)), upper),
                    if last { b'+' as i8 } else { b' ' as i8 },
                ),
                c" bytes: ".as_ptr(),
            );
            let count = *vector_ElementOfImplCorpusType::op_index(&raw mut (*this).buckets_, i);
            ostream::op_shl_usize(op_shl_i8_char_traits_i8(out, setw(6)), count);
            let percent: f64 = 100.0 * count as f64 / fct_count as f64;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_f64(
                    op_shl___iom_t5_ref(
                        op_shl_i8_char_traits_i8(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl_char_traits_i8_i8_ptr(out, c"  (".as_ptr()),
                                Some(fixed),
                            ),
                            setw(4),
                        ),
                        __Cr_setprecision_i32_62ece(1),
                    ),
                    percent,
                ),
                c"%)\n".as_ptr(),
            );
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8(
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(out, c"Total function count: ".as_ptr()), fct_count),
            b'\n' as i8,
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(out, c"Average size per function: ".as_ptr()),
                rt::div((*this).total_bytes_, fct_count),
            ),
            c" bytes\n".as_ptr(),
        );
    }
}

//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConverter {
    pub allocator_: AccountingAllocator,
    pub output_: FormatConverter_Output,
    pub out_: *mut ostream,
    pub status_: FormatConverter_Status,
    pub print_offsets_: bool,
    pub raw_bytes_: vector_JsType,
    pub wire_bytes_: ModuleWireBytes,
    pub module_: shared_ptr<WasmModule, *mut WasmModule>,
    pub offsets_provider_: unique_ptr_OffsetsProvider,
    pub names_provider_: unique_ptr_NamesProvider,
}

impl rt::Destroy for FormatConverter {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormatConverter) { FormatConverter::dtor(this) }
}

impl FormatConverter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_NamesProvider::__Cr_dtor_bf69e(&raw mut (*this).names_provider_);
        unique_ptr_OffsetsProvider::__Cr_dtor_d0fb4(&raw mut (*this).offsets_provider_);
        shared_ptr::<WasmModule, *mut WasmModule>::dtor(&raw mut (*this).module_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).raw_bytes_);
        FormatConverter_Output::dtor(&raw mut (*this).output_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
    }
}

pub type FormatConverter_Status = u32;
impl FormatConverter {
    pub const kNotReady: FormatConverter_Status = 0;
    pub const kIoInitialized: FormatConverter_Status = 1;
    pub const kModuleReady: FormatConverter_Status = 2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, input: *const i8, output: *const i8, print_offsets: bool) {
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        FormatConverter_Output::ctor(&raw mut (*this).output_, output);
        (*this).out_ = FormatConverter_Output::get(&raw mut (*this).output_);
        (*this).status_ = Self::kNotReady;
        (*this).print_offsets_ = print_offsets;
        (*this).raw_bytes_ = vector_JsType::new();
        (*this).wire_bytes_ = ModuleWireBytes::new(base_Vector_d161b::<u8>::new());
        (*this).module_ = shared_ptr::<WasmModule, *mut WasmModule>::__Cr_new_2f63b();
        (*this).offsets_provider_ = unique_ptr_OffsetsProvider::new_157();
        (*this).names_provider_ = unique_ptr_NamesProvider::new_157();
        if !FormatConverter_Output::ok(&raw mut (*this).output_) {
            return;
        }
        if {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), input, rt::zeroed!(allocator<i8>));
            !Self::LoadFile(this, t_1.live())
        } {
            return;
        }
        (*this).wire_bytes_ = ModuleWireBytes::new(Self::raw_bytes(this));
        (*this).status_ = Self::kIoInitialized;
        unique_ptr_OffsetsProvider::op_assign_unique_ptr_OffsetsProvider_ref(
            &raw mut (*this).offsets_provider_,
            &mut rt::scoped(AllocateOffsetsProvider()).0,
        );
        rt::local!(result, Result__shared_ptr_WasmModule);
        DecodeWasmModuleForDisassembler(result, Self::raw_bytes(this), (*this).offsets_provider_.get() as *mut ITracer);
        let _result = rt::guard(result);
        if Result__shared_ptr_WasmModule::failed(result) {
            let error = Result__shared_ptr_WasmModule::error_const(result);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Decoding error: ".as_ptr()),
                            WasmError::message(error),
                        ),
                        c" at offset ".as_ptr(),
                    ),
                    WasmError::offset(error),
                ),
                c"\n".as_ptr(),
            );
            return;
        }
        (*this).status_ = Self::kModuleReady;
        shared_ptr::<WasmModule, *mut WasmModule>::__Cr_op_assign_T_ad9e7(
            &raw mut (*this).module_,
            *Result__shared_ptr_WasmModule::value_const(result),
        );
        unique_ptr_NamesProvider::op_assign_unique_ptr_NamesProvider_ref(
            &raw mut (*this).names_provider_,
            &mut rt::scoped(make_unique_NamesProvider_0((*this).module_.get(), Self::raw_bytes(this))).0,
        );
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> FormatConverter_Status { (*this).status_ }

    #[inline]
    pub unsafe fn ListFunctions(this: *mut Self) {
        let m = Self::module(this);
        let num_functions = vector_WasmFunction::size(&raw const (*m).functions) as u32;
        let small_function_percentage =
            __atomic_base_ForceState_0::to_u32(&raw const (*(*this).module_.op_arrow()).num_small_functions.base.base)
                as f64
                * 100.0
                / (*(*this).module_.op_arrow()).num_declared_functions as f64;
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f64(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr((*this).out_, c"There are ".as_ptr()),
                                        num_functions,
                                    ),
                                    c" functions (".as_ptr(),
                                ),
                                (*m).num_imported_functions,
                            ),
                            c" imported, ".as_ptr(),
                        ),
                        (*m).num_declared_functions,
                    ),
                    c" locally defined; ".as_ptr(),
                ),
                small_function_percentage,
            ),
            c"% of them \"small\"); the following have names:\n".as_ptr(),
        );
        for i in 0..num_functions {
            rt::local!(sb, StringBuilder);
            StringBuilder::ctor(sb);
            let _sb = rt::guard(sb);
            NamesProvider::PrintFunctionName(
                Self::names(this),
                sb,
                i,
                NamesProvider::kWasmInternal,
                NamesProvider::kDontPrintIndex,
            );
            if StringBuilder::length(sb) == 0 {
                continue;
            }
            rt::local!(name, string);
            string::ctor_i8_ptr(name, StringBuilder::start(sb), StringBuilder::length(sb), rt::zeroed!(allocator<i8>));
            let _name = rt::guard(name);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32((*this).out_, i), c" ".as_ptr()),
                    name,
                ),
                c"\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn sig_uses_vector_comparison(left: pair<u32, u32>, right: pair<u32, u32>) -> bool {
        left.second > right.second
    }

    pub unsafe fn sig_uses_vector_comparison_plain(p0: usize, p1: usize) -> bool {
        Self::sig_uses_vector_comparison(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn SortAndPrintSigUses(
        this: *mut Self,
        uses: *mut map_u32_u32,
        module: *const WasmModule,
        kind: *const i8,
    ) {
        rt::local!(sig_uses_vector, vector_pair_u32_u32);
        vector_pair_u32_u32::ctor_4c32(
            sig_uses_vector,
            map_u32_u32::begin::<__tree_node___value_type_u32_u32_void_ptr>(uses),
            map_u32_u32::end::<__tree_node___value_type_u32_u32_void_ptr>(uses),
        );
        let _sig_uses_vector = rt::guard(sig_uses_vector);
        sort___wrap_iter_pair_u32_u32_ptr_fn(
            vector_pair_u32_u32::begin(sig_uses_vector),
            vector_pair_u32_u32::end(sig_uses_vector),
            Some(Self::sig_uses_vector_comparison_plain),
        );
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize((*this).out_, vector_pair_u32_u32::size(sig_uses_vector)),
                    c" different signatures get used by ".as_ptr(),
                ),
                kind,
            ),
            Some(endl_i8_char_traits_i8),
        );
        for sig_use in
            rt::values(vector_pair_u32_u32::begin(sig_uses_vector).__i_, vector_pair_u32_u32::end(sig_uses_vector).__i_)
        {
            let sig_index = sig_use.first;
            let use_count = sig_use.second;
            let sig = WasmModule::signature(module, ModuleTypeIndex { base: TypeIndex { index: sig_index } });
            ostream::__Cr_op_shl_fn_54236(
                crate::src::wasm::wasm_opcodes::op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32((*this).out_, use_count), c" ".as_ptr()),
                            kind,
                        ),
                        c" use the signature ".as_ptr(),
                    ),
                    sig,
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
    }

    #[inline]
    pub unsafe fn ListSignatures(this: *mut Self) {
        let m = Self::module(this);
        let num_functions = vector_WasmFunction::size(&raw const (*m).functions) as u32;
        rt::local!(sig_uses, map_u32_u32);
        map_u32_u32::ctor(sig_uses);
        let _sig_uses = rt::guard(sig_uses);
        rt::local!(export_sig_uses, map_u32_u32);
        map_u32_u32::ctor(export_sig_uses);
        let _export_sig_uses = rt::guard(export_sig_uses);
        for i in 0..num_functions {
            let f = vector_WasmFunction::op_index_const(&raw const (*m).functions, i as usize);
            let p_1 = map_u32_u32::__Cr_op_index_u32_ref_69cb0(sig_uses, &raw const (*f).sig_index.base.index);
            *p_1 = (*p_1).wrapping_add(1);
            if (*f).exported {
                let p_2 =
                    map_u32_u32::__Cr_op_index_u32_ref_69cb0(export_sig_uses, &raw const (*f).sig_index.base.index);
                *p_2 = (*p_2).wrapping_add(1);
            }
        }
        {
            rt::temp!(t_3, map_u32_u32);
            map_u32_u32::ctor_map_u32_u32_ref(t_3.p(), sig_uses);
            Self::SortAndPrintSigUses(this, t_3.live(), m, c"functions".as_ptr());
        }
        ostream::__Cr_op_shl_fn_54236((*this).out_, Some(endl_i8_char_traits_i8));
        {
            rt::temp!(t_4, map_u32_u32);
            map_u32_u32::ctor_map_u32_u32_ref(t_4.p(), export_sig_uses);
            Self::SortAndPrintSigUses(this, t_4.live(), m, c"exported functions".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn SectionStats(this: *mut Self) {
        rt::local!(decoder, Decoder);
        Decoder::ctor(decoder, Self::raw_bytes(this), 0);
        let _decoder = rt::guard(decoder);
        Decoder::consume_bytes(decoder, Self::kModuleHeaderSize as u32, c"module header".as_ptr());
        let module_size = Self::raw_bytes(this).size() as u32;
        let digits = GetNumDigits(module_size);
        let kMinNameLength: usize = 8;
        // 18 = kMinNameLength + strlen(" section: ").
        op_shl_char_traits_i8_i8_ptr(
            ostream::__Cr_op_shl_fn_912af(op_shl_i8_char_traits_i8((*this).out_, setw(18)), Some(left)),
            c"Module size: ".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                ostream::__Cr_op_shl_fn_912af(op_shl_i8_char_traits_i8((*this).out_, setw(digits)), Some(right)),
                module_size,
            ),
            c" bytes\n".as_ptr(),
        );
        let mut it = WasmSectionIterator::new(decoder, *ITracer_NoTrace.p());
        while WasmSectionIterator::more(&raw const it) {
            let name = SectionName(WasmSectionIterator::section_code(&raw const it));
            let mut name_len: usize = rt::strlen(name);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    (*this).out_,
                    SectionName(WasmSectionIterator::section_code(&raw const it)),
                ),
                c" section: ".as_ptr(),
            );
            while name_len < kMinNameLength {
                op_shl_char_traits_i8_i8_ptr((*this).out_, c" ".as_ptr());
                name_len = name_len.wrapping_add(1);
            }
            let length = WasmSectionIterator::section_length(&raw const it);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_i8_char_traits_i8((*this).out_, setw(if name_len > kMinNameLength { 0 } else { digits })),
                    length,
                ),
                c" bytes / ".as_ptr(),
            );
            ostream::op_shl_f64(
                op_shl_i8_char_traits_i8(
                    op_shl___iom_t5_ref(
                        ostream::__Cr_op_shl_fn_912af((*this).out_, Some(fixed)),
                        __Cr_setprecision_i32_62ece(1),
                    ),
                    setw(4),
                ),
                100.0 * length as f64 / module_size as f64,
            );
            op_shl_char_traits_i8_i8_ptr((*this).out_, c"% of total\n".as_ptr());
            WasmSectionIterator::advance(&raw mut it, true);
        }
    }

    #[inline]
    pub unsafe fn Strip(this: *mut Self) {
        rt::local!(decoder, Decoder);
        Decoder::ctor(decoder, Self::raw_bytes(this), 0);
        let _decoder = rt::guard(decoder);
        ostream::write((*this).out_, Decoder::pc(decoder) as *const i8, Self::kModuleHeaderSize as isize);
        Decoder::consume_bytes(decoder, Self::kModuleHeaderSize as u32, c"skip".as_ptr());
        let mut it = WasmSectionIterator::new(decoder, *ITracer_NoTrace.p());
        while WasmSectionIterator::more(&raw const it) {
            'next: {
                if WasmSectionIterator::section_code(&raw const it) == kNameSectionCode {
                    break 'next;
                }
                ostream::write(
                    (*this).out_,
                    WasmSectionIterator::section_start(&raw const it) as *const i8,
                    WasmSectionIterator::section_length(&raw const it) as isize,
                );
            }
            WasmSectionIterator::advance(&raw mut it, true);
        }
    }

    #[inline]
    pub unsafe fn InstructionStats(this: *mut Self) {
        rt::local!(zone, Zone);
        Zone::ctor(zone, &raw mut (*this).allocator_, c"disassembler".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(stats, InstructionStatistics);
        InstructionStatistics::ctor(stats);
        let _stats = rt::guard(stats);
        let mut i = (*Self::module(this)).num_imported_functions;
        while (i as usize) < vector_WasmFunction::size(&raw const (*Self::module(this)).functions) {
            {
                let func = vector_WasmFunction::op_index_const(&raw const (*Self::module(this)).functions, i as usize);
                let mut detected = WasmDetectedFeatures::new();
                let code = (*this).wire_bytes_.GetFunctionBytes(func);
                rt::local!(d, ExtendedFunctionDis);
                ExtendedFunctionDis::ctor(
                    d,
                    zone,
                    Self::module(this),
                    i,
                    &raw mut detected,
                    (*func).sig,
                    code.begin(),
                    code.end(),
                    (*func).code.offset(),
                    (*this).wire_bytes_,
                    Self::names(this),
                );
                let _d = rt::guard(d);
                ExtendedFunctionDis::CollectInstructionStats(d, stats);
                InstructionStatistics::RecordCodeSize(stats, code.size());
            }
            i = i.wrapping_add(1);
        }
        InstructionStatistics::WriteTo(stats, (*this).out_);
    }

    #[inline]
    pub unsafe fn FunctionStats(this: *mut Self, bucket_size: usize, bucket_count: usize) {
        rt::local!(stats, FunctionStatistics);
        FunctionStatistics::ctor(stats, bucket_size, bucket_count);
        let _stats = rt::guard(stats);
        let mut i = (*Self::module(this)).num_imported_functions;
        while (i as usize) < vector_WasmFunction::size(&raw const (*Self::module(this)).functions) {
            let func = vector_WasmFunction::op_index_const(&raw const (*Self::module(this)).functions, i as usize);
            FunctionStatistics::addFunction(stats, (*this).wire_bytes_.GetFunctionBytes(func).size());
            i = i.wrapping_add(1);
        }
        FunctionStatistics::WriteTo(stats, (*this).out_);
    }

    #[inline]
    pub unsafe fn TypeStats(this: *mut Self) {
        let Count = FormatConverter_TypeStats_Lambda { _empty: 0 };
        let num_types = vector_TypeDefinition::size(&raw const (*Self::module(this)).types) as u32;
        let mut num_structs: u32 = 0;
        let mut num_arrays: u32 = 0;
        let mut num_funcs: u32 = 0;
        let mut num_conts: u32 = 0;
        let mut num_has_descriptor: u32 = 0;
        let mut num_is_descriptor: u32 = 0;
        let mut num_with_super: u32 = 0;
        let mut num_final: u32 = 0;
        let mut num_shared: u32 = 0;
        let mut field_counts = vector_BigO::new();
        let _field_counts = rt::guard(&raw mut field_counts);
        let mut params = vector_BigO::new();
        let _params = rt::guard(&raw mut params);
        let mut results = vector_BigO::new();
        let _results = rt::guard(&raw mut results);
        let mut depths = vector_BigO::new();
        let _depths = rt::guard(&raw mut depths);
        let range_1 = &raw const (*Self::module(this)).types;
        for type_ in
            rt::each(vector_TypeDefinition::begin_const(range_1).__i_, vector_TypeDefinition::end_const(range_1).__i_)
        {
            if (*type_).supertype.base.valid() {
                num_with_super = num_with_super.wrapping_add(1);
            }
            if TypeDefinition::has_descriptor(type_) {
                num_has_descriptor = num_has_descriptor.wrapping_add(1);
            }
            if TypeDefinition::is_descriptor(type_) {
                num_is_descriptor = num_is_descriptor.wrapping_add(1);
            }
            if (*type_).is_final {
                num_final = num_final.wrapping_add(1);
            }
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                num_shared = num_shared.wrapping_add(1);
            }
            FormatConverter_TypeStats_Lambda::call(&raw const Count, (*type_).subtyping_depth as u32, &raw mut depths);
            match (*type_).kind {
                TypeDefinition::kFunction => {
                    num_funcs = num_funcs.wrapping_add(1);
                    FormatConverter_TypeStats_Lambda::call(
                        &raw const Count,
                        Signature::<ValueType>::parameter_count((*type_).function_sig) as u32,
                        &raw mut params,
                    );
                    FormatConverter_TypeStats_Lambda::call(
                        &raw const Count,
                        Signature::<ValueType>::return_count((*type_).function_sig) as u32,
                        &raw mut results,
                    );
                }
                TypeDefinition::kStruct => {
                    num_structs = num_structs.wrapping_add(1);
                    FormatConverter_TypeStats_Lambda::call(
                        &raw const Count,
                        StructTypeBase::field_count(*(*type_).struct_type() as *const StructTypeBase),
                        &raw mut field_counts,
                    );
                }
                TypeDefinition::kArray => {
                    num_arrays = num_arrays.wrapping_add(1);
                }
                TypeDefinition::kCont => {
                    num_conts = num_conts.wrapping_add(1);
                }
                _ => {}
            }
        }
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32((*this).out_, num_types), c" types\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32((*this).out_, num_final), c" types are final\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32((*this).out_, num_shared), c" types are shared\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32((*this).out_, num_has_descriptor),
            c" types have a descriptor\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32((*this).out_, num_is_descriptor),
            c" types are descriptors\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c"\n".as_ptr()), num_with_super),
            c" types have a supertype:\n".as_ptr(),
        );
        let mut i: usize = 1;
        while i < vector_BigO::size(&raw const depths) {
            'next: {
                let count = *vector_BigO::op_index(&raw mut depths, i);
                if count == 0 {
                    break 'next;
                }
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c" - ".as_ptr()), count),
                            c" types have subtyping depth ".as_ptr(),
                        ),
                        i,
                    ),
                    c"\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c"\n".as_ptr()), num_arrays),
            c" array types\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c"\n".as_ptr()), num_conts),
            c" continuation types\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c"\n".as_ptr()), num_structs),
            c" struct types, field count distribution:\n".as_ptr(),
        );
        let mut i: usize = 0;
        while i < vector_BigO::size(&raw const field_counts) {
            'next: {
                let count = *vector_BigO::op_index(&raw mut field_counts, i);
                if count == 0 {
                    break 'next;
                }
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c" - ".as_ptr()), count),
                            c" structs have ".as_ptr(),
                        ),
                        i,
                    ),
                    c" fields\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c"\n".as_ptr()), num_funcs),
            c" function types, signature distribution:\n".as_ptr(),
        );
        let mut i: usize = 0;
        while i < vector_BigO::size(&raw const params) {
            'next: {
                let count = *vector_BigO::op_index(&raw mut params, i);
                if count == 0 {
                    break 'next;
                }
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c" - ".as_ptr()), count),
                            c" functions have ".as_ptr(),
                        ),
                        i,
                    ),
                    c" parameters\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr((*this).out_, c"\n".as_ptr());
        let mut i: usize = 0;
        while i < vector_BigO::size(&raw const results) {
            'next: {
                let count = *vector_BigO::op_index(&raw mut results, i);
                if count == 0 {
                    break 'next;
                }
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).out_, c" - ".as_ptr()), count),
                            c" functions have ".as_ptr(),
                        ),
                        i,
                    ),
                    c" results\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConverter_TypeStats_Lambda {
    pub _empty: u8,
}

impl FormatConverter_TypeStats_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u32, list: *mut vector_BigO) {
        if vector_BigO::size(list) <= value as usize {
            vector_BigO::resize_T(list, value.wrapping_add(1) as usize, &0);
        }
        let p_1 = vector_BigO::op_index(list, value as usize);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl FormatConverter {
    #[inline]
    pub unsafe fn DisassembleFunction(this: *mut Self, func_index: u32, mode: OutputMode) {
        rt::local!(sb, MultiLineStringBuilder);
        MultiLineStringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        if func_index as usize >= vector_WasmFunction::size(&raw const (*Self::module(this)).functions) {
            op_shl_i8_ptr(sb as *mut StringBuilder, c"Invalid function index!\n".as_ptr());
            return;
        }
        if func_index < (*Self::module(this)).num_imported_functions {
            op_shl_i8_ptr(sb as *mut StringBuilder, c"Can't disassemble imported functions!\n".as_ptr());
            return;
        }
        let func = vector_WasmFunction::op_index_const(&raw const (*Self::module(this)).functions, func_index as usize);
        rt::local!(zone, Zone);
        Zone::ctor(zone, &raw mut (*this).allocator_, c"disassembler".as_ptr());
        let _zone = rt::guard(zone);
        let mut detected = WasmDetectedFeatures::new();
        let code = (*this).wire_bytes_.GetFunctionBytes(func);
        rt::local!(d, ExtendedFunctionDis);
        ExtendedFunctionDis::ctor(
            d,
            zone,
            Self::module(this),
            func_index,
            &raw mut detected,
            (*func).sig,
            code.begin(),
            code.end(),
            (*func).code.offset(),
            (*this).wire_bytes_,
            Self::names(this),
        );
        let _d = rt::guard(d);
        MultiLineStringBuilder::set_current_line_bytecode_offset(sb, (*func).code.offset());
        if mode == output_mode::kWat {
            FunctionBodyDisassembler::DecodeAsWat(
                d as *mut FunctionBodyDisassembler,
                sb,
                Indentation::new(0, 1),
                FunctionBodyDisassembler::kPrintHeader,
                std::ptr::null_mut::<u32>(),
            );
        } else if mode == output_mode::kHexDump {
            ExtendedFunctionDis::HexDump(d, sb, FunctionBodyDisassembler::kPrintHeader);
        }
        // Print any types that were used by the function.
        MultiLineStringBuilder::NextLine(sb, 0);
        // If we ever want to support disassembling more than one function, we
        // should find a way to reuse the {offsets_provider_} (which is currently
        // consumed and released by the {ModuleDisassembler}).
        rt::local!(md, ModuleDisassembler);
        ModuleDisassembler::ctor(
            md,
            sb,
            Self::module(this),
            Self::names(this),
            (*this).wire_bytes_,
            &raw mut (*this).allocator_,
            unique_ptr_OffsetsProvider::new(&raw mut (*this).offsets_provider_),
            std::ptr::null_mut::<vector_i32>(),
        );
        let _md = rt::guard(md);
        let range_1 = FunctionBodyDisassembler::used_types(d as *mut FunctionBodyDisassembler);
        let mut begin_1 = set_u32::__Cr_begin_23251::<__Cr___tree_node_51565<u32, u32>>(range_1);
        let end_1 = set_u32::__Cr_end_f4c17::<__Cr___tree_node_51565<u32, u32>>(range_1);
        while __Cr_op_ne_T_T_76893::<u32, __Cr___tree_node_51565<u32, u32>>(begin_1, end_1) {
            let type_index = *__tree_const_iterator_u32_9018::__Cr_op_deref_const_d92db(&raw const begin_1);
            ModuleDisassembler::PrintTypeDefinition(
                md,
                type_index,
                Indentation::new(0, 1),
                NamesProvider::kIndexAsComment,
            );
            __tree_const_iterator_u32_9018::op_inc(&raw mut begin_1);
        }
        MultiLineStringBuilder::WriteTo(sb, (*this).out_, (*this).print_offsets_, std::ptr::null_mut::<vector_BigO>());
    }

    #[inline]
    pub unsafe fn WatForModule(this: *mut Self) {
        rt::local!(sb, MultiLineStringBuilder);
        MultiLineStringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        rt::local!(md, ModuleDisassembler);
        ModuleDisassembler::ctor(
            md,
            sb,
            Self::module(this),
            Self::names(this),
            (*this).wire_bytes_,
            &raw mut (*this).allocator_,
            unique_ptr_OffsetsProvider::new(&raw mut (*this).offsets_provider_),
            std::ptr::null_mut::<vector_i32>(),
        );
        let _md = rt::guard(md);
        // 100 GB is an approximation of "unlimited".
        let max_mb: usize = 100_000;
        ModuleDisassembler::PrintModule(md, Indentation::new(0, 2), max_mb);
        MultiLineStringBuilder::WriteTo(sb, (*this).out_, (*this).print_offsets_, std::ptr::null_mut::<vector_BigO>());
    }

    #[inline]
    pub unsafe fn HexdumpForModule(this: *mut Self) {
        rt::local!(sb, MultiLineStringBuilder);
        MultiLineStringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        rt::local!(md, HexDumpModuleDis);
        HexDumpModuleDis::ctor(
            md,
            sb,
            Self::module(this),
            Self::names(this),
            (*this).wire_bytes_,
            &raw mut (*this).allocator_,
        );
        let _md = rt::guard(md);
        HexDumpModuleDis::PrintModule(md);
        MultiLineStringBuilder::WriteTo(sb, (*this).out_, (*this).print_offsets_, std::ptr::null_mut::<vector_BigO>());
    }

    #[inline]
    pub unsafe fn Mjsunit(this: *mut Self) {
        rt::local!(sb, MultiLineStringBuilder);
        MultiLineStringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        rt::local!(md, MjsunitModuleDis);
        MjsunitModuleDis::ctor(
            md,
            sb,
            Self::module(this),
            Self::names(this),
            (*this).wire_bytes_,
            &raw mut (*this).allocator_,
            false,
        );
        let _md = rt::guard(md);
        MjsunitModuleDis::PrintModule(md, basic_string_view::<i8, char_traits_i8>::new(), true);
        // Printing offsets into mjsunit test cases is not (yet?) supported:
        // the MultiLineStringBuilder doesn't know how to emit them in a
        // JS-compatible way, so the MjsunitModuleDis doesn't even collect them.
        let offsets = false;
        MultiLineStringBuilder::WriteTo(sb, (*this).out_, offsets, std::ptr::null_mut::<vector_BigO>());
    }

    pub const kModuleHeaderSize: i32 = 8;
}

pub type FormatConverter_ParseLiteralResult = i32;
pub mod format_converter_parse_literal_result {
    pub const kSuccess: i32 = 0;
    pub const kTryNext: i32 = 1;
    pub const kEOF: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConverter_Output {
    pub filestream_: __Cr_optional_695cf<ofstream, __optional_move_base_ofstream_0>,
    pub mode_: FormatConverter_Output_Mode,
}

impl FormatConverter_Output {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut filename: *const i8) {
        __Cr_optional_695cf::<ofstream, __optional_move_base_ofstream_0>::ctor(&raw mut (*this).filestream_);
        if strcmp(filename, c"-".as_ptr()) == 0 {
            (*this).mode_ = Self::kStdout;
        } else {
            (*this).mode_ = Self::kFile;
            __Cr_optional_695cf::<ofstream, __optional_move_base_ofstream_0>::emplace_i8_ptr_ref_u32_0(
                &raw mut (*this).filestream_,
                &raw mut filename,
                &mut (ios_base::out | ios_base::binary),
            );
            if !ofstream::is_open(
                __Cr_optional_695cf::<ofstream, __optional_move_base_ofstream_0>::__Cr_op_arrow_f3827(
                    &raw mut (*this).filestream_,
                ),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Failed to open ".as_ptr()),
                        filename,
                    ),
                    c" for writing!\n".as_ptr(),
                );
                (*this).mode_ = Self::kError;
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).mode_ == Self::kFile {
            ofstream::close(__Cr_optional_695cf::<ofstream, __optional_move_base_ofstream_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).filestream_,
            ));
        }
        __Cr_optional_695cf::<ofstream, __optional_move_base_ofstream_0>::__Cr_dtor_40c7b(&raw mut (*this).filestream_);
    }

    #[inline]
    pub unsafe fn ok(this: *mut Self) -> bool { (*this).mode_ != Self::kError }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut ostream {
        if (*this).mode_ == Self::kFile {
            __Cr_optional_695cf::<ofstream, __optional_move_base_ofstream_0>::__Cr_value_cbd4b(
                &raw mut (*this).filestream_,
            ) as *mut ostream
        } else {
            cout.p()
        }
    }
}

pub type FormatConverter_Output_Mode = u32;
impl FormatConverter_Output {
    pub const kFile: FormatConverter_Output_Mode = 0;
    pub const kStdout: FormatConverter_Output_Mode = 1;
    pub const kError: FormatConverter_Output_Mode = 2;
}

impl FormatConverter {
    #[inline]
    pub unsafe fn LoadFile(this: *mut Self, path: *mut string) -> bool {
        if op_eq_i8_char_traits_i8_allocator_i8(path, c"-".as_ptr()) {
            return Self::LoadFileFromStream(this, cin.p());
        }
        rt::local!(input, ifstream);
        ifstream::ctor_string_ref(input, path, ios_base::binary);
        let _input = rt::guard(input);
        if !ifstream::is_open(input) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Failed to open ".as_ptr()),
                    path,
                ),
                c"!\n".as_ptr(),
            );
            return false;
        }
        Self::LoadFileFromStream(this, input as *mut istream)
    }

    #[inline]
    pub unsafe fn LoadFileFromStream(this: *mut Self, input: *mut istream) -> bool {
        let c0 = istream::get(input);
        let c1 = istream::get(input);
        let c2 = istream::get(input);
        let c3 = istream::peek(input);
        istream::putback(input, c2 as i8);
        istream::putback(input, c1 as i8);
        istream::putback(input, c0 as i8);
        if c0 == 0 && c1 == b'a' as i32 && c2 == b's' as i32 && c3 == b'm' as i32 {
            // Wasm binary module.
            {
                rt::temp!(t_1, vector_JsType);
                vector_JsType::ctor_istreambuf_iterator_i8_0(
                    t_1.p(),
                    istreambuf_iterator_i8::new_istream_ref(input),
                    istreambuf_iterator_i8::new(),
                );
                vector_JsType::__Cr_op_assign_T_3184f(&raw mut (*this).raw_bytes_, t_1.live());
            }
            return true;
        }
        loop {
            let result = Self::TryParseLiteral(this, input, &raw mut (*this).raw_bytes_);
            if result == format_converter_parse_literal_result::kSuccess {
                return true;
            }
            if result == format_converter_parse_literal_result::kEOF {
                break;
            }
            vector_JsType::__Cr_clear_b473f(&raw mut (*this).raw_bytes_);
        }
        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"That's not a Wasm module!\n".as_ptr());
        false
    }

    #[inline]
    pub unsafe fn IsWhitespace(this: *mut Self, c: i32) -> bool {
        c == b' ' as i32 || c == 9 || c == b'\n' as i32 || c == 13 || c == 11
    }

    /// Attempts to read a module in "array literal" syntax:
    /// - Bytes must be separated by ',', may be specified in decimal or hex.
    /// - The whole module must be enclosed in '[]', anything outside these
    ///   braces is ignored.
    /// - Whitespace, line comments, and block comments are ignored.
    /// So in particular, this can consume what --full-hexdump produces.
    #[inline]
    pub unsafe fn TryParseLiteral(
        this: *mut Self,
        input: *mut istream,
        output_bytes: *mut vector_JsType,
    ) -> FormatConverter_ParseLiteralResult {
        let mut c = istream::get(input);
        // Skip anything before the first opening '['.
        while c != b'[' as i32 && c != -1 {
            c = istream::get(input);
        }
        let mut state = kBeforeValue;
        let mut value: i32 = 0;
        loop {
            c = istream::get(input);
            // Skip whitespace, except inside values.
            if (state as i32) < kDecimal as i32 {
                while Self::IsWhitespace(this, c) {
                    c = istream::get(input);
                }
            }
            // End of file before ']' is unexpected = invalid.
            if c == -1 {
                return format_converter_parse_literal_result::kEOF;
            }
            // Skip comments.
            if c == b'/' as i32 && istream::peek(input) == b'/' as i32 {
                // Line comment. Skip until '\n'.
                loop {
                    c = istream::get(input);
                    if !(c != b'\n' as i32 && c != -1) {
                        break;
                    }
                }
                continue;
            }
            if c == b'/' as i32 && istream::peek(input) == b'*' as i32 {
                // Block comment. Skip until "*/".
                istream::get(input); // Consume '*' of opening "/*".
                loop {
                    c = istream::get(input);
                    if c == b'*' as i32 && istream::peek(input) == b'/' as i32 {
                        istream::get(input); // Consume '/'.
                        break;
                    }
                    if c == -1 {
                        break;
                    }
                }
                continue;
            }
            if state == kBeforeValue {
                if c == b'0' as i32 && (istream::peek(input) == b'x' as i32 || istream::peek(input) == b'X' as i32) {
                    istream::get(input); // Consume the 'x'.
                    state = kHex;
                    continue;
                }
                if c >= b'0' as i32 && c <= b'9' as i32 {
                    state = kDecimal;
                    // Fall through to handling kDecimal below.
                } else if c == b']' as i32 {
                    return if vector_JsType::size(output_bytes) > 8 {
                        format_converter_parse_literal_result::kSuccess
                    } else {
                        format_converter_parse_literal_result::kTryNext
                    };
                } else {
                    return if c == -1 {
                        format_converter_parse_literal_result::kEOF
                    } else {
                        format_converter_parse_literal_result::kTryNext
                    };
                }
            }
            if c == b',' as i32 {
                vector_JsType::__Cr_push_back_T_780bf(output_bytes, value as u8);
                state = kBeforeValue;
                value = 0;
                continue;
            }
            if c == b']' as i32 {
                vector_JsType::__Cr_push_back_T_780bf(output_bytes, value as u8);
                return if vector_JsType::size(output_bytes) > 8 {
                    format_converter_parse_literal_result::kSuccess
                } else {
                    format_converter_parse_literal_result::kTryNext
                };
            }
            if state == kAfterValue {
                // Didn't take the ',' or ']' paths above, anything else is invalid.
                return if c == -1 {
                    format_converter_parse_literal_result::kEOF
                } else {
                    format_converter_parse_literal_result::kTryNext
                };
            }
            if Self::IsWhitespace(this, c) {
                state = kAfterValue;
                continue;
            }
            let v: i32 = if c >= b'0' as i32 && c <= b'9' as i32 {
                c.wrapping_sub(b'0' as i32)
            } else if state == kHex && (c | 0x20) >= b'a' as i32 && (c | 0x20) <= b'f' as i32 {
                // Setting the "0x20" bit maps uppercase onto lowercase letters.
                (c | 0x20).wrapping_sub(b'a' as i32).wrapping_add(10)
            } else {
                return if c == -1 {
                    format_converter_parse_literal_result::kEOF
                } else {
                    format_converter_parse_literal_result::kTryNext
                };
            };
            value = value.wrapping_mul(state as i32).wrapping_add(v);
            if value > 0xFF {
                return format_converter_parse_literal_result::kTryNext;
            }
        }
    }
}

pub type FormatConverter_TryParseLiteral_State = u32;
pub const kBeforeValue: FormatConverter_TryParseLiteral_State = 0;
pub const kAfterValue: FormatConverter_TryParseLiteral_State = 1;
pub const kDecimal: FormatConverter_TryParseLiteral_State = 10;
pub const kHex: FormatConverter_TryParseLiteral_State = 16;

impl FormatConverter {
    #[inline]
    pub unsafe fn raw_bytes(this: *const Self) -> base_Vector_d161b<u8> {
        base_VectorOf_T_256_0bc23::<u8>(&raw const (*this).raw_bytes_)
    }

    #[inline]
    pub unsafe fn module(this: *mut Self) -> *const WasmModule { (*this).module_.get() }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut NamesProvider { (*this).names_provider_.get() }
}

impl DumpingModuleDecoder {
    pub unsafe fn ctor(this: *mut Self, wire_bytes: ModuleWireBytes, module_dis: *mut HexDumpModuleDis) {
        (*this).base.base.vptr = &raw const DumpingModuleDecoder_VTABLE.0.0.slots as *const rt::Table;
        ModuleDecoderImpl::ctor(
            this as *mut ModuleDecoderImpl,
            WasmEnabledFeatures::All(),
            wire_bytes.module_bytes(),
            &raw mut (*this).unused_detected_features_,
            module_dis as *mut ITracer,
        );
        (*this).base.base.vptr = &raw const DumpingModuleDecoder_VTABLE.0.0.slots as *const rt::Table;
        (*this).unused_detected_features_ = WasmDetectedFeatures::new();
    }
}

pub type Action = i32;
pub mod action {
    pub const kUnset: i32 = 0;
    pub const kHelp: i32 = 1;
    pub const kListFunctions: i32 = 2;
    pub const kListSignatures: i32 = 3;
    pub const kSectionStats: i32 = 4;
    pub const kInstructionStats: i32 = 5;
    pub const kFunctionStats: i32 = 6;
    pub const kTypeStats: i32 = 7;
    pub const kFullWat: i32 = 8;
    pub const kFullHexdump: i32 = 9;
    pub const kMjsunit: i32 = 10;
    pub const kSingleWat: i32 = 11;
    pub const kSingleHexdump: i32 = 12;
    pub const kStrip: i32 = 13;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub input: *const i8,
    pub output: *const i8,
    pub action: Action,
    pub func_index: i32,
    pub offsets: bool,
    pub fct_bucket_size: i32,
    pub fct_bucket_count: i32,
}

impl Options {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            input: std::ptr::null::<i8>(),
            output: std::ptr::null::<i8>(),
            action: action::kUnset,
            func_index: -1,
            offsets: false,
            fct_bucket_size: 100,
            fct_bucket_count: 20,
        }
    }
}

pub unsafe fn ParseInt(s: *mut i8, out: *mut i32) -> bool {
    let mut end = std::ptr::null_mut::<i8>();
    if *s.add(0) == 0 {
        return false;
    }
    *__errno_location() = 0;
    let l = strtol(s, &raw mut end, 10);
    if *__errno_location() != 0 || *end != 0 || l > i32::MAX as isize || l < i32::MIN as isize {
        return false;
    }
    *out = l as i32;
    true
}

pub unsafe fn ParseOptions(argc: i32, argv: *mut *mut i8, options: *mut Options) -> i32 {
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(*argv.offset(i as isize), c"--help".as_ptr()) == 0
            || strcmp(*argv.offset(i as isize), c"-h".as_ptr()) == 0
            || strcmp(*argv.offset(i as isize), c"help".as_ptr()) == 0
        {
            (*options).action = action::kHelp;
        } else if strcmp(*argv.offset(i as isize), c"--list-functions".as_ptr()) == 0 {
            (*options).action = action::kListFunctions;
        } else if strcmp(*argv.offset(i as isize), c"--list-signatures".as_ptr()) == 0 {
            (*options).action = action::kListSignatures;
        } else if strcmp(*argv.offset(i as isize), c"--section-stats".as_ptr()) == 0 {
            (*options).action = action::kSectionStats;
        } else if strcmp(*argv.offset(i as isize), c"--instruction-stats".as_ptr()) == 0 {
            (*options).action = action::kInstructionStats;
        } else if strcmp(*argv.offset(i as isize), c"--function-stats".as_ptr()) == 0 {
            (*options).action = action::kFunctionStats;
            if i < argc.wrapping_sub(1)
                && ParseInt(*argv.offset(i.wrapping_add(1) as isize), &raw mut (*options).fct_bucket_size)
            {
                i = i.wrapping_add(1);
                if (*options).fct_bucket_size <= 0 {
                    op_shl_char_traits_i8_i8_ptr(
                        cerr.p(),
                        c"invalid argument for --function-stats: bucket size may not be negative\n".as_ptr(),
                    );
                    return PrintHelp(argv);
                }
            }
            if i < argc.wrapping_sub(1)
                && ParseInt(*argv.offset(i.wrapping_add(1) as isize), &raw mut (*options).fct_bucket_count)
            {
                i = i.wrapping_add(1);
                if (*options).fct_bucket_count <= 0 {
                    op_shl_char_traits_i8_i8_ptr(
                        cerr.p(),
                        c"invalid argument for --function-stats: bucket count may not be negative\n".as_ptr(),
                    );
                    return PrintHelp(argv);
                }
            }
        } else if strcmp(*argv.offset(i as isize), c"--type-stats".as_ptr()) == 0 {
            (*options).action = action::kTypeStats;
        } else if strcmp(*argv.offset(i as isize), c"--full-wat".as_ptr()) == 0 {
            (*options).action = action::kFullWat;
        } else if strcmp(*argv.offset(i as isize), c"--full-hexdump".as_ptr()) == 0 {
            (*options).action = action::kFullHexdump;
        } else if strcmp(*argv.offset(i as isize), c"--mjsunit".as_ptr()) == 0 {
            (*options).action = action::kMjsunit;
        } else if strcmp(*argv.offset(i as isize), c"--single-wat".as_ptr()) == 0 {
            (*options).action = action::kSingleWat;
            if i == argc.wrapping_sub(1)
                || !ParseInt(
                    *argv.offset({
                        i = i.wrapping_add(1);
                        i
                    } as isize),
                    &raw mut (*options).func_index,
                )
            {
                return PrintHelp(argv);
            }
        } else if strncmp(*argv.offset(i as isize), c"--single-wat=".as_ptr(), 13) == 0 {
            (*options).action = action::kSingleWat;
            if !ParseInt((*argv.offset(i as isize)).add(13), &raw mut (*options).func_index) {
                return PrintHelp(argv);
            }
        } else if strcmp(*argv.offset(i as isize), c"--single-hexdump".as_ptr()) == 0 {
            (*options).action = action::kSingleHexdump;
            if i == argc.wrapping_sub(1)
                || !ParseInt(
                    *argv.offset({
                        i = i.wrapping_add(1);
                        i
                    } as isize),
                    &raw mut (*options).func_index,
                )
            {
                return PrintHelp(argv);
            }
        } else if strncmp(*argv.offset(i as isize), c"--single-hexdump=".as_ptr(), 17) == 0 {
            if !ParseInt((*argv.offset(i as isize)).add(17), &raw mut (*options).func_index) {
                return PrintHelp(argv);
            }
        } else if strcmp(*argv.offset(i as isize), c"--strip".as_ptr()) == 0 {
            (*options).action = action::kStrip;
        } else if strcmp(*argv.offset(i as isize), c"-o".as_ptr()) == 0 {
            if i == argc.wrapping_sub(1) {
                return PrintHelp(argv);
            }
            i = i.wrapping_add(1);
            (*options).output = *argv.offset(i as isize);
        } else if strncmp(*argv.offset(i as isize), c"-o=".as_ptr(), 3) == 0 {
            (*options).output = (*argv.offset(i as isize)).add(3);
        } else if strcmp(*argv.offset(i as isize), c"--output".as_ptr()) == 0 {
            if i == argc.wrapping_sub(1) {
                return PrintHelp(argv);
            }
            i = i.wrapping_add(1);
            (*options).output = *argv.offset(i as isize);
        } else if strncmp(*argv.offset(i as isize), c"--output=".as_ptr(), 9) == 0 {
            (*options).output = (*argv.offset(i as isize)).add(9);
        } else if strcmp(*argv.offset(i as isize), c"--offsets".as_ptr()) == 0 {
            (*options).offsets = true;
        } else if !(*options).input.is_null() {
            return PrintHelp(argv);
        } else {
            (*options).input = *argv.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    // When piping data into wami, specifying the input as "-" is optional.
    if (*options).input.is_null() && isatty(0) == 0 {
        (*options).input = c"-".as_ptr();
    }
    if (*options).output.is_null() {
        // Refuse to send binary data to the terminal.
        if (*options).action == action::kStrip {
            // Piping binary output to another command is okay.
            if isatty(1) != 0 {
                return PrintHelp(argv);
            }
        }
        (*options).output = c"-".as_ptr(); // Default output: stdout.
    }
    if (*options).action == action::kUnset || (*options).input.is_null() {
        return PrintHelp(argv);
    }
    0
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut options = Options::new();
    if ParseOptions(argc, argv, &raw mut options) != 0 {
        return 1;
    }
    if options.action == action::kHelp {
        PrintHelp(argv);
        return 0;
    }
    // Bootstrap the basics.
    if !V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()) {
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Failed to initialize ICU".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
        return 1;
    }
    V8::InitializeExternalStartupData(*argv.add(0));
    let mut platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_157(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::Initialize();
    rt::local!(fc, FormatConverter);
    FormatConverter::ctor(fc, options.input, options.output, options.offsets);
    let _fc = rt::guard(fc);
    if FormatConverter::status(fc) == FormatConverter::kNotReady {
        return 1;
    }
    // Allow hex dumping invalid modules.
    if FormatConverter::status(fc) != FormatConverter::kModuleReady && options.action != action::kFullHexdump {
        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Consider using --full-hexdump to learn more.\n".as_ptr());
        return 1;
    }
    match options.action {
        action::kListFunctions => {
            FormatConverter::ListFunctions(fc);
        }
        action::kListSignatures => {
            FormatConverter::ListSignatures(fc);
        }
        action::kSectionStats => {
            FormatConverter::SectionStats(fc);
        }
        action::kInstructionStats => {
            FormatConverter::InstructionStats(fc);
        }
        action::kFunctionStats => {
            FormatConverter::FunctionStats(fc, options.fct_bucket_size as usize, options.fct_bucket_count as usize);
        }
        action::kTypeStats => {
            FormatConverter::TypeStats(fc);
        }
        action::kSingleWat => {
            FormatConverter::DisassembleFunction(fc, options.func_index as u32, output_mode::kWat);
        }
        action::kSingleHexdump => {
            FormatConverter::DisassembleFunction(fc, options.func_index as u32, output_mode::kHexDump);
        }
        action::kFullWat => {
            FormatConverter::WatForModule(fc);
        }
        action::kFullHexdump => {
            FormatConverter::HexdumpForModule(fc);
        }
        action::kMjsunit => {
            FormatConverter::Mjsunit(fc);
        }
        action::kStrip => {
            FormatConverter::Strip(fc);
        }
        action::kHelp | action::kUnset => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    V8::Dispose();
    V8::DisposePlatform();
    0
}
