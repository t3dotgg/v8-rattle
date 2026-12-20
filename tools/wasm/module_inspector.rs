// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/wasm/module-inspector.cc

use crate::copies::lib::istream::basic_istream;
use crate::experimental::redline::core_::tunable::Call;
use crate::experimental::redline::fast::scope::New;
use crate::imports::{__errno_location, cerr, cin, cout, isatty, strcmp, strncmp, strtol};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_initialization::V8;
use crate::lib::tree;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp};
use crate::lib::atomic::AtomicBasePerThreadSynchState;
use crate::lib::fstream::{basic_ifstream, basic_ofstream};
use crate::lib::hash_table::{HashNodeInstructionStatisticsEntry, __hash_iterator};
use crate::lib::iomanip::{print___iom_t5, print___iom_t6, setprecision_2, setw};
use crate::lib::ios::{fixed, ios_base, left, right};
use crate::lib::iterator::{WrapIterI32PairPtr_3, WrapIterU32PairPtr_7, __wrap_iter, istreambuf_iterator};
use crate::lib::map::{
    MapI32Map, MapU32I32PairAllocator, MapU32U32, __map_const_iterator, __map_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{
    UniquePtrNamesProvider, UniquePtrOffsetsProvider, UniquePtrPlatform, UniquePtrTracingController,
    UniquePtrWasmModule, allocator, shared_ptr,
};
use crate::lib::optional::{OptionalMoveBaseOfstream, optional_2};
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::set::SetU32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorI32ValueTypeU32, TreeConstIteratorU32, TreeIteratorI32Map, TreeIteratorU32U32, TreeNodeI32Map,
    TreeNodeU32I32, __tree_node_2,
};
use crate::lib::unordered_map::{UnorderedMapInstructionStatisticsEntry, __hash_map_iterator, eq};
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorI32Allocator, VectorI32PairAllocatorI32,
    VectorInstructionStatisticsEntry, VectorLabelInfo_2, VectorTypeDefinition, VectorU32Allocator,
    VectorU32PairAllocatorU32, VectorWasmDataSegment, VectorWasmElemSegment, VectorWasmFunction, VectorWasmGlobal,
    VectorWasmStringRefLiteral, VectorWasmTable, VectorWasmTag, VectorWasmType,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, vector_of_2};
use crate::src::codegen::signature::{FixedSizeSignature0, FixedSizeSignature0ValueType1, Signature};
use crate::src::copies::lib::memory::make_unique_names_provider;
use crate::src::copies::lib::ostream::endl;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::decoder::{Decoder, FullValidationTag, ITracer, NO_TRACE};
use crate::src::wasm::function_body_decoder_impl::{
    DecodingMode, ImmI32Immediate, IndexImmediate, WasmDecoder, populate_value_type,
    read_value_type_full_validation_tag,
};
use crate::src::wasm::module_decoder::{decode_wasm_module_for_disassembler, section_name};
use crate::src::wasm::module_decoder_impl::{ModuleDecoderImpl, WasmSectionIterator, consume_string_with_tracer};
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i8, shl_string, shl_u32};
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder, get_num_digits};
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, TypeIndex, ValueType};
use crate::src::wasm::wasm_constants::NAME_SECTION_CODE;
use crate::src::wasm::wasm_disassembler::print_signature_one_line;
use crate::src::wasm::wasm_disassembler_impl::{
    FunctionBodyDisassembler, FunctionHeader, Indentation, ModuleDisassembler, allocate_offsets_provider, shl_usize,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, TypeDefinition, WasmFunction, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_END, EXPR_GLOBAL_GET, EXPR_I32_CONST, EXPR_IF, EXPR_LOCAL_GET, EXPR_LOOP, EXPR_TRY, WasmOpcode,
    WasmOpcodes, print_function_sig,
};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::math::log10;
use crate::test_::common::copies::lib::numeric::accumulate;
use crate::tools::wasm::mjsunit_module_disassembler_impl::{HEX_CHARS, MjsunitModuleDis};

pub unsafe fn print_help(argv: *mut *mut i8) -> i32 {
    print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(cerr.p(), c"Usage: Specify an action and a module in any order.\n".as_ptr()), c"The action can be any of:\n".as_ptr()), c" --help\n".as_ptr()), c"     Print this help and exit.\n".as_ptr()), c" --list-functions\n".as_ptr()), c"     List functions in the given module\n".as_ptr()), c" --list-signatures\n".as_ptr()), c"     List signatures with their use counts in the given module\n".as_ptr()), c" --section-stats\n".as_ptr()), c"     Show information about sections in the given module\n".as_ptr()), c" --instruction-stats\n".as_ptr()), c"     Show information about instructions in the given module\n".as_ptr()), c" --function-stats [bucket_size] [bucket_count]\n".as_ptr()), c"    Show distribution of function sizes in the given module.\n".as_ptr()), c"    An optional bucket size and bucket count can be passed.\n".as_ptr()), c" --type-stats\n".as_ptr()), c"    Show information about types defined in the module\n".as_ptr()), c" --single-wat FUNC_INDEX\n".as_ptr()), c"     Print function FUNC_INDEX in .wat format\n".as_ptr()), c" --full-wat\n".as_ptr()), c"     Print full module in .wat format\n".as_ptr()), c" --single-hexdump FUNC_INDEX\n".as_ptr()), c"     Print function FUNC_INDEX in annotated hex format\n".as_ptr()), c" --full-hexdump\n".as_ptr()), c"     Print full module in annotated hex format\n".as_ptr()), c" --mjsunit\n".as_ptr()), c"     Print full module in mjsunit/wasm-module-builder.js syntax\n".as_ptr()), c" --strip\n".as_ptr()), c"     Dump the module, in binary format, without its Name".as_ptr()), c" section (requires using -o as well)\n".as_ptr()), c"\n".as_ptr()), c"Options:\n".as_ptr()), c" --offsets\n".as_ptr()), c"     Include module-relative offsets in output\n".as_ptr()), c" -o OUTFILE or --output OUTFILE\n".as_ptr()), c"     Send output to OUTFILE instead of <stdout>\n".as_ptr());
    1
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Wat,
    HexDump,
}

pub unsafe fn print_hex_bytes_core(mut ptr: *mut i8, num_bytes: u32, start: *const u8) -> *mut i8 {
    for i in 0..num_bytes {
        let b = *start.offset(i as isize);
        let v = ptr;
        ptr = v.add(1);
        *v = b'0' as i8;
        let v_2 = ptr;
        ptr = v_2.add(1);
        *v_2 = b'x' as i8;
        let v_3 = ptr;
        ptr = v_3.add(1);
        *v_3 = *(HEX_CHARS.p() as *const i8).offset((b as i32 >> 4) as isize);
        let v_4 = ptr;
        ptr = v_4.add(1);
        *v_4 = *(HEX_CHARS.p() as *const i8).offset((b & 0xF) as isize);
        let v_5 = ptr;
        ptr = v_5.add(1);
        *v_5 = b',' as i8;
        let v_6 = ptr;
        ptr = v_6.add(1);
        *v_6 = b' ' as i8;
    }
    ptr
}

pub unsafe fn write_escaped(out: *mut StringBuilder, text: *const i8, length: usize) {
    for i in 0..length {
        let c = *text.add(i) as u8;
        if c >= 32 && c != 92 {
            shl_i8(out, c as i8);
            continue;
        }
        match c {
            // C/C++ also knows '\a', but JS does not, and we want to be language
            // agnostic, so play it safe and fall through to the hex escape.
            // clang-format off
            8 => {
                shl(out, c"\\b".as_ptr());
            }
            b'\t' => {
                shl(out, c"\\t".as_ptr());
            }
            b'\n' => {
                shl(out, c"\\n".as_ptr());
            }
            11 => {
                shl(out, c"\\v".as_ptr());
            }
            12 => {
                shl(out, c"\\f".as_ptr());
            }
            b'\r' => {
                shl(out, c"\\r".as_ptr());
            }
            b'\\' => {
                shl(out, c"\\\\".as_ptr());
            }
            _ => {
                shl_i8(
                    shl_i8(shl(out, c"\\x".as_ptr()), *(HEX_CHARS.p() as *const i8).offset((c as i32 >> 4) as isize)),
                    *(HEX_CHARS.p() as *const i8).offset((c & 0xf) as isize),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatistics {
    pub entries: UnorderedMapInstructionStatisticsEntry,
    pub immediates: MapI32Map,
    pub total_code_size: usize,
    pub locals_count: u32,
    pub locals_size: u32,
}

impl InstructionStatistics {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).entries = UnorderedMapInstructionStatisticsEntry::new();
        MapI32Map::construct(&raw mut (*this).immediates);
        (*this).total_code_size = 0;
        (*this).locals_count = 0;
        (*this).locals_size = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapI32Map::destroy::<TreeNodeI32Map, TreeNodeU32I32>(&raw mut (*this).immediates);
        UnorderedMapInstructionStatisticsEntry::destroy(&raw mut (*this).entries);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatisticsEntry {
    pub opcode: WasmOpcode,
    pub count: u32,
    pub total_size: u32,
}

impl InstructionStatistics {
    #[inline]
    pub unsafe fn record(this: *mut Self, opcode: WasmOpcode, size: u32) {
        let entry =
            UnorderedMapInstructionStatisticsEntry::index_wasm_opcode(&raw mut (*this).entries, &raw const opcode);
        (*entry).opcode = opcode;
        (*entry).count = (*entry).count.wrapping_add(1);
        (*entry).total_size = (*entry).total_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn record_immediate(this: *mut Self, opcode: WasmOpcode, imm_value: i32) {
        let map = MapI32Map::index(&raw mut (*this).immediates, &raw const opcode);
        let p = MapU32I32PairAllocator::index_6(map, &raw const imm_value);
        *p = (*p).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn record_code_size(this: *mut Self, chunk: usize) {
        (*this).total_code_size = (*this).total_code_size.wrapping_add(chunk);
    }

    #[inline]
    pub unsafe fn record_locals(this: *mut Self, count: u32, size: u32) {
        (*this).locals_count = (*this).locals_count.wrapping_add(count);
        (*this).locals_size = (*this).locals_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn write_to(this: *mut Self, out: *mut basic_ostream) {
        // Sort by number of occurrences.
        rt::scoped!(VectorInstructionStatisticsEntry, sorted = VectorInstructionStatisticsEntry::new());
        VectorInstructionStatisticsEntry::reserve(
            &raw mut sorted,
            UnorderedMapInstructionStatisticsEntry::size(&raw const (*this).entries),
        );
        let mut begin = UnorderedMapInstructionStatisticsEntry::begin(&raw mut (*this).entries);
        let end = UnorderedMapInstructionStatisticsEntry::end(&raw mut (*this).entries);
        while !eq::<WasmOpcode, InstructionStatisticsEntry>(begin, end) {
            let e = begin.deref() as *const pair<WasmOpcode, InstructionStatisticsEntry>;
            VectorInstructionStatisticsEntry::push_back(&raw mut sorted, (*e).second);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>>::inc(&raw mut begin);
        }
        sort_with_comp::<
            __wrap_iter<*mut InstructionStatisticsEntry>,
            InstructionStatisticsWriteToClosure,
            *mut InstructionStatisticsEntry,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut InstructionStatisticsEntry>>,
        >(
            VectorInstructionStatisticsEntry::begin(&raw mut sorted),
            VectorInstructionStatisticsEntry::end(&raw mut sorted),
            InstructionStatisticsWriteToClosure { _empty: 0 },
        );
        // Prepare column widths.
        let mut longest_mnemo: i32 = 0;
        for e in rt::each(
            VectorInstructionStatisticsEntry::begin(&raw mut sorted).__i,
            VectorInstructionStatisticsEntry::end(&raw mut sorted).__i,
        ) {
            let s = rt::strlen(WasmOpcodes::opcode_name((*e).opcode)) as i32;
            if s > longest_mnemo {
                longest_mnemo = s;
            }
        }
        let spacing: i32 = 2;
        longest_mnemo = longest_mnemo.max(11).wrapping_add(spacing);
        let highest_count = (*VectorInstructionStatisticsEntry::index(&raw mut sorted, 0)).count;
        let mut count_digits = get_num_digits(highest_count);
        count_digits = count_digits.max(5);
        // Print headline.
        print_str(basic_ostream::shl_2(print___iom_t6(out, setw(longest_mnemo)), Some(left)), c"Instruction".as_ptr());
        print_str(basic_ostream::shl_2(print___iom_t6(out, setw(count_digits)), Some(right)), c"count".as_ptr());
        print_str(print___iom_t6(out, setw(spacing)), c" ".as_ptr());
        print_str(print___iom_t6(out, setw(8)), c"tot.size".as_ptr());
        print_str(print___iom_t6(out, setw(spacing)), c" ".as_ptr());
        print_str(print___iom_t6(out, setw(8)), c"avg.size".as_ptr());
        print_str(print___iom_t6(out, setw(spacing)), c" ".as_ptr());
        print_str(print___iom_t6(out, setw(8)), c"% of code\n".as_ptr());
        // Print instruction counts.
        let print_line = InstructionStatisticsWriteToClosure_3 {
            out,
            longest_mnemo: &raw mut longest_mnemo,
            count_digits: &raw mut count_digits,
            this_: this,
        };
        for e in rt::each(
            VectorInstructionStatisticsEntry::begin(&raw mut sorted).__i,
            VectorInstructionStatisticsEntry::end(&raw mut sorted).__i,
        ) {
            InstructionStatisticsWriteToClosure_3::call(
                &raw const print_line,
                WasmOpcodes::opcode_name((*e).opcode),
                (*e).count,
                (*e).total_size,
            );
        }
        print_str(out, c"\n".as_ptr());
        InstructionStatisticsWriteToClosure_3::call(
            &raw const print_line,
            c"locals".as_ptr(),
            (*this).locals_count,
            (*this).locals_size,
        );
        // Print most common immediate values.
        let mut begin_2 = MapI32Map::begin(&raw mut (*this).immediates);
        let end_2 = MapI32Map::end(&raw mut (*this).immediates);
        while ne::<WasmOpcode, MapU32I32PairAllocator, TreeNodeI32Map>(begin_2, end_2) {
            {
                let imm = __map_iterator::<TreeIteratorI32Map>::deref(&raw const begin_2)
                    as *const pair<WasmOpcode, MapU32I32PairAllocator>;
                let opcode = (*imm).first;
                print_str(
                    print_str(
                        print_str(out, c"\nMost common immediates for ".as_ptr()),
                        WasmOpcodes::opcode_name(opcode),
                    ),
                    c":\n".as_ptr(),
                );
                rt::scoped!(VectorI32PairAllocatorI32, counts = VectorI32PairAllocatorI32::new());
                VectorI32PairAllocatorI32::reserve(
                    &raw mut counts,
                    MapU32I32PairAllocator::size(&raw const (*imm).second),
                );
                let mut begin_3 = MapU32I32PairAllocator::begin_const_3(&raw const (*imm).second);
                let end_3 = MapU32I32PairAllocator::end_const_3(&raw const (*imm).second);
                while ne_tree_const_iterator::<i32, u32, TreeNodeU32I32>(begin_3, end_3) {
                    let pair = __map_const_iterator::<TreeConstIteratorI32ValueTypeU32>::deref(&raw const begin_3);
                    VectorI32PairAllocatorI32::push_back_move_move(
                        &raw mut counts,
                        pair::<i32, i32>::from_pair_move_u32(make_pair_2::<i32, u32>((*pair).first, (*pair).second)),
                    );
                    __map_const_iterator::<TreeConstIteratorI32ValueTypeU32>::inc(&raw mut begin_3);
                }
                sort_with_comp::<
                    WrapIterI32PairPtr_3,
                    InstructionStatisticsWriteToClosure_2,
                    *mut pair<i32, i32>,
                    (),
                    __unwrap_iter_impl<WrapIterI32PairPtr_3>,
                >(
                    VectorI32PairAllocatorI32::begin(&raw mut counts),
                    VectorI32PairAllocatorI32::end(&raw mut counts),
                    InstructionStatisticsWriteToClosure_2 { _empty: 0 },
                );
                let imm_len: i32 = 9; // Length of "Immediate".
                let count_len =
                    get_num_digits((*VectorI32PairAllocatorI32::index(&raw mut counts, 0)).second as u32).max(5);
                // How many most-common values to show.
                let print_top = VectorI32PairAllocatorI32::size(&raw const counts).min(10);
                print_str(print___iom_t6(out, setw(imm_len)), c"Immediate".as_ptr());
                print_str(print___iom_t6(out, setw(spacing)), c" ".as_ptr());
                print_str(print_str(print___iom_t6(out, setw(count_len)), c"count".as_ptr()), c"\n".as_ptr());
                for i in 0..print_top {
                    basic_ostream::shl_i32(
                        print___iom_t6(out, setw(imm_len)),
                        (*VectorI32PairAllocatorI32::index(&raw mut counts, i)).first,
                    );
                    print_str(print___iom_t6(out, setw(spacing)), c" ".as_ptr());
                    print_str(
                        basic_ostream::shl_i32(
                            print___iom_t6(out, setw(count_len)),
                            (*VectorI32PairAllocatorI32::index(&raw mut counts, i)).second,
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            __map_iterator::<TreeIteratorI32Map>::inc(&raw mut begin_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatisticsWriteToClosure {
    pub _empty: u8,
}

impl InstructionStatisticsWriteToClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: InstructionStatisticsEntry, b: InstructionStatisticsEntry) -> bool {
        a.count > b.count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatisticsWriteToClosure_3 {
    pub out: *mut basic_ostream,
    pub longest_mnemo: *mut i32,
    pub count_digits: *mut i32,
    pub this_: *mut InstructionStatistics,
}

impl InstructionStatisticsWriteToClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, count: u32, total_size: u32) {
        print_str(basic_ostream::shl_2(print___iom_t6((*this).out, setw(*(*this).longest_mnemo)), Some(left)), name);
        basic_ostream::shl_u32(
            basic_ostream::shl_2(print___iom_t6((*this).out, setw(*(*this).count_digits)), Some(right)),
            count,
        );
        print_str(print___iom_t6((*this).out, setw(2)), c" ".as_ptr());
        basic_ostream::shl_u32(print___iom_t6((*this).out, setw(8)), total_size);
        print_str(print___iom_t6((*this).out, setw(2)), c" ".as_ptr());
        basic_ostream::shl_f64(
            print___iom_t6(print___iom_t5(basic_ostream::shl_2((*this).out, Some(fixed)), setprecision_2(2)), setw(8)),
            total_size as f64 / count as f64,
        );
        print_str(print___iom_t6((*this).out, setw(2)), c" ".as_ptr());
        print_str(
            basic_ostream::shl_f64(
                print___iom_t6(
                    print___iom_t5(basic_ostream::shl_2((*this).out, Some(fixed)), setprecision_2(1)),
                    setw(8),
                ),
                100.0 * total_size as f64 / (*(*this).this_).total_code_size as f64,
            ),
            c"%\n".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStatisticsWriteToClosure_2 {
    pub _empty: u8,
}

impl InstructionStatisticsWriteToClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: pair<i32, u32>, b: pair<i32, u32>) -> bool { a.second > b.second }
}

impl InstructionStatisticsEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { opcode: 0, count: 0, total_size: 0 } }
}

impl rt::Destroy for InstructionStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionStatistics) { InstructionStatistics::destroy(this) }
}

impl Call<InstructionStatisticsEntry, InstructionStatisticsEntry, bool> for InstructionStatisticsWriteToClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: InstructionStatisticsEntry, b: InstructionStatisticsEntry) -> bool {
        InstructionStatisticsWriteToClosure::call(this, a, b)
    }
}

impl New for InstructionStatisticsEntry {
    #[inline(always)]
    unsafe fn new() -> Self { InstructionStatisticsEntry::new() }
}

/// A variant of FunctionBodyDisassembler that can produce "annotated hex dump"
/// format, e.g.:
///     0xfb, 0x07, 0x01,  // struct.new $type1
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedFunctionDis {
    pub base: FunctionBodyDisassembler,
}

impl ExtendedFunctionDis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FunctionBodyDisassembler::destroy(this as *mut FunctionBodyDisassembler); }

    #[inline]
    pub unsafe fn construct(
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
        FunctionBodyDisassembler::construct(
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
        *(this as *mut *const rt::Table) = &raw const EXTENDED_FUNCTION_DIS_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn hex_dump(this: *mut Self, out: *mut MultiLineStringBuilder, include_header: FunctionHeader) {
        (*this).base.out = out;
        if !Decoder::more(this as *const Decoder) {
            // Fuzzers...
            return;
        }
        // Print header.
        if matches!(include_header, FunctionHeader::PrintHeader) {
            shl(out as *mut StringBuilder, c"  // func ".as_ptr());
            NamesProvider::print_function_name(
                (*this).base.names,
                out as *mut StringBuilder,
                (*this).base.func_index,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            print_signature_one_line(
                out as *mut StringBuilder,
                (*this).base.base.sig,
                (*this).base.func_index,
                (*this).base.names,
                true,
                IndexAsComment::IndexAsComment,
            );
            MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
        }
        // Decode and print locals.
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_locals(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            (*(this as *mut Decoder)).pc,
        );
        if Decoder::failed(this as *const Decoder) {
            // TODO(jkummerow): Better error handling.
            shl_i8(
                shl_string(
                    shl(out as *mut StringBuilder, c"Failed to decode locals: ".as_ptr()),
                    WasmError::message(Decoder::error(this as *const Decoder)),
                ),
                b'\n' as i8,
            );
            return;
        }
        let pair { first: mut entries, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
            this as *mut Decoder,
            (*(this as *mut Decoder)).pc,
            c"LEB32".as_ptr(),
        );
        Self::print_hex_bytes(this, out as *mut StringBuilder, length, (*(this as *mut Decoder)).pc, 4);
        shl(shl_u32(shl(out as *mut StringBuilder, c" // ".as_ptr()), entries), c" entries in locals list".as_ptr());
        (*(this as *mut Decoder)).pc = (*(this as *mut Decoder)).pc.offset(length as isize);
        MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
        while {
            let v = entries;
            entries = v.wrapping_sub(1);
            v
        } > 0
        {
            let pair { first: count, second: count_length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                this as *mut Decoder,
                (*(this as *mut Decoder)).pc,
                c"LEB32".as_ptr(),
            );
            let pair { first: mut type_, second: type_length } = read_value_type_full_validation_tag(
                this as *mut Decoder,
                (*(this as *mut Decoder)).pc.offset(count_length as isize),
                WasmEnabledFeatures::all(),
                (*this).base.base.detected,
            );
            populate_value_type(&raw mut type_, (*this).base.base.module);
            Self::print_hex_bytes(
                this,
                out as *mut StringBuilder,
                count_length.wrapping_add(type_length),
                (*(this as *mut Decoder)).pc,
                4,
            );
            shl(
                shl(
                    shl_u32(shl(out as *mut StringBuilder, c" // ".as_ptr()), count),
                    if count != 1 { c" locals".as_ptr() } else { c" local".as_ptr() },
                ),
                c" of type ".as_ptr(),
            );
            NamesProvider::print_value_type((*this).base.names, out as *mut StringBuilder, type_);
            (*(this as *mut Decoder)).pc =
                (*(this as *mut Decoder)).pc.offset(count_length.wrapping_add(type_length) as isize);
            MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
        }
        // Main loop.
        while (*(this as *mut Decoder)).pc < (*(this as *mut Decoder)).end && Decoder::ok(this as *const Decoder) {
            let opcode = FunctionBodyDisassembler::get_opcode(this as *mut FunctionBodyDisassembler);
            (*this).base.current_opcode = opcode; // Some immediates need to know this.
            rt::object!(immediates = StringBuilder::construct());
            let opcode_length = FunctionBodyDisassembler::print_immediates_and_get_length(
                this as *mut FunctionBodyDisassembler,
                immediates,
            );
            Self::print_hex_bytes(this, out as *mut StringBuilder, opcode_length, (*(this as *mut Decoder)).pc, 4);
            if opcode == EXPR_END {
                shl(out as *mut StringBuilder, c" // end".as_ptr());
                if VectorLabelInfo_2::size(&raw const (*this).base.label_stack) > 0 {
                    let label = VectorLabelInfo_2::back(&raw mut (*this).base.label_stack) as *const LabelInfo;
                    if !(*label).start.is_null() {
                        shl(out as *mut StringBuilder, c" ".as_ptr());
                        StringBuilder::write_2(out as *mut StringBuilder, (*label).start, (*label).length);
                    }
                    VectorLabelInfo_2::pop_back(&raw mut (*this).base.label_stack);
                }
            } else {
                shl(shl(out as *mut StringBuilder, c" // ".as_ptr()), WasmOpcodes::opcode_name(opcode));
            }
            StringBuilder::write_2(
                out as *mut StringBuilder,
                StringBuilder::start(immediates),
                StringBuilder::length(immediates),
            );
            if opcode == EXPR_BLOCK || opcode == EXPR_IF || opcode == EXPR_LOOP || opcode == EXPR_TRY {
                VectorLabelInfo_2::emplace_back_21::<usize, usize, u32>(
                    &raw mut (*this).base.label_stack,
                    MultiLineStringBuilder::line_number(out),
                    StringBuilder::length(out as *const StringBuilder),
                    {
                        let v = (*this).base.label_occurrence_index;
                        (*this).base.label_occurrence_index = v.wrapping_add(1);
                        v
                    },
                );
            }
            (*(this as *mut Decoder)).pc = (*(this as *mut Decoder)).pc.offset(opcode_length as isize);
            MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
        }
        if (*(this as *mut Decoder)).pc != (*(this as *mut Decoder)).end {
            // TODO(jkummerow): Better error handling.
            shl(out as *mut StringBuilder, c"Beyond end of code\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn hexdump_constant_expression(this: *mut Self, out: *mut MultiLineStringBuilder) {
        while (*(this as *mut Decoder)).pc < (*(this as *mut Decoder)).end && Decoder::ok(this as *const Decoder) {
            let opcode = FunctionBodyDisassembler::get_opcode(this as *mut FunctionBodyDisassembler);
            (*this).base.current_opcode = opcode; // Some immediates need to know this.
            rt::object!(immediates = StringBuilder::construct());
            let mut length = FunctionBodyDisassembler::print_immediates_and_get_length(
                this as *mut FunctionBodyDisassembler,
                immediates,
            );
            // Don't print the final "end" separately.
            if (*(this as *mut Decoder)).pc.offset(length as isize).add(1) == (*(this as *mut Decoder)).end
                && *(*(this as *mut Decoder)).pc.offset(length as isize) as i32 == EXPR_END as i32
            {
                length = length.wrapping_add(1);
            }
            Self::print_hex_bytes(this, out as *mut StringBuilder, length, (*(this as *mut Decoder)).pc, 4);
            shl(shl(out as *mut StringBuilder, c" // ".as_ptr()), WasmOpcodes::opcode_name(opcode));
            StringBuilder::write_2(
                out as *mut StringBuilder,
                StringBuilder::start(immediates),
                StringBuilder::length(immediates),
            );
            (*(this as *mut Decoder)).pc = (*(this as *mut Decoder)).pc.offset(length as isize);
            MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
        }
    }

    #[inline]
    pub unsafe fn print_hex_bytes(
        this: *mut Self,
        out: *mut StringBuilder,
        num_bytes: u32,
        start: *const u8,
        fill_to_minimum: u32,
    ) {
        let chars_per_byte: i32 = 6; // Length of "0xFF, ".
        let max = num_bytes.max(fill_to_minimum).wrapping_mul(chars_per_byte as u32).wrapping_add(2);
        let mut ptr = StringBuilder::allocate(out, max as usize);
        let v = ptr;
        ptr = v.add(1);
        *v = b' ' as i8;
        let v_2 = ptr;
        ptr = v_2.add(1);
        *v_2 = b' ' as i8;
        ptr = print_hex_bytes_core(ptr, num_bytes, start);
        if fill_to_minimum > num_bytes {
            rt::memset(
                ptr as *mut rt::c_void,
                b' ' as i32,
                fill_to_minimum.wrapping_sub(num_bytes).wrapping_mul(chars_per_byte as u32) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn collect_instruction_stats(this: *mut Self, stats: *mut InstructionStatistics) {
        let locals_length = WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_locals(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            (*(this as *mut Decoder)).pc,
        );
        if Decoder::failed(this as *const Decoder) {
            return;
        }
        InstructionStatistics::record_locals(
            stats,
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(
                this as *const WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            ),
            locals_length,
        );
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        while (*(this as *mut Decoder)).pc < (*(this as *mut Decoder)).end && Decoder::ok(this as *const Decoder) {
            let opcode = FunctionBodyDisassembler::get_opcode(this as *mut FunctionBodyDisassembler);
            if opcode == EXPR_I32_CONST {
                let imm =
                    ImmI32Immediate::new_no_validation_tag(this as *mut Decoder, (*(this as *mut Decoder)).pc.add(1));
                InstructionStatistics::record_immediate(stats, opcode, imm.value);
            } else if opcode == EXPR_LOCAL_GET || opcode == EXPR_GLOBAL_GET {
                let imm = IndexImmediate::new_no_validation_tag(
                    this as *mut Decoder,
                    (*(this as *mut Decoder)).pc.add(1),
                    rt::EMPTY.as_ptr(),
                );
                InstructionStatistics::record_immediate(stats, opcode, imm.index as i32);
            }
            let length = WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::opcode_length_full_validation_tag(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*(this as *mut Decoder)).pc);
            InstructionStatistics::record(stats, opcode, length);
            (*(this as *mut Decoder)).pc = (*(this as *mut Decoder)).pc.offset(length as isize);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedFunctionDisVtable {
    pub destroy: unsafe fn(*mut ExtendedFunctionDis),
    pub delete: unsafe fn(*mut ExtendedFunctionDis),
    pub on_first_error: unsafe fn(*mut ExtendedFunctionDis),
}

impl rt::Destroy for ExtendedFunctionDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtendedFunctionDis) { ExtendedFunctionDis::destroy(this) }
}

pub static EXTENDED_FUNCTION_DIS_VTABLE: rt::Const<(rt::VTable<ExtendedFunctionDisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExtendedFunctionDisVtable {
            destroy: ExtendedFunctionDis::destroy,
            delete: |p0| unsafe {
                ExtendedFunctionDis::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpingModuleDecoder {
    pub base: ModuleDecoderImpl,
    pub unused_detected_features: WasmDetectedFeatures,
}

impl DumpingModuleDecoder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ModuleDecoderImpl::destroy(this as *mut ModuleDecoderImpl); }

    #[inline]
    pub unsafe fn on_first_error(this: *mut Self) {
        // Pretend we've reached the end of the section, but contrary to the
        // superclass implementation do so without moving {pc}, so whatever
        // bytes caused the failure can still be dumped correctly.
        (*this).base.base.end = (*this).base.base.pc;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpingModuleDecoderVtable {
    pub destroy: unsafe fn(*mut DumpingModuleDecoder),
    pub delete: unsafe fn(*mut DumpingModuleDecoder),
    pub on_first_error: unsafe fn(*mut DumpingModuleDecoder),
}

pub static DUMPING_MODULE_DECODER_VTABLE: rt::Const<(rt::VTable<DumpingModuleDecoderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DumpingModuleDecoderVtable {
            destroy: DumpingModuleDecoder::destroy,
            delete: |p0| unsafe {
                DumpingModuleDecoder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: DumpingModuleDecoder::on_first_error,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HexDumpModuleDis {
    pub base: ITracer,
    pub out: *mut MultiLineStringBuilder,
    pub module: *const WasmModule,
    pub names: *mut NamesProvider,
    pub wire_bytes: ModuleWireBytes,
    pub zone: Zone,
    pub description: StringBuilder,
    pub queue: *const u8,
    pub queue_length: u32,
    pub line_bytes: u32,
    pub total_bytes: usize,
    pub decoder: DumpingModuleDecoder,
    pub next_type_index: u32,
    pub next_import_index: u32,
    pub next_table_index: u32,
    pub next_global_index: u32,
    pub next_tag_index: u32,
    pub next_segment_index: u32,
    pub next_data_segment_index: u32,
    pub next_string_index: u32,
}

impl HexDumpModuleDis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const HEX_DUMP_MODULE_DIS_VTABLE.0.0.slots as *const rt::Table;
        DumpingModuleDecoder::destroy(&raw mut (*this).decoder);
        StringBuilder::destroy(&raw mut (*this).description);
        Zone::destroy(&raw mut (*this).zone);
        ITracer::destroy(this as *mut ITracer);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        module: *const WasmModule,
        names: *mut NamesProvider,
        wire_bytes: ModuleWireBytes,
        allocator: *mut AccountingAllocator,
    ) {
        *(this as *mut ITracer) = ITracer::new();
        (*this).base.vptr = &raw const HEX_DUMP_MODULE_DIS_VTABLE.0.0.slots as *const rt::Table;
        (*this).out = out;
        (*this).module = module;
        (*this).names = names;
        (*this).wire_bytes = wire_bytes;
        Zone::construct(&raw mut (*this).zone, allocator, c"disassembler".as_ptr());
        StringBuilder::construct(&raw mut (*this).description);
        (*this).queue = std::ptr::null::<u8>();
        (*this).queue_length = 0;
        (*this).line_bytes = 0;
        (*this).total_bytes = 0;
        DumpingModuleDecoder::construct(&raw mut (*this).decoder, wire_bytes, this);
        (*this).next_type_index = 0;
        (*this).next_import_index = 0;
        (*this).next_table_index = 0;
        (*this).next_global_index = 0;
        (*this).next_tag_index = 0;
        (*this).next_segment_index = 0;
        (*this).next_data_segment_index = 0;
        (*this).next_string_index = 0;
    }

    /// Public entrypoint.
    #[inline]
    pub unsafe fn print_module(this: *mut Self) {
        // If the module failed validation, create fakes to allow us to print
        // what we can.
        rt::scoped!(UniquePtrWasmModule, fake_module = UniquePtrWasmModule::new());
        rt::scoped!(UniquePtrNamesProvider, names_provider = UniquePtrNamesProvider::new());
        let original_names = (*this).names;
        if (*this).names.is_null() {
            let p = rt::operator_new(size_of::<WasmModule>()) as *mut WasmModule;
            WasmModule::construct(p);
            UniquePtrWasmModule::reset::<()>(&raw mut fake_module, p);
            let p_2 = rt::operator_new(size_of::<NamesProvider>()) as *mut NamesProvider;
            NamesProvider::construct(p_2, fake_module.get(), (*this).wire_bytes.module_bytes());
            UniquePtrNamesProvider::reset::<()>(&raw mut names_provider, p_2);
            (*this).names = names_provider.get();
        }
        shl((*this).out as *mut StringBuilder, c"[".as_ptr());
        MultiLineStringBuilder::next_line((*this).out, 0);
        let no_verify_functions = false;
        {
            rt::temp!(t, Result<shared_ptr<WasmModule>>);
            ModuleDecoderImpl::decode_module(t.p(), &raw mut (*this).decoder.base, no_verify_functions);
            t.live();
        }
        Self::next_line(this);
        shl((*this).out as *mut StringBuilder, c"]".as_ptr());
        if (*this).total_bytes != (*this).wire_bytes.length() {
            print_str(
                basic_ostream::shl_usize(
                    print_str(
                        basic_ostream::shl_usize(
                            print_str(cerr.p(), c"WARNING: OUTPUT INCOMPLETE. Disassembled ".as_ptr()),
                            (*this).total_bytes,
                        ),
                        c" out of ".as_ptr(),
                    ),
                    (*this).wire_bytes.length(),
                ),
                c" bytes.\n".as_ptr(),
            );
        }
        // Reset members that we set to point to locals above.
        (*this).names = original_names;
    }

    /// Tracer hooks.
    #[inline]
    pub unsafe fn bytes(this: *mut Self, start: *const u8, count: u32) {
        if count > Self::MAX_BYTES_PER_LINE {
            (*this).queue = start;
            (*this).queue_length = count;
            (*this).total_bytes = (*this).total_bytes.wrapping_add(count as usize);
            return;
        }
        if (*this).line_bytes == 0 && count > 0 {
            shl((*this).out as *mut StringBuilder, c"  ".as_ptr());
        }
        Self::print_hex_bytes(this, (*this).out as *mut StringBuilder, count, start);
        (*this).line_bytes = (*this).line_bytes.wrapping_add(count);
        (*this).total_bytes = (*this).total_bytes.wrapping_add(count as usize);
    }

    #[inline]
    pub unsafe fn description(this: *mut Self, desc: *const i8) { shl(&raw mut (*this).description, desc); }

    #[inline]
    pub unsafe fn description_with_length(this: *mut Self, desc: *const i8, length: usize) {
        // Arbitrary strings from the wire bytes go through here. We could pass
        // them through as they are, but it's nice to escape control characters.
        write_escaped(&raw mut (*this).description, desc, length);
    }

    #[inline]
    pub unsafe fn description_u32(this: *mut Self, number: u32) {
        if StringBuilder::length(&raw const (*this).description) != 0 {
            shl(&raw mut (*this).description, c" ".as_ptr());
        }
        shl_u32(&raw mut (*this).description, number);
    }

    #[inline]
    pub unsafe fn description_usize(this: *mut Self, number: usize) {
        if StringBuilder::length(&raw const (*this).description) != 0 {
            shl(&raw mut (*this).description, c" ".as_ptr());
        }
        shl_usize(&raw mut (*this).description, number);
    }

    #[inline]
    pub unsafe fn description_value_type(this: *mut Self, type_: ValueType) {
        if StringBuilder::length(&raw const (*this).description) != 0 {
            shl(&raw mut (*this).description, c" ".as_ptr());
        }
        NamesProvider::print_value_type((*this).names, &raw mut (*this).description, type_);
    }

    #[inline]
    pub unsafe fn description_heap_type(this: *mut Self, type_: HeapType) {
        if StringBuilder::length(&raw const (*this).description) != 0 {
            shl(&raw mut (*this).description, c" ".as_ptr());
        }
        NamesProvider::print_heap_type((*this).names, &raw mut (*this).description, type_);
    }

    #[inline]
    pub unsafe fn description_function_sig(this: *mut Self, sig: *const Signature<ValueType>) {
        // ignored
        print_signature_one_line(
            &raw mut (*this).description,
            sig,
            0,
            (*this).names,
            false,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn function_name(this: *mut Self, func_index: u32) {
        shl(shl_u32(&raw mut (*this).description, func_index), c" ".as_ptr());
        NamesProvider::print_function_name(
            (*this).names,
            &raw mut (*this).description,
            func_index,
            FunctionNamesBehavior::DevTools,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn next_line_if_full(this: *mut Self) {
        if !(*this).queue.is_null() || (*this).line_bytes >= Self::PAD_BYTES {
            Self::next_line(this);
        }
    }

    #[inline]
    pub unsafe fn next_line_if_non_empty(this: *mut Self) {
        if !(*this).queue.is_null() || (*this).line_bytes > 0 {
            Self::next_line(this);
        }
    }

    #[inline]
    pub unsafe fn next_line(this: *mut Self) {
        if !(*this).queue.is_null() {
            // Print queued hex bytes first, unless there have also been unqueued
            // bytes.
            if (*this).line_bytes > 0 {
                // Keep the queued bytes together on the next line.
                while (*this).line_bytes < Self::PAD_BYTES {
                    shl((*this).out as *mut StringBuilder, c"      ".as_ptr());
                    (*this).line_bytes = (*this).line_bytes.wrapping_add(1);
                }
                shl((*this).out as *mut StringBuilder, c" // ".as_ptr());
                StringBuilder::write_2(
                    (*this).out as *mut StringBuilder,
                    StringBuilder::start(&raw const (*this).description),
                    StringBuilder::length(&raw const (*this).description),
                );
                MultiLineStringBuilder::next_line((*this).out, Self::pc_offset_with_pc(this, (*this).queue));
            }
            while (*this).queue_length > Self::MAX_BYTES_PER_LINE {
                shl((*this).out as *mut StringBuilder, c"  ".as_ptr());
                Self::print_hex_bytes(this, (*this).out as *mut StringBuilder, Self::MAX_BYTES_PER_LINE, (*this).queue);
                (*this).queue_length = (*this).queue_length.wrapping_sub(Self::MAX_BYTES_PER_LINE);
                (*this).queue = (*this).queue.offset(Self::MAX_BYTES_PER_LINE as isize);
                MultiLineStringBuilder::next_line((*this).out, Self::pc_offset_with_pc(this, (*this).queue));
            }
            if (*this).queue_length > 0 {
                shl((*this).out as *mut StringBuilder, c"  ".as_ptr());
                Self::print_hex_bytes(this, (*this).out as *mut StringBuilder, (*this).queue_length, (*this).queue);
            }
            if (*this).line_bytes == 0 {
                if (*this).queue_length > Self::PAD_BYTES {
                    MultiLineStringBuilder::next_line(
                        (*this).out,
                        Self::pc_offset_with_pc(this, (*this).queue.offset((*this).queue_length as isize)),
                    );
                    shl((*this).out as *mut StringBuilder, c"                           // ".as_ptr());
                } else {
                    for _ in (*this).queue_length..Self::PAD_BYTES {
                        shl((*this).out as *mut StringBuilder, c"      ".as_ptr());
                    }
                    shl((*this).out as *mut StringBuilder, c" // ".as_ptr());
                }
                StringBuilder::write_2(
                    (*this).out as *mut StringBuilder,
                    StringBuilder::start(&raw const (*this).description),
                    StringBuilder::length(&raw const (*this).description),
                );
            }
            (*this).queue = std::ptr::null::<u8>();
        } else {
            // No queued bytes; just write the accumulated description.
            if StringBuilder::length(&raw const (*this).description) != 0 {
                if (*this).line_bytes == 0 {
                    shl((*this).out as *mut StringBuilder, c"  ".as_ptr());
                }
                while (*this).line_bytes < Self::PAD_BYTES {
                    shl((*this).out as *mut StringBuilder, c"      ".as_ptr());
                    (*this).line_bytes = (*this).line_bytes.wrapping_add(1);
                }
                shl((*this).out as *mut StringBuilder, c" // ".as_ptr());
                StringBuilder::write_2(
                    (*this).out as *mut StringBuilder,
                    StringBuilder::start(&raw const (*this).description),
                    StringBuilder::length(&raw const (*this).description),
                );
            }
        }
        MultiLineStringBuilder::next_line((*this).out, Self::pc_offset(this));
        (*this).line_bytes = 0;
        StringBuilder::rewind_to_start(&raw mut (*this).description);
    }

    /// We don't care about offsets, but we can use these hooks to provide
    /// helpful indexing comments in long lists.
    #[inline]
    pub unsafe fn type_offset(this: *mut Self, offset: u32) {
        if (*this).module.is_null() || VectorTypeDefinition::size(&raw const (*(*this).module).types) > 3 {
            shl(shl_u32(shl(&raw mut (*this).description, c"type #".as_ptr()), (*this).next_type_index), c" ".as_ptr());
            NamesProvider::print_type_name_u32(
                (*this).names,
                &raw mut (*this).description,
                (*this).next_type_index,
                IndexAsComment::DontPrintIndex,
            );
            (*this).next_type_index = (*this).next_type_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn import_offset(this: *mut Self, offset: u32) {
        shl_u32(shl(&raw mut (*this).description, c"import #".as_ptr()), {
            let v = (*this).next_import_index;
            (*this).next_import_index = v.wrapping_add(1);
            v
        });
        Self::next_line(this);
    }

    #[inline]
    pub unsafe fn imports_done(this: *mut Self, module: *const WasmModule) {
        (*this).next_table_index = VectorWasmTable::size(&raw const (*module).tables) as u32;
        (*this).next_global_index = VectorWasmGlobal::size(&raw const (*module).globals) as u32;
        (*this).next_tag_index = VectorWasmTag::size(&raw const (*module).tags) as u32;
    }

    #[inline]
    pub unsafe fn table_offset(this: *mut Self, offset: u32) {
        if (*this).module.is_null() || VectorWasmTable::size(&raw const (*(*this).module).tables) > 3 {
            shl_u32(shl(&raw mut (*this).description, c"table #".as_ptr()), {
                let v = (*this).next_table_index;
                (*this).next_table_index = v.wrapping_add(1);
                v
            });
        }
    }

    #[inline]
    pub unsafe fn memory_offset(this: *mut Self, offset: u32) {}

    #[inline]
    pub unsafe fn tag_offset(this: *mut Self, offset: u32) {
        if (*this).module.is_null() || VectorWasmTag::size(&raw const (*(*this).module).tags) > 3 {
            shl(
                shl_u32(shl(&raw mut (*this).description, c"tag #".as_ptr()), {
                    let v = (*this).next_tag_index;
                    (*this).next_tag_index = v.wrapping_add(1);
                    v
                }),
                c":".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn global_offset(this: *mut Self, offset: u32) {
        shl(
            shl_u32(shl(&raw mut (*this).description, c"global #".as_ptr()), {
                let v = (*this).next_global_index;
                (*this).next_global_index = v.wrapping_add(1);
                v
            }),
            c":".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn start_offset(this: *mut Self, offset: u32) {}

    #[inline]
    pub unsafe fn element_offset(this: *mut Self, offset: u32) {
        if (*this).module.is_null() || VectorWasmElemSegment::size(&raw const (*(*this).module).elem_segments) > 3 {
            shl_u32(shl(&raw mut (*this).description, c"segment #".as_ptr()), {
                let v = (*this).next_segment_index;
                (*this).next_segment_index = v.wrapping_add(1);
                v
            });
            Self::next_line(this);
        }
    }

    #[inline]
    pub unsafe fn data_offset(this: *mut Self, offset: u32) {
        if (*this).module.is_null() || VectorWasmDataSegment::size(&raw const (*(*this).module).data_segments) > 3 {
            shl_u32(shl(&raw mut (*this).description, c"data segment #".as_ptr()), {
                let v = (*this).next_data_segment_index;
                (*this).next_data_segment_index = v.wrapping_add(1);
                v
            });
            Self::next_line(this);
        }
    }

    #[inline]
    pub unsafe fn string_offset(this: *mut Self, offset: u32) {
        if (*this).module.is_null()
            || VectorWasmStringRefLiteral::size(&raw const (*(*this).module).stringref_literals) > 3
        {
            shl_u32(shl(&raw mut (*this).description, c"string literal #".as_ptr()), {
                let v = (*this).next_string_index;
                (*this).next_string_index = v.wrapping_add(1);
                v
            });
            Self::next_line(this);
        }
    }

    /// We handle recgroups via {description()} hooks.
    #[inline]
    pub unsafe fn rec_group_offset(this: *mut Self, offset: u32, group_size: u32) {}

    /// The following two hooks give us an opportunity to call the hex-dumping
    /// function body disassembler for initializers and functions.
    #[inline]
    pub unsafe fn initializer_expression(this: *mut Self, start: *const u8, end: *const u8, expected_type: ValueType) {
        let mut detected = WasmDetectedFeatures::new();
        let mut sig = rt::room!(FixedSizeSignature0ValueType1);
        FixedSizeSignature0::<ValueType>::returns(&raw mut sig, expected_type);
        let offset = Decoder::pc_offset(&raw const (*this).decoder.base.base);
        let mut module = (*this).module;
        if module.is_null() {
            module = (*ModuleDecoderImpl::shared_module(&raw const (*this).decoder.base)).get();
        }
        rt::object!(
            d = ExtendedFunctionDis::construct(
                &raw mut (*this).zone,
                module,
                0,
                &raw mut detected,
                &raw mut sig as *const Signature<ValueType>,
                start,
                end,
                offset,
                (*this).wire_bytes,
                (*this).names
            )
        );
        ExtendedFunctionDis::hexdump_constant_expression(d, (*this).out);
        (*this).total_bytes = (*this).total_bytes.wrapping_add(rt::ptr_diff(end, start) as usize);
    }

    #[inline]
    pub unsafe fn function_body(this: *mut Self, func: *const WasmFunction, start: *const u8) {
        let end = start.offset((*func).code.length() as isize);
        let mut detected = WasmDetectedFeatures::new();
        let offset = Self::pc_offset(this);
        let mut module = (*this).module;
        if module.is_null() {
            module = (*ModuleDecoderImpl::shared_module(&raw const (*this).decoder.base)).get();
        }
        rt::object!(
            d = ExtendedFunctionDis::construct(
                &raw mut (*this).zone,
                module,
                (*func).func_index,
                &raw mut detected,
                (*func).sig,
                start,
                end,
                offset,
                (*this).wire_bytes,
                (*this).names
            )
        );
        ExtendedFunctionDis::hex_dump(d, (*this).out, FunctionHeader::SkipHeader);
        (*this).total_bytes = (*this).total_bytes.wrapping_add((*func).code.length() as usize);
    }

    /// We have to do extra work for the name section here, because the regular
    /// decoder mostly just skips over it.
    #[inline]
    pub unsafe fn name_section(this: *mut Self, start: *const u8, end: *const u8, offset: u32) {
        rt::object!(decoder = Decoder::construct_with_start(start, end, offset));
        while Decoder::ok(decoder) && Decoder::more(decoder) {
            let name_type = Decoder::consume_u8_with_tracer(decoder, c"name type: ".as_ptr(), this as *mut ITracer);
            Self::description(this, Self::name_type_name(name_type));
            Self::next_line(this);
            let payload_length =
                Decoder::consume_u32v_with_tracer(decoder, c"payload length:".as_ptr(), this as *mut ITracer);
            Self::description_u32(this, payload_length);
            Self::next_line(this);
            if !Decoder::check_available(decoder, payload_length) {
                break;
            }
            match name_type {
                0 /* kModuleCode */ => {
                    consume_string_with_tracer(decoder, Utf8Variant::LossyUtf8, c"module name".as_ptr(), this as *mut ITracer);
                }
                1 /* kFunctionCode */ | 4 /* kTypeCode */ | 5 /* kTableCode */ | 6 /* kMemoryCode */ | 7 /* kGlobalCode */ | 8 /* kElementSegmentCode */ | 9 /* kDataSegmentCode */ | 11 /* kTagCode */ => {
                    Self::dump_name_map(this, decoder);
                }
                2 /* kLocalCode */ | 3 /* kLabelCode */ | 10 /* kFieldCode */ => {
                    Self::dump_indirect_name_map(this, decoder);
                }
                _ => {
                    Self::bytes(this, Decoder::pc(decoder), payload_length);
                    Self::next_line(this);
                    Decoder::consume_bytes(decoder, payload_length, c"skip".as_ptr());
                }
            }
        }
    }

    pub const MAX_BYTES_PER_LINE: u32 = 8;

    pub const PAD_BYTES: u32 = 4;

    #[inline]
    pub unsafe fn print_hex_bytes(this: *mut Self, out: *mut StringBuilder, num_bytes: u32, start: *const u8) {
        let ptr = StringBuilder::allocate(out, num_bytes.wrapping_mul(6) as usize);
        print_hex_bytes_core(ptr, num_bytes, start);
    }

    #[inline]
    pub unsafe fn dump_name_map(this: *mut Self, decoder: *mut Decoder) {
        let count = Decoder::consume_u32v_with_tracer(decoder, c"names count".as_ptr(), this as *mut ITracer);
        Self::description_u32(this, count);
        Self::next_line(this);
        for _ in 0..count {
            let index = Decoder::consume_u32v_with_tracer(decoder, c"index".as_ptr(), this as *mut ITracer);
            Self::description_u32(this, index);
            Self::description(this, c" ".as_ptr());
            consume_string_with_tracer(decoder, Utf8Variant::LossyUtf8, c"name".as_ptr(), this as *mut ITracer);
            if !Decoder::ok(decoder) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn dump_indirect_name_map(this: *mut Self, decoder: *mut Decoder) {
        let outer_count = Decoder::consume_u32v_with_tracer(decoder, c"outer count".as_ptr(), this as *mut ITracer);
        Self::description_u32(this, outer_count);
        Self::next_line(this);
        for _ in 0..outer_count {
            let outer_index = Decoder::consume_u32v_with_tracer(decoder, c"outer index".as_ptr(), this as *mut ITracer);
            Self::description_u32(this, outer_index);
            let inner_count =
                Decoder::consume_u32v_with_tracer(decoder, c" inner count".as_ptr(), this as *mut ITracer);
            Self::description_u32(this, inner_count);
            Self::next_line(this);
            for _ in 0..inner_count {
                let inner_index =
                    Decoder::consume_u32v_with_tracer(decoder, c"inner index".as_ptr(), this as *mut ITracer);
                Self::description_u32(this, inner_index);
                Self::description(this, c" ".as_ptr());
                consume_string_with_tracer(decoder, Utf8Variant::LossyUtf8, c"name".as_ptr(), this as *mut ITracer);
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
    pub unsafe fn name_type_name(name_type: u8) -> *const i8 {
        match name_type {
            // clang-format off
            0 /* kModuleCode */ => c"module".as_ptr(),
            1 /* kFunctionCode */ => c"function".as_ptr(),
            4 /* kTypeCode */ => c"type".as_ptr(),
            5 /* kTableCode */ => c"table".as_ptr(),
            6 /* kMemoryCode */ => c"memory".as_ptr(),
            7 /* kGlobalCode */ => c"global".as_ptr(),
            8 /* kElementSegmentCode */ => c"element segment".as_ptr(),
            9 /* kDataSegmentCode */ => c"data segment".as_ptr(),
            11 /* kTagCode */ => c"tag".as_ptr(),
            2 /* kLocalCode */ => c"local".as_ptr(),
            3 /* kLabelCode */ => c"label".as_ptr(),
            10 /* kFieldCode */ => c"field".as_ptr(),
            _ => c"unknown".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn pc_offset(this: *mut Self) -> u32 { (*this).total_bytes as u32 }

    #[inline]
    pub unsafe fn pc_offset_with_pc(this: *mut Self, pc: *const u8) -> u32 {
        rt::ptr_diff(pc, (*this).wire_bytes.start()) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HexDumpModuleDisVtable {
    pub type_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub import_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub imports_done: unsafe fn(*mut HexDumpModuleDis, *const WasmModule),
    pub table_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub memory_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub tag_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub global_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub start_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub element_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub data_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub string_offset: unsafe fn(*mut HexDumpModuleDis, u32),
    pub rec_group_offset: unsafe fn(*mut HexDumpModuleDis, u32, u32),
    pub bytes: unsafe fn(*mut HexDumpModuleDis, *const u8, u32),
    pub description: unsafe fn(*mut HexDumpModuleDis, *const i8),
    pub description_2: unsafe fn(*mut HexDumpModuleDis, *const i8, usize),
    pub description_3: unsafe fn(*mut HexDumpModuleDis, u32),
    pub description_4: unsafe fn(*mut HexDumpModuleDis, usize),
    pub description_5: unsafe fn(*mut HexDumpModuleDis, u32),
    pub description_6: unsafe fn(*mut HexDumpModuleDis, u32),
    pub description_7: unsafe fn(*mut HexDumpModuleDis, *const Signature<ValueType>),
    pub next_line: unsafe fn(*mut HexDumpModuleDis),
    pub next_line_if_full: unsafe fn(*mut HexDumpModuleDis),
    pub next_line_if_non_empty: unsafe fn(*mut HexDumpModuleDis),
    pub initializer_expression: unsafe fn(*mut HexDumpModuleDis, *const u8, *const u8, u32),
    pub function_body: unsafe fn(*mut HexDumpModuleDis, *const WasmFunction, *const u8),
    pub function_name: unsafe fn(*mut HexDumpModuleDis, u32),
    pub name_section: unsafe fn(*mut HexDumpModuleDis, *const u8, *const u8, u32),
    pub destroy: unsafe fn(*mut HexDumpModuleDis),
    pub delete: unsafe fn(*mut HexDumpModuleDis),
}

impl rt::Destroy for HexDumpModuleDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut HexDumpModuleDis) { HexDumpModuleDis::destroy(this) }
}

pub static HEX_DUMP_MODULE_DIS_VTABLE: rt::Const<(rt::VTable<HexDumpModuleDisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HexDumpModuleDisVtable {
            type_offset: HexDumpModuleDis::type_offset,
            import_offset: HexDumpModuleDis::import_offset,
            imports_done: HexDumpModuleDis::imports_done,
            table_offset: HexDumpModuleDis::table_offset,
            memory_offset: HexDumpModuleDis::memory_offset,
            tag_offset: HexDumpModuleDis::tag_offset,
            global_offset: HexDumpModuleDis::global_offset,
            start_offset: HexDumpModuleDis::start_offset,
            element_offset: HexDumpModuleDis::element_offset,
            data_offset: HexDumpModuleDis::data_offset,
            string_offset: HexDumpModuleDis::string_offset,
            rec_group_offset: HexDumpModuleDis::rec_group_offset,
            bytes: HexDumpModuleDis::bytes,
            description: HexDumpModuleDis::description,
            description_2: HexDumpModuleDis::description_with_length,
            description_3: HexDumpModuleDis::description_u32,
            description_4: HexDumpModuleDis::description_usize,
            description_5: |p0, p1| unsafe { HexDumpModuleDis::description_value_type(p0, rt::same_bytes(p1)) },
            description_6: |p0, p1| unsafe { HexDumpModuleDis::description_heap_type(p0, rt::same_bytes(p1)) },
            description_7: HexDumpModuleDis::description_function_sig,
            next_line: HexDumpModuleDis::next_line,
            next_line_if_full: HexDumpModuleDis::next_line_if_full,
            next_line_if_non_empty: HexDumpModuleDis::next_line_if_non_empty,
            initializer_expression: |p0, p1, p2, p3| unsafe {
                HexDumpModuleDis::initializer_expression(p0, p1, p2, rt::same_bytes(p3))
            },
            function_body: HexDumpModuleDis::function_body,
            function_name: HexDumpModuleDis::function_name,
            name_section: HexDumpModuleDis::name_section,
            destroy: HexDumpModuleDis::destroy,
            delete: |p0| unsafe {
                HexDumpModuleDis::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionStatistics {
    pub bucket_size: usize,
    pub buckets: VectorElementOfImplCorpusTypeAllocator,
    pub total_bytes: usize,
}

impl FunctionStatistics {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).buckets);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, bucket_size: usize, bucket_count: usize) {
        (*this).bucket_size = bucket_size;
        VectorElementOfImplCorpusTypeAllocator::construct(&raw mut (*this).buckets, bucket_count);
        (*this).total_bytes = 0;
    }

    #[inline]
    pub unsafe fn add_function(this: *mut Self, size: usize) {
        let mut index: usize = rt::div(size, (*this).bucket_size);
        index = VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).buckets).wrapping_sub(1).min(index);
        let p = VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).buckets, index);
        *p = (*p).wrapping_add(1);
        (*this).total_bytes = (*this).total_bytes.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn write_to(this: *mut Self, out: *mut basic_ostream) {
        let fct_count = accumulate(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut (*this).buckets),
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut (*this).buckets),
            0,
        ) as usize;
        if fct_count == 0 {
            print_str(out, c"No functions found in module.\n".as_ptr());
            return;
        }
        let max_w: i32 = rt::f64_to_i32(
            log10(
                (*this)
                    .bucket_size
                    .wrapping_mul(VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).buckets))
                    .wrapping_sub(1),
            ) + 1.0,
        );
        print_str(out, c"Function distribution:\n".as_ptr());
        let mut i: usize = 0;
        while i < VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).buckets) {
            let lower = i.wrapping_mul((*this).bucket_size);
            let upper = (i + 1).wrapping_mul((*this).bucket_size).wrapping_sub(1);
            let last = i + 1 == VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).buckets);
            print_str(basic_ostream::shl_usize(print___iom_t6(out, setw(max_w)), lower), c" - ".as_ptr());
            print_str(
                print_i8(
                    basic_ostream::shl_usize(print___iom_t6(out, setw(max_w)), upper),
                    if last { b'+' as i8 } else { b' ' as i8 },
                ),
                c" bytes: ".as_ptr(),
            );
            let count = *VectorElementOfImplCorpusTypeAllocator::index(&raw mut (*this).buckets, i);
            basic_ostream::shl_usize(print___iom_t6(out, setw(6)), count);
            let percent: f64 = 100.0 * count as f64 / fct_count as f64;
            print_str(
                basic_ostream::shl_f64(
                    print___iom_t5(
                        print___iom_t6(basic_ostream::shl_2(print_str(out, c"  (".as_ptr()), Some(fixed)), setw(4)),
                        setprecision_2(1),
                    ),
                    percent,
                ),
                c"%)\n".as_ptr(),
            );
            i += 1;
        }
        print_i8(basic_ostream::shl_usize(print_str(out, c"Total function count: ".as_ptr()), fct_count), b'\n' as i8);
        print_str(
            basic_ostream::shl_usize(
                print_str(out, c"Average size per function: ".as_ptr()),
                (*this).total_bytes / fct_count,
            ),
            c" bytes\n".as_ptr(),
        );
    }
}

impl rt::Destroy for FunctionStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionStatistics) { FunctionStatistics::destroy(this) }
}

//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConverter {
    pub allocator: AccountingAllocator,
    pub output: FormatConverterOutput,
    pub out: *mut basic_ostream,
    pub status: FormatConverterStatus,
    pub print_offsets: bool,
    pub raw_bytes: VectorWasmType,
    pub wire_bytes: ModuleWireBytes,
    pub module: shared_ptr<WasmModule>,
    pub offsets_provider: UniquePtrOffsetsProvider,
    pub names_provider: UniquePtrNamesProvider,
}

impl FormatConverter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrNamesProvider::destroy_2::<()>(&raw mut (*this).names_provider);
        UniquePtrOffsetsProvider::destroy::<(), (), ()>(&raw mut (*this).offsets_provider);
        <shared_ptr<WasmModule>>::destroy(&raw mut (*this).module);
        VectorWasmType::destroy(&raw mut (*this).raw_bytes);
        FormatConverterOutput::destroy(&raw mut (*this).output);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormatConverterStatus {
    NotReady,
    IoInitialized,
    ModuleReady,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParseLiteralResult {
    Success,
    TryNext,
    EOF,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConverterOutput {
    pub filestream: optional_2<basic_ofstream, OptionalMoveBaseOfstream>,
    pub mode: FormatConverterOutputMode,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormatConverterOutputMode {
    File,
    Stdout,
    Error,
}

impl FormatConverterOutput {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut filename: *const i8) {
        optional_2::<basic_ofstream, OptionalMoveBaseOfstream>::construct(&raw mut (*this).filestream);
        if strcmp(filename, c"-".as_ptr()) == 0 {
            (*this).mode = FormatConverterOutputMode::Stdout;
        } else {
            (*this).mode = FormatConverterOutputMode::File;
            optional_2::<basic_ofstream, OptionalMoveBaseOfstream>::emplace_0::<*const i8, u32, *const i8, u32>(
                &raw mut (*this).filestream,
                &raw mut filename,
                &mut (ios_base::OUT | ios_base::BINARY),
            );
            if !basic_ofstream::is_open(optional_2::<basic_ofstream, OptionalMoveBaseOfstream>::arrow_mut(
                &raw mut (*this).filestream,
            )) {
                print_str(
                    print_str(print_str(cerr.p(), c"Failed to open ".as_ptr()), filename),
                    c" for writing!\n".as_ptr(),
                );
                (*this).mode = FormatConverterOutputMode::Error;
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if matches!((*this).mode, FormatConverterOutputMode::File) {
            basic_ofstream::close(optional_2::<basic_ofstream, OptionalMoveBaseOfstream>::arrow_mut(
                &raw mut (*this).filestream,
            ));
        }
        optional_2::<basic_ofstream, OptionalMoveBaseOfstream>::destroy(&raw mut (*this).filestream);
    }

    #[inline]
    pub unsafe fn ok(this: *mut Self) -> bool { !matches!((*this).mode, FormatConverterOutputMode::Error) }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut basic_ostream {
        if matches!((*this).mode, FormatConverterOutputMode::File) {
            optional_2::<basic_ofstream, OptionalMoveBaseOfstream>::value_mut_2(&raw mut (*this).filestream)
                as *mut basic_ostream
        } else {
            cout.p()
        }
    }
}

impl FormatConverter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input: *const i8, output: *const i8, print_offsets: bool) {
        AccountingAllocator::construct(&raw mut (*this).allocator);
        FormatConverterOutput::construct(&raw mut (*this).output, output);
        (*this).out = FormatConverterOutput::get(&raw mut (*this).output);
        (*this).status = FormatConverterStatus::NotReady;
        (*this).print_offsets = print_offsets;
        (*this).raw_bytes = VectorWasmType::new();
        (*this).wire_bytes = ModuleWireBytes::new(ConstVector::<u8>::new());
        (*this).module = <shared_ptr<WasmModule>>::new();
        (*this).offsets_provider = UniquePtrOffsetsProvider::new();
        (*this).names_provider = UniquePtrNamesProvider::new();
        if !FormatConverterOutput::ok(&raw mut (*this).output) {
            return;
        }
        if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), input, rt::zeroed!(allocator<i8>));
            !Self::load_file(this, t.live())
        } {
            return;
        }
        (*this).wire_bytes = ModuleWireBytes::new(Self::raw_bytes(this));
        (*this).status = FormatConverterStatus::IoInitialized;
        UniquePtrOffsetsProvider::assign_move::<(), ()>(
            &raw mut (*this).offsets_provider,
            &mut rt::scoped(allocate_offsets_provider()).0,
        );
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module_for_disassembler(
                Self::raw_bytes(this),
                (*this).offsets_provider.get() as *mut ITracer
            )
        );
        if Result::<shared_ptr<WasmModule>>::failed(result) {
            let error = Result::<shared_ptr<WasmModule>>::error(result);
            print_str(
                basic_ostream::shl_u32(
                    print_str(
                        print_string(print_str(cerr.p(), c"Decoding error: ".as_ptr()), WasmError::message(error)),
                        c" at offset ".as_ptr(),
                    ),
                    WasmError::offset(error),
                ),
                c"\n".as_ptr(),
            );
            return;
        }
        (*this).status = FormatConverterStatus::ModuleReady;
        <shared_ptr<WasmModule>>::assign(&raw mut (*this).module, *Result::<shared_ptr<WasmModule>>::value(result));
        UniquePtrNamesProvider::assign_move_unique_ptr_move(
            &raw mut (*this).names_provider,
            &mut rt::scoped(make_unique_names_provider((*this).module.get(), Self::raw_bytes(this))).0,
        );
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> FormatConverterStatus { (*this).status }

    #[inline]
    pub unsafe fn list_functions(this: *mut Self) {
        let m = Self::module(this);
        let num_functions = VectorWasmFunction::size(&raw const (*m).functions) as u32;
        let small_function_percentage =
            AtomicBasePerThreadSynchState::to_u32(&raw const (*(*this).module.arrow()).num_small_functions.base.base)
                as f64
                * 100.0
                / (*(*this).module.arrow()).num_declared_functions as f64;
        print_str(
            basic_ostream::shl_f64(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            basic_ostream::shl_u32(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str((*this).out, c"There are ".as_ptr()),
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
            rt::object!(sb = StringBuilder::construct());
            NamesProvider::print_function_name(
                Self::names(this),
                sb,
                i,
                FunctionNamesBehavior::WasmInternal,
                IndexAsComment::DontPrintIndex,
            );
            if StringBuilder::length(sb) == 0 {
                continue;
            }
            rt::object!(
                basic_string<i8>,
                name = <basic_string<i8>>::construct_with_s_and_n(
                    StringBuilder::start(sb),
                    StringBuilder::length(sb),
                    rt::zeroed!(allocator<i8>)
                )
            );
            print_str(
                print_string(print_str(basic_ostream::shl_u32((*this).out, i), c" ".as_ptr()), name),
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
    pub unsafe fn sort_and_print_sig_uses(
        this: *mut Self,
        uses: *mut MapU32U32,
        module: *const WasmModule,
        kind: *const i8,
    ) {
        rt::object!(
            VectorU32PairAllocatorU32,
            sig_uses_vector = VectorU32PairAllocatorU32::construct_with_first_first_2::<
                __map_iterator<TreeIteratorU32U32>,
                TreeIteratorU32U32,
            >(MapU32U32::begin_2(uses), MapU32U32::end_2(uses))
        );
        sort_with_comp::<
            WrapIterU32PairPtr_7,
            Option<unsafe fn(usize, usize) -> bool>,
            *mut pair<u32, u32>,
            (),
            __unwrap_iter_impl<WrapIterU32PairPtr_7>,
        >(
            VectorU32PairAllocatorU32::begin(sig_uses_vector),
            VectorU32PairAllocatorU32::end(sig_uses_vector),
            Some(Self::sig_uses_vector_comparison_plain),
        );
        basic_ostream::shl(
            print_str(
                print_str(
                    basic_ostream::shl_usize((*this).out, VectorU32PairAllocatorU32::size(sig_uses_vector)),
                    c" different signatures get used by ".as_ptr(),
                ),
                kind,
            ),
            Some(endl),
        );
        for sig_use in rt::values(
            VectorU32PairAllocatorU32::begin(sig_uses_vector).__i,
            VectorU32PairAllocatorU32::end(sig_uses_vector).__i,
        ) {
            let sig_index = sig_use.first;
            let use_count = sig_use.second;
            let sig = WasmModule::signature(module, ModuleTypeIndex { base: TypeIndex { index: sig_index } });
            basic_ostream::shl(
                print_function_sig(
                    print_str(
                        print_str(print_str(basic_ostream::shl_u32((*this).out, use_count), c" ".as_ptr()), kind),
                        c" use the signature ".as_ptr(),
                    ),
                    sig,
                ),
                Some(endl),
            );
        }
    }

    #[inline]
    pub unsafe fn list_signatures(this: *mut Self) {
        let m = Self::module(this);
        let num_functions = VectorWasmFunction::size(&raw const (*m).functions) as u32;
        rt::object!(sig_uses = MapU32U32::construct());
        rt::object!(export_sig_uses = MapU32U32::construct());
        for i in 0..num_functions {
            let f = VectorWasmFunction::index_const(&raw const (*m).functions, i as usize);
            let p = MapU32U32::index_5(sig_uses, &raw const (*f).sig_index.base.index);
            *p = (*p).wrapping_add(1);
            if (*f).exported {
                let p_2 = MapU32U32::index_5(export_sig_uses, &raw const (*f).sig_index.base.index);
                *p_2 = (*p_2).wrapping_add(1);
            }
        }
        {
            rt::temp!(t, MapU32U32);
            MapU32U32::construct_copy_map(t.p(), sig_uses);
            Self::sort_and_print_sig_uses(this, t.live(), m, c"functions".as_ptr());
        }
        basic_ostream::shl((*this).out, Some(endl));
        {
            rt::temp!(t, MapU32U32);
            MapU32U32::construct_copy_map(t.p(), export_sig_uses);
            Self::sort_and_print_sig_uses(this, t.live(), m, c"exported functions".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn section_stats(this: *mut Self) {
        rt::object!(decoder = Decoder::construct(Self::raw_bytes(this), 0));
        Decoder::consume_bytes(decoder, Self::MODULE_HEADER_SIZE as u32, c"module header".as_ptr());
        let module_size = Self::raw_bytes(this).size() as u32;
        let digits = get_num_digits(module_size);
        let min_name_length: usize = 8;
        // 18 = kMinNameLength + strlen(" section: ").
        print_str(basic_ostream::shl_2(print___iom_t6((*this).out, setw(18)), Some(left)), c"Module size: ".as_ptr());
        print_str(
            basic_ostream::shl_u32(
                basic_ostream::shl_2(print___iom_t6((*this).out, setw(digits)), Some(right)),
                module_size,
            ),
            c" bytes\n".as_ptr(),
        );
        let mut it = WasmSectionIterator::new(decoder, *NO_TRACE.p());
        while WasmSectionIterator::more(&raw const it) {
            let name = section_name(WasmSectionIterator::section_code(&raw const it));
            let mut name_len: usize = rt::strlen(name);
            print_str(
                print_str((*this).out, section_name(WasmSectionIterator::section_code(&raw const it))),
                c" section: ".as_ptr(),
            );
            while name_len < min_name_length {
                print_str((*this).out, c" ".as_ptr());
                name_len += 1;
            }
            let length = WasmSectionIterator::section_length(&raw const it);
            print_str(
                basic_ostream::shl_u32(
                    print___iom_t6((*this).out, setw(if name_len > min_name_length { 0 } else { digits })),
                    length,
                ),
                c" bytes / ".as_ptr(),
            );
            basic_ostream::shl_f64(
                print___iom_t6(
                    print___iom_t5(basic_ostream::shl_2((*this).out, Some(fixed)), setprecision_2(1)),
                    setw(4),
                ),
                100.0 * length as f64 / module_size as f64,
            );
            print_str((*this).out, c"% of total\n".as_ptr());
            WasmSectionIterator::advance(&raw mut it, true);
        }
    }

    #[inline]
    pub unsafe fn strip(this: *mut Self) {
        rt::object!(decoder = Decoder::construct(Self::raw_bytes(this), 0));
        basic_ostream::write((*this).out, Decoder::pc(decoder) as *const i8, Self::MODULE_HEADER_SIZE as isize);
        Decoder::consume_bytes(decoder, Self::MODULE_HEADER_SIZE as u32, c"skip".as_ptr());
        let mut it = WasmSectionIterator::new(decoder, *NO_TRACE.p());
        while WasmSectionIterator::more(&raw const it) {
            'next: {
                if WasmSectionIterator::section_code(&raw const it) == NAME_SECTION_CODE {
                    break 'next;
                }
                basic_ostream::write(
                    (*this).out,
                    WasmSectionIterator::section_start(&raw const it) as *const i8,
                    WasmSectionIterator::section_length(&raw const it) as isize,
                );
            }
            WasmSectionIterator::advance(&raw mut it, true);
        }
    }

    #[inline]
    pub unsafe fn instruction_stats(this: *mut Self) {
        rt::object!(zone = Zone::construct(&raw mut (*this).allocator, c"disassembler".as_ptr()));
        rt::object!(stats = InstructionStatistics::construct());
        let mut i = (*Self::module(this)).num_imported_functions;
        while (i as usize) < VectorWasmFunction::size(&raw const (*Self::module(this)).functions) {
            {
                let func = VectorWasmFunction::index_const(&raw const (*Self::module(this)).functions, i as usize);
                let mut detected = WasmDetectedFeatures::new();
                let code = (*this).wire_bytes.get_function_bytes(func);
                rt::object!(
                    d = ExtendedFunctionDis::construct(
                        zone,
                        Self::module(this),
                        i,
                        &raw mut detected,
                        (*func).sig,
                        code.begin(),
                        code.end(),
                        (*func).code.offset(),
                        (*this).wire_bytes,
                        Self::names(this)
                    )
                );
                ExtendedFunctionDis::collect_instruction_stats(d, stats);
                InstructionStatistics::record_code_size(stats, code.size());
            }
            i = i.wrapping_add(1);
        }
        InstructionStatistics::write_to(stats, (*this).out);
    }

    #[inline]
    pub unsafe fn function_stats(this: *mut Self, bucket_size: usize, bucket_count: usize) {
        rt::object!(stats = FunctionStatistics::construct(bucket_size, bucket_count));
        let mut i = (*Self::module(this)).num_imported_functions;
        while (i as usize) < VectorWasmFunction::size(&raw const (*Self::module(this)).functions) {
            let func = VectorWasmFunction::index_const(&raw const (*Self::module(this)).functions, i as usize);
            FunctionStatistics::add_function(stats, (*this).wire_bytes.get_function_bytes(func).size());
            i = i.wrapping_add(1);
        }
        FunctionStatistics::write_to(stats, (*this).out);
    }

    #[inline]
    pub unsafe fn type_stats(this: *mut Self) {
        let count = TypeStatsClosure { _empty: 0 };
        let num_types = VectorTypeDefinition::size(&raw const (*Self::module(this)).types) as u32;
        let mut num_structs: u32 = 0;
        let mut num_arrays: u32 = 0;
        let mut num_funcs: u32 = 0;
        let mut num_conts: u32 = 0;
        let mut num_has_descriptor: u32 = 0;
        let mut num_is_descriptor: u32 = 0;
        let mut num_with_super: u32 = 0;
        let mut num_final: u32 = 0;
        let mut num_shared: u32 = 0;
        rt::scoped!(VectorU32Allocator, field_counts = VectorU32Allocator::new());
        rt::scoped!(VectorU32Allocator, params = VectorU32Allocator::new());
        rt::scoped!(VectorU32Allocator, results = VectorU32Allocator::new());
        rt::scoped!(VectorU32Allocator, depths = VectorU32Allocator::new());
        let range = &raw const (*Self::module(this)).types;
        for type_ in rt::each(VectorTypeDefinition::begin_const(range).__i, VectorTypeDefinition::end_const(range).__i)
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
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*type_).is_shared) {
                num_shared = num_shared.wrapping_add(1);
            }
            TypeStatsClosure::call(&raw const count, (*type_).subtyping_depth as u32, &raw mut depths);
            match (*type_).kind {
                TypeDefinition::FUNCTION => {
                    num_funcs = num_funcs.wrapping_add(1);
                    TypeStatsClosure::call(
                        &raw const count,
                        Signature::<ValueType>::parameter_count((*type_).function_sig) as u32,
                        &raw mut params,
                    );
                    TypeStatsClosure::call(
                        &raw const count,
                        Signature::<ValueType>::return_count((*type_).function_sig) as u32,
                        &raw mut results,
                    );
                }
                TypeDefinition::STRUCT => {
                    num_structs = num_structs.wrapping_add(1);
                    TypeStatsClosure::call(
                        &raw const count,
                        StructTypeBase::field_count(*(*type_).struct_type() as *const StructTypeBase),
                        &raw mut field_counts,
                    );
                }
                TypeDefinition::ARRAY => {
                    num_arrays = num_arrays.wrapping_add(1);
                }
                TypeDefinition::CONT => {
                    num_conts = num_conts.wrapping_add(1);
                }
                _ => {}
            }
        }
        print_str(basic_ostream::shl_u32((*this).out, num_types), c" types\n".as_ptr());
        print_str(basic_ostream::shl_u32((*this).out, num_final), c" types are final\n".as_ptr());
        print_str(basic_ostream::shl_u32((*this).out, num_shared), c" types are shared\n".as_ptr());
        print_str(basic_ostream::shl_u32((*this).out, num_has_descriptor), c" types have a descriptor\n".as_ptr());
        print_str(basic_ostream::shl_u32((*this).out, num_is_descriptor), c" types are descriptors\n".as_ptr());
        print_str(
            basic_ostream::shl_u32(print_str((*this).out, c"\n".as_ptr()), num_with_super),
            c" types have a supertype:\n".as_ptr(),
        );
        let mut i: usize = 1;
        while i < VectorU32Allocator::size(&raw const depths) {
            'next: {
                let count_2 = *VectorU32Allocator::index(&raw mut depths, i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            basic_ostream::shl_u32(print_str((*this).out, c" - ".as_ptr()), count_2),
                            c" types have subtyping depth ".as_ptr(),
                        ),
                        i,
                    ),
                    c"\n".as_ptr(),
                );
            }
            i += 1;
        }
        print_str(
            basic_ostream::shl_u32(print_str((*this).out, c"\n".as_ptr()), num_arrays),
            c" array types\n".as_ptr(),
        );
        print_str(
            basic_ostream::shl_u32(print_str((*this).out, c"\n".as_ptr()), num_conts),
            c" continuation types\n".as_ptr(),
        );
        print_str(
            basic_ostream::shl_u32(print_str((*this).out, c"\n".as_ptr()), num_structs),
            c" struct types, field count distribution:\n".as_ptr(),
        );
        let mut i: usize = 0;
        while i < VectorU32Allocator::size(&raw const field_counts) {
            'next: {
                let count_2 = *VectorU32Allocator::index(&raw mut field_counts, i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            basic_ostream::shl_u32(print_str((*this).out, c" - ".as_ptr()), count_2),
                            c" structs have ".as_ptr(),
                        ),
                        i,
                    ),
                    c" fields\n".as_ptr(),
                );
            }
            i += 1;
        }
        print_str(
            basic_ostream::shl_u32(print_str((*this).out, c"\n".as_ptr()), num_funcs),
            c" function types, signature distribution:\n".as_ptr(),
        );
        let mut i: usize = 0;
        while i < VectorU32Allocator::size(&raw const params) {
            'next: {
                let count_2 = *VectorU32Allocator::index(&raw mut params, i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            basic_ostream::shl_u32(print_str((*this).out, c" - ".as_ptr()), count_2),
                            c" functions have ".as_ptr(),
                        ),
                        i,
                    ),
                    c" parameters\n".as_ptr(),
                );
            }
            i += 1;
        }
        print_str((*this).out, c"\n".as_ptr());
        let mut i: usize = 0;
        while i < VectorU32Allocator::size(&raw const results) {
            'next: {
                let count_2 = *VectorU32Allocator::index(&raw mut results, i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            basic_ostream::shl_u32(print_str((*this).out, c" - ".as_ptr()), count_2),
                            c" functions have ".as_ptr(),
                        ),
                        i,
                    ),
                    c" results\n".as_ptr(),
                );
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeStatsClosure {
    pub _empty: u8,
}

impl TypeStatsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u32, list: *mut VectorU32Allocator) {
        if VectorU32Allocator::size(list) <= value as usize {
            VectorU32Allocator::resize_with_x(list, value.wrapping_add(1) as usize, &0);
        }
        let p = VectorU32Allocator::index(list, value as usize);
        *p = (*p).wrapping_add(1);
    }
}

impl FormatConverter {
    #[inline]
    pub unsafe fn disassemble_function(this: *mut Self, func_index: u32, mode: OutputMode) {
        rt::object!(sb = MultiLineStringBuilder::construct());
        if func_index as usize >= VectorWasmFunction::size(&raw const (*Self::module(this)).functions) {
            shl(sb as *mut StringBuilder, c"Invalid function index!\n".as_ptr());
            return;
        }
        if func_index < (*Self::module(this)).num_imported_functions {
            shl(sb as *mut StringBuilder, c"Can't disassemble imported functions!\n".as_ptr());
            return;
        }
        let func = VectorWasmFunction::index_const(&raw const (*Self::module(this)).functions, func_index as usize);
        rt::object!(zone = Zone::construct(&raw mut (*this).allocator, c"disassembler".as_ptr()));
        let mut detected = WasmDetectedFeatures::new();
        let code = (*this).wire_bytes.get_function_bytes(func);
        rt::object!(
            d = ExtendedFunctionDis::construct(
                zone,
                Self::module(this),
                func_index,
                &raw mut detected,
                (*func).sig,
                code.begin(),
                code.end(),
                (*func).code.offset(),
                (*this).wire_bytes,
                Self::names(this)
            )
        );
        MultiLineStringBuilder::set_current_line_bytecode_offset(sb, (*func).code.offset());
        if matches!(mode, OutputMode::Wat) {
            FunctionBodyDisassembler::decode_as_wat(
                d as *mut FunctionBodyDisassembler,
                sb,
                Indentation::new(0, 1),
                FunctionHeader::PrintHeader,
                std::ptr::null_mut::<u32>(),
            );
        } else if matches!(mode, OutputMode::HexDump) {
            ExtendedFunctionDis::hex_dump(d, sb, FunctionHeader::PrintHeader);
        }
        // Print any types that were used by the function.
        MultiLineStringBuilder::next_line(sb, 0);
        // If we ever want to support disassembling more than one function, we
        // should find a way to reuse the {offsets_provider} (which is currently
        // consumed and released by the {ModuleDisassembler}).
        rt::object!(
            md = ModuleDisassembler::construct(
                sb,
                Self::module(this),
                Self::names(this),
                (*this).wire_bytes,
                &raw mut (*this).allocator,
                UniquePtrOffsetsProvider::new_move(&raw mut (*this).offsets_provider),
                std::ptr::null_mut::<VectorI32Allocator>()
            )
        );
        let range = FunctionBodyDisassembler::used_types(d as *mut FunctionBodyDisassembler);
        let mut begin = SetU32Allocator::begin_2(range);
        let end = SetU32Allocator::end_2(range);
        while tree::ne_tree_const_iterator::<u32, __tree_node_2<u32>>(begin, end) {
            let type_index = *TreeConstIteratorU32::deref::<u32>(&raw const begin);
            ModuleDisassembler::print_type_definition(
                md,
                type_index,
                Indentation::new(0, 1),
                IndexAsComment::IndexAsComment,
            );
            TreeConstIteratorU32::inc(&raw mut begin);
        }
        MultiLineStringBuilder::write_to(
            sb,
            (*this).out,
            (*this).print_offsets,
            std::ptr::null_mut::<VectorU32Allocator>(),
        );
    }

    #[inline]
    pub unsafe fn wat_for_module(this: *mut Self) {
        rt::object!(sb = MultiLineStringBuilder::construct());
        rt::object!(
            md = ModuleDisassembler::construct(
                sb,
                Self::module(this),
                Self::names(this),
                (*this).wire_bytes,
                &raw mut (*this).allocator,
                UniquePtrOffsetsProvider::new_move(&raw mut (*this).offsets_provider),
                std::ptr::null_mut::<VectorI32Allocator>()
            )
        );
        // 100 GB is an approximation of "unlimited".
        let max_mb: usize = 100_000;
        ModuleDisassembler::print_module(md, Indentation::new(0, 2), max_mb);
        MultiLineStringBuilder::write_to(
            sb,
            (*this).out,
            (*this).print_offsets,
            std::ptr::null_mut::<VectorU32Allocator>(),
        );
    }

    #[inline]
    pub unsafe fn hexdump_for_module(this: *mut Self) {
        rt::object!(sb = MultiLineStringBuilder::construct());
        rt::object!(
            md = HexDumpModuleDis::construct(
                sb,
                Self::module(this),
                Self::names(this),
                (*this).wire_bytes,
                &raw mut (*this).allocator
            )
        );
        HexDumpModuleDis::print_module(md);
        MultiLineStringBuilder::write_to(
            sb,
            (*this).out,
            (*this).print_offsets,
            std::ptr::null_mut::<VectorU32Allocator>(),
        );
    }

    #[inline]
    pub unsafe fn mjsunit(this: *mut Self) {
        rt::object!(sb = MultiLineStringBuilder::construct());
        rt::object!(
            md = MjsunitModuleDis::construct(
                sb,
                Self::module(this),
                Self::names(this),
                (*this).wire_bytes,
                &raw mut (*this).allocator,
                false
            )
        );
        MjsunitModuleDis::print_module(md, basic_string_view::<i8, CharTraitsI8>::new(), true);
        // Printing offsets into mjsunit test cases is not (yet?) supported:
        // the MultiLineStringBuilder doesn't know how to emit them in a
        // JS-compatible way, so the MjsunitModuleDis doesn't even collect them.
        let offsets = false;
        MultiLineStringBuilder::write_to(sb, (*this).out, offsets, std::ptr::null_mut::<VectorU32Allocator>());
    }

    pub const MODULE_HEADER_SIZE: i32 = 8;

    #[inline]
    pub unsafe fn load_file(this: *mut Self, path: *mut basic_string<i8>) -> bool {
        if eq_str(path, c"-".as_ptr()) {
            return Self::load_file_from_stream(this, cin.p());
        }
        rt::object!(input = basic_ifstream::construct_with_s_string(path, ios_base::BINARY));
        if !basic_ifstream::is_open(input) {
            print_str(print_string(print_str(cerr.p(), c"Failed to open ".as_ptr()), path), c"!\n".as_ptr());
            return false;
        }
        Self::load_file_from_stream(this, input as *mut basic_istream)
    }

    #[inline]
    pub unsafe fn load_file_from_stream(this: *mut Self, input: *mut basic_istream) -> bool {
        let c0 = basic_istream::get(input);
        let c1 = basic_istream::get(input);
        let c2 = basic_istream::get(input);
        let c3 = basic_istream::peek(input);
        basic_istream::putback(input, c2 as i8);
        basic_istream::putback(input, c1 as i8);
        basic_istream::putback(input, c0 as i8);
        if c0 == 0 && c1 == b'a' as i32 && c2 == b's' as i32 && c3 == b'm' as i32 {
            // Wasm binary module.
            {
                rt::temp!(t, VectorWasmType);
                VectorWasmType::construct_with_first(
                    t.p(),
                    istreambuf_iterator::from_istream(input),
                    istreambuf_iterator::new(),
                );
                VectorWasmType::assign_move(&raw mut (*this).raw_bytes, t.live());
            }
            return true;
        }
        loop {
            let result = Self::try_parse_literal(this, input, &raw mut (*this).raw_bytes);
            if matches!(result, ParseLiteralResult::Success) {
                return true;
            }
            if matches!(result, ParseLiteralResult::EOF) {
                break;
            }
            VectorWasmType::clear(&raw mut (*this).raw_bytes);
        }
        print_str(cerr.p(), c"That's not a Wasm module!\n".as_ptr());
        false
    }

    #[inline]
    pub unsafe fn is_whitespace(this: *mut Self, c: i32) -> bool {
        c == b' ' as i32 || c == 9 || c == b'\n' as i32 || c == 13 || c == 11
    }

    /// Attempts to read a module in "array literal" syntax:
    /// - Bytes must be separated by ',', may be specified in decimal or hex.
    /// - The whole module must be enclosed in '[]', anything outside these
    ///   braces is ignored.
    /// - Whitespace, line comments, and block comments are ignored.
    /// So in particular, this can consume what --full-hexdump produces.
    #[inline]
    pub unsafe fn try_parse_literal(
        this: *mut Self,
        input: *mut basic_istream,
        output_bytes: *mut VectorWasmType,
    ) -> ParseLiteralResult {
        let mut c = basic_istream::get(input);
        // Skip anything before the first opening '['.
        while c != b'[' as i32 && c != -1 {
            c = basic_istream::get(input);
        }
        let mut state = TryParseLiteralState::BeforeValue;
        let mut value: i32 = 0;
        loop {
            c = basic_istream::get(input);
            // Skip whitespace, except inside values.
            if (state as i32) < TryParseLiteralState::Decimal as i32 {
                while Self::is_whitespace(this, c) {
                    c = basic_istream::get(input);
                }
            }
            // End of file before ']' is unexpected = invalid.
            if c == -1 {
                return ParseLiteralResult::EOF;
            }
            // Skip comments.
            if c == b'/' as i32 && basic_istream::peek(input) == b'/' as i32 {
                // Line comment. Skip until '\n'.
                loop {
                    c = basic_istream::get(input);
                    if !(c != b'\n' as i32 && c != -1) {
                        break;
                    }
                }
                continue;
            }
            if c == b'/' as i32 && basic_istream::peek(input) == b'*' as i32 {
                // Block comment. Skip until "*/".
                basic_istream::get(input); // Consume '*' of opening "/*".
                loop {
                    c = basic_istream::get(input);
                    if c == b'*' as i32 && basic_istream::peek(input) == b'/' as i32 {
                        basic_istream::get(input); // Consume '/'.
                        break;
                    }
                    if c == -1 {
                        break;
                    }
                }
                continue;
            }
            if matches!(state, TryParseLiteralState::BeforeValue) {
                if c == b'0' as i32
                    && (basic_istream::peek(input) == b'x' as i32 || basic_istream::peek(input) == b'X' as i32)
                {
                    basic_istream::get(input); // Consume the 'x'.
                    state = TryParseLiteralState::Hex;
                    continue;
                }
                if c >= b'0' as i32 && c <= b'9' as i32 {
                    state = TryParseLiteralState::Decimal;
                    // Fall through to handling Decimal below.
                } else if c == b']' as i32 {
                    return if VectorWasmType::size(output_bytes) > 8 {
                        ParseLiteralResult::Success
                    } else {
                        ParseLiteralResult::TryNext
                    };
                } else {
                    return if c == -1 { ParseLiteralResult::EOF } else { ParseLiteralResult::TryNext };
                }
            }
            if c == b',' as i32 {
                VectorWasmType::push_back_move_move_4(output_bytes, value as u8);
                state = TryParseLiteralState::BeforeValue;
                value = 0;
                continue;
            }
            if c == b']' as i32 {
                VectorWasmType::push_back_move_move_4(output_bytes, value as u8);
                return if VectorWasmType::size(output_bytes) > 8 {
                    ParseLiteralResult::Success
                } else {
                    ParseLiteralResult::TryNext
                };
            }
            if matches!(state, TryParseLiteralState::AfterValue) {
                // Didn't take the ',' or ']' paths above, anything else is invalid.
                return if c == -1 { ParseLiteralResult::EOF } else { ParseLiteralResult::TryNext };
            }
            if Self::is_whitespace(this, c) {
                state = TryParseLiteralState::AfterValue;
                continue;
            }
            let v: i32 = if c >= b'0' as i32 && c <= b'9' as i32 {
                c - b'0' as i32
            } else if matches!(state, TryParseLiteralState::Hex)
                && (c | 0x20) >= b'a' as i32
                && (c | 0x20) <= b'f' as i32
            {
                // Setting the "0x20" bit maps uppercase onto lowercase letters.
                (c | 0x20).wrapping_sub(b'a' as i32).wrapping_add(10)
            } else {
                return if c == -1 { ParseLiteralResult::EOF } else { ParseLiteralResult::TryNext };
            };
            value = value.wrapping_mul(state as i32).wrapping_add(v);
            if value > 0xFF {
                return ParseLiteralResult::TryNext;
            }
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TryParseLiteralState {
    BeforeValue = 0,
    AfterValue = 1,
    Decimal = 10,
    Hex = 16,
}

impl FormatConverter {
    #[inline]
    pub unsafe fn raw_bytes(this: *const Self) -> ConstVector<u8> {
        vector_of_2::<*const VectorWasmType, ConstVector<u8>, *const u8, VectorWasmType>(&raw const (*this).raw_bytes)
    }

    #[inline]
    pub unsafe fn module(this: *mut Self) -> *const WasmModule { (*this).module.get() }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut NamesProvider { (*this).names_provider.get() }
}

impl rt::Destroy for FormatConverter {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormatConverter) { FormatConverter::destroy(this) }
}

impl DumpingModuleDecoder {
    pub unsafe fn construct(this: *mut Self, wire_bytes: ModuleWireBytes, module_dis: *mut HexDumpModuleDis) {
        (*this).base.base.vptr = &raw const DUMPING_MODULE_DECODER_VTABLE.0.0.slots as *const rt::Table;
        ModuleDecoderImpl::construct(
            this as *mut ModuleDecoderImpl,
            WasmEnabledFeatures::all(),
            wire_bytes.module_bytes(),
            &raw mut (*this).unused_detected_features,
            module_dis as *mut ITracer,
        );
        (*this).base.base.vptr = &raw const DUMPING_MODULE_DECODER_VTABLE.0.0.slots as *const rt::Table;
        (*this).unused_detected_features = WasmDetectedFeatures::new();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Unset,
    Help,
    ListFunctions,
    ListSignatures,
    SectionStats,
    InstructionStats,
    FunctionStats,
    TypeStats,
    FullWat,
    FullHexdump,
    Mjsunit,
    SingleWat,
    SingleHexdump,
    Strip,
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
            action: Action::Unset,
            func_index: -1,
            offsets: false,
            fct_bucket_size: 100,
            fct_bucket_count: 20,
        }
    }
}

pub unsafe fn parse_int(s: *mut i8, out: *mut i32) -> bool {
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

pub unsafe fn parse_options(argc: i32, argv: *mut *mut i8, options: *mut Options) -> i32 {
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(*argv.offset(i as isize), c"--help".as_ptr()) == 0
            || strcmp(*argv.offset(i as isize), c"-h".as_ptr()) == 0
            || strcmp(*argv.offset(i as isize), c"help".as_ptr()) == 0
        {
            (*options).action = Action::Help;
        } else if strcmp(*argv.offset(i as isize), c"--list-functions".as_ptr()) == 0 {
            (*options).action = Action::ListFunctions;
        } else if strcmp(*argv.offset(i as isize), c"--list-signatures".as_ptr()) == 0 {
            (*options).action = Action::ListSignatures;
        } else if strcmp(*argv.offset(i as isize), c"--section-stats".as_ptr()) == 0 {
            (*options).action = Action::SectionStats;
        } else if strcmp(*argv.offset(i as isize), c"--instruction-stats".as_ptr()) == 0 {
            (*options).action = Action::InstructionStats;
        } else if strcmp(*argv.offset(i as isize), c"--function-stats".as_ptr()) == 0 {
            (*options).action = Action::FunctionStats;
            if i < argc - 1 && parse_int(*argv.offset((i + 1) as isize), &raw mut (*options).fct_bucket_size) {
                i += 1;
                if (*options).fct_bucket_size <= 0 {
                    print_str(
                        cerr.p(),
                        c"invalid argument for --function-stats: bucket size may not be negative\n".as_ptr(),
                    );
                    return print_help(argv);
                }
            }
            if i < argc - 1 && parse_int(*argv.offset((i + 1) as isize), &raw mut (*options).fct_bucket_count) {
                i += 1;
                if (*options).fct_bucket_count <= 0 {
                    print_str(
                        cerr.p(),
                        c"invalid argument for --function-stats: bucket count may not be negative\n".as_ptr(),
                    );
                    return print_help(argv);
                }
            }
        } else if strcmp(*argv.offset(i as isize), c"--type-stats".as_ptr()) == 0 {
            (*options).action = Action::TypeStats;
        } else if strcmp(*argv.offset(i as isize), c"--full-wat".as_ptr()) == 0 {
            (*options).action = Action::FullWat;
        } else if strcmp(*argv.offset(i as isize), c"--full-hexdump".as_ptr()) == 0 {
            (*options).action = Action::FullHexdump;
        } else if strcmp(*argv.offset(i as isize), c"--mjsunit".as_ptr()) == 0 {
            (*options).action = Action::Mjsunit;
        } else if strcmp(*argv.offset(i as isize), c"--single-wat".as_ptr()) == 0 {
            (*options).action = Action::SingleWat;
            if i == argc - 1
                || !parse_int(
                    *argv.offset({
                        i = i.wrapping_add(1);
                        i
                    } as isize),
                    &raw mut (*options).func_index,
                )
            {
                return print_help(argv);
            }
        } else if strncmp(*argv.offset(i as isize), c"--single-wat=".as_ptr(), 13) == 0 {
            (*options).action = Action::SingleWat;
            if !parse_int((*argv.offset(i as isize)).add(13), &raw mut (*options).func_index) {
                return print_help(argv);
            }
        } else if strcmp(*argv.offset(i as isize), c"--single-hexdump".as_ptr()) == 0 {
            (*options).action = Action::SingleHexdump;
            if i == argc - 1
                || !parse_int(
                    *argv.offset({
                        i = i.wrapping_add(1);
                        i
                    } as isize),
                    &raw mut (*options).func_index,
                )
            {
                return print_help(argv);
            }
        } else if strncmp(*argv.offset(i as isize), c"--single-hexdump=".as_ptr(), 17) == 0 {
            if !parse_int((*argv.offset(i as isize)).add(17), &raw mut (*options).func_index) {
                return print_help(argv);
            }
        } else if strcmp(*argv.offset(i as isize), c"--strip".as_ptr()) == 0 {
            (*options).action = Action::Strip;
        } else if strcmp(*argv.offset(i as isize), c"-o".as_ptr()) == 0 {
            if i == argc - 1 {
                return print_help(argv);
            }
            i = i.wrapping_add(1);
            (*options).output = *argv.offset(i as isize);
        } else if strncmp(*argv.offset(i as isize), c"-o=".as_ptr(), 3) == 0 {
            (*options).output = (*argv.offset(i as isize)).add(3);
        } else if strcmp(*argv.offset(i as isize), c"--output".as_ptr()) == 0 {
            if i == argc - 1 {
                return print_help(argv);
            }
            i = i.wrapping_add(1);
            (*options).output = *argv.offset(i as isize);
        } else if strncmp(*argv.offset(i as isize), c"--output=".as_ptr(), 9) == 0 {
            (*options).output = (*argv.offset(i as isize)).add(9);
        } else if strcmp(*argv.offset(i as isize), c"--offsets".as_ptr()) == 0 {
            (*options).offsets = true;
        } else if !(*options).input.is_null() {
            return print_help(argv);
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
        if matches!((*options).action, Action::Strip) {
            // Piping binary output to another command is okay.
            if isatty(1) != 0 {
                return print_help(argv);
            }
        }
        (*options).output = c"-".as_ptr(); // Default output: stdout.
    }
    if matches!((*options).action, Action::Unset) || (*options).input.is_null() {
        return print_help(argv);
    }
    0
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut options = Options::new();
    if parse_options(argc, argv, &raw mut options) != 0 {
        return 1;
    }
    if matches!(options.action, Action::Help) {
        print_help(argv);
        return 0;
    }
    // Bootstrap the basics.
    if !V8::initialize_icu_default_location(*argv.add(0), std::ptr::null::<i8>()) {
        basic_ostream::shl(print_str(cerr.p(), c"Failed to initialize ICU".as_ptr()), Some(endl));
        return 1;
    }
    V8::initialize_external_startup_data(*argv.add(0));
    rt::scoped!(
        UniquePtrPlatform,
        platform = new_default_platform(
            0,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            UniquePtrTracingController::new(),
            PriorityMode::DontApply
        )
    );
    V8::initialize_platform(platform.get());
    V8::initialize();
    rt::object!(fc = FormatConverter::construct(options.input, options.output, options.offsets));
    if matches!(FormatConverter::status(fc), FormatConverterStatus::NotReady) {
        return 1;
    }
    // Allow hex dumping invalid modules.
    if !matches!(FormatConverter::status(fc), FormatConverterStatus::ModuleReady)
        && !matches!(options.action, Action::FullHexdump)
    {
        print_str(cerr.p(), c"Consider using --full-hexdump to learn more.\n".as_ptr());
        return 1;
    }
    match options.action {
        Action::ListFunctions => {
            FormatConverter::list_functions(fc);
        }
        Action::ListSignatures => {
            FormatConverter::list_signatures(fc);
        }
        Action::SectionStats => {
            FormatConverter::section_stats(fc);
        }
        Action::InstructionStats => {
            FormatConverter::instruction_stats(fc);
        }
        Action::FunctionStats => {
            FormatConverter::function_stats(fc, options.fct_bucket_size as usize, options.fct_bucket_count as usize);
        }
        Action::TypeStats => {
            FormatConverter::type_stats(fc);
        }
        Action::SingleWat => {
            FormatConverter::disassemble_function(fc, options.func_index as u32, OutputMode::Wat);
        }
        Action::SingleHexdump => {
            FormatConverter::disassemble_function(fc, options.func_index as u32, OutputMode::HexDump);
        }
        Action::FullWat => {
            FormatConverter::wat_for_module(fc);
        }
        Action::FullHexdump => {
            FormatConverter::hexdump_for_module(fc);
        }
        Action::Mjsunit => {
            FormatConverter::mjsunit(fc);
        }
        Action::Strip => {
            FormatConverter::strip(fc);
        }
        Action::Help | Action::Unset => {
            unreachable!();
        }
    }
    V8::dispose();
    V8::dispose_platform();
    0
}
