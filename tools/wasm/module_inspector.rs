// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/wasm/module-inspector.cc

use std::ptr;
use crate::copies::lib::istream::istream;
use crate::imports::{__errno_location, cerr, cin, cout, isatty, strcmp, strncmp, strtol};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_initialization::V8;
use crate::include::v8_maybe::New;
use crate::include::v8_platform::Platform;
use crate::lib::tree;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp, sort_with_comp_2};
use crate::lib::fstream::ifstream;
use crate::lib::iomanip::{print___iom_t5, print___iom_t6, setprecision_2, setw};
use crate::lib::ios::{fixed_plain, ios_base, left_plain, right_plain};
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator};
use crate::lib::map::{MapI32Map, MapU32U32, ne, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::OptionalOfstream;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapInstructionStatisticsEntry, eq};
use crate::lib::utility::{make_pair_3, pair};
use crate::lib::vector::{VectorI32PairI32, VectorU32PairU32, vector};
use crate::src::base::logging::unreachable;
use crate::src::base::vector::{Vector, vector_of_vector_2};
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig};
use crate::src::copies::lib::memory::make_unique_names_provider;
use crate::src::copies::lib::ostream::endl_plain;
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
use crate::src::wasm::string_builder_multiline::{MultiLineStringBuilder, get_num_digits};
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, TypeIndex, ValueType};
use crate::src::wasm::wasm_constants::{NAME_SECTION_CODE, NameSectionKindCode};
use crate::src::wasm::wasm_disassembler::print_signature_one_line;
use crate::src::wasm::wasm_disassembler_impl::{
    FunctionBodyDisassembler, FunctionHeader, Indentation, ModuleDisassembler, OffsetsProvider,
    allocate_offsets_provider, shl_usize,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, TypeDefinition, WasmFunction, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_END, EXPR_GLOBAL_GET, EXPR_I32_CONST, EXPR_IF, EXPR_LOCAL_GET, EXPR_LOOP, EXPR_TRY, WasmOpcode,
    WasmOpcodes, print_function_sig,
};
use crate::src::wasm::wasm_result::Result;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::math::log10;
use crate::test_::common::copies::lib::numeric::accumulate;
use crate::tools::wasm::mjsunit_module_disassembler_impl::{HEX_CHARS, MjsunitModuleDis};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_help(argv: Ptr<Ptr<i8>>) -> i32 {
    print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(cerr.p(), c"Usage: Specify an action and a module in any order.\n".p()), c"The action can be any of:\n".p()), c" --help\n".p()), c"     Print this help and exit.\n".p()), c" --list-functions\n".p()), c"     List functions in the given module\n".p()), c" --list-signatures\n".p()), c"     List signatures with their use counts in the given module\n".p()), c" --section-stats\n".p()), c"     Show information about sections in the given module\n".p()), c" --instruction-stats\n".p()), c"     Show information about instructions in the given module\n".p()), c" --function-stats [bucket_size] [bucket_count]\n".p()), c"    Show distribution of function sizes in the given module.\n".p()), c"    An optional bucket size and bucket count can be passed.\n".p()), c" --type-stats\n".p()), c"    Show information about types defined in the module\n".p()), c" --single-wat FUNC_INDEX\n".p()), c"     Print function FUNC_INDEX in .wat format\n".p()), c" --full-wat\n".p()), c"     Print full module in .wat format\n".p()), c" --single-hexdump FUNC_INDEX\n".p()), c"     Print function FUNC_INDEX in annotated hex format\n".p()), c" --full-hexdump\n".p()), c"     Print full module in annotated hex format\n".p()), c" --mjsunit\n".p()), c"     Print full module in mjsunit/wasm-module-builder.js syntax\n".p()), c" --strip\n".p()), c"     Dump the module, in binary format, without its Name".p()), c" section (requires using -o as well)\n".p()), c"\n".p()), c"Options:\n".p()), c" --offsets\n".p()), c"     Include module-relative offsets in output\n".p()), c" -o OUTFILE or --output OUTFILE\n".p()), c"     Send output to OUTFILE instead of <stdout>\n".p());
    1
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Wat,
    HexDump,
}

pub unsafe fn print_hex_bytes_core(mut ptr: Ptr<i8>, num_bytes: u32, start: Ptr<u8>) -> Ptr<i8> {
    for i in 0..num_bytes {
        let b = *start.offset(i as isize);
        let v = ptr;
        ptr = v.add(1);
        *v.m() = b'0' as i8;
        let v_2 = ptr;
        ptr = v_2.add(1);
        *v_2.m() = b'x' as i8;
        let v_3 = ptr;
        ptr = v_3.add(1);
        *v_3.m() = *HEX_CHARS.p().cast::<i8>().offset((b as i32 >> 4) as isize);
        let v_4 = ptr;
        ptr = v_4.add(1);
        *v_4.m() = *HEX_CHARS.p().cast::<i8>().offset((b & 0xF) as isize);
        let v_5 = ptr;
        ptr = v_5.add(1);
        *v_5.m() = b',' as i8;
        let v_6 = ptr;
        ptr = v_6.add(1);
        *v_6.m() = b' ' as i8;
    }
    ptr
}

pub unsafe fn write_escaped(out: Ptr<StringBuilder>, text: Ptr<i8>, length: usize) {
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
                shl(out, c"\\b".p());
            }
            b'\t' => {
                shl(out, c"\\t".p());
            }
            b'\n' => {
                shl(out, c"\\n".p());
            }
            11 => {
                shl(out, c"\\v".p());
            }
            12 => {
                shl(out, c"\\f".p());
            }
            b'\r' => {
                shl(out, c"\\r".p());
            }
            b'\\' => {
                shl(out, c"\\\\".p());
            }
            _ => {
                shl_i8(
                    shl_i8(shl(out, c"\\x".p()), *HEX_CHARS.p().cast::<i8>().offset((c as i32 >> 4) as isize)),
                    *HEX_CHARS.p().cast::<i8>().offset((c & 0xf) as isize),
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
    pub unsafe fn construct(&self) {
        self.m().entries = UnorderedMapInstructionStatisticsEntry::new();
        self.immediates.construct();
        self.m().total_code_size = 0;
        self.m().locals_count = 0;
        self.m().locals_size = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.immediates.destroy();
        self.entries.destroy_2();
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
    pub unsafe fn record(&self, opcode: WasmOpcode, size: u32) {
        let entry = self.entries.index_copy_2(opcode.p());
        entry.m().opcode = opcode;
        entry.m().count = entry.count.wrapping_add(1);
        entry.m().total_size = entry.total_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn record_immediate(&self, opcode: WasmOpcode, imm_value: i32) {
        let map = self.immediates.index_copy(opcode.p());
        let p = map.index_copy_5(imm_value.p());
        *p.m() = (*p).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn record_code_size(&self, chunk: usize) {
        self.m().total_code_size = self.total_code_size.wrapping_add(chunk);
    }

    #[inline]
    pub unsafe fn record_locals(&self, count: u32, size: u32) {
        self.m().locals_count = self.locals_count.wrapping_add(count);
        self.m().locals_size = self.locals_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn write_to(&self, out: Ptr<ostream>) {
        // Sort by number of occurrences.
        rt::scoped!(vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>, sorted = vector::<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>::new());
        sorted.reserve(self.entries.size());
        let begin = self.entries.begin_mut();
        let end = self.entries.end_mut();
        while !eq(begin, end) {
            let e = begin.deref();
            sorted.push_back_copy(e.second);
            begin.inc();
        }
        sort_with_comp_2::<
            _,
            InstructionStatisticsEntry,
            Ptr<InstructionStatisticsEntry>,
            __unwrap_iter_impl<__wrap_iter<Ptr<InstructionStatisticsEntry>>>,
        >(
            sorted.begin_mut(),
            sorted.end_mut(),
            |a: InstructionStatisticsEntry, b: InstructionStatisticsEntry| a.count > b.count,
        );
        // Prepare column widths.
        let mut longest_mnemo: i32 = 0;
        for e in rt::each(sorted.begin_mut().__i, sorted.end_mut().__i) {
            let s = rt::strlen(WasmOpcodes::opcode_name(e.opcode)) as i32;
            if s > longest_mnemo {
                longest_mnemo = s;
            }
        }
        let spacing: i32 = 2;
        longest_mnemo = longest_mnemo.max(11).wrapping_add(spacing);
        let highest_count = sorted.index_mut(0).count;
        let mut count_digits = get_num_digits(highest_count);
        count_digits = count_digits.max(5);
        // Print headline.
        print_str(print___iom_t6(out, setw(longest_mnemo)).shl_2(Some(left_plain)), c"Instruction".p());
        print_str(print___iom_t6(out, setw(count_digits)).shl_2(Some(right_plain)), c"count".p());
        print_str(print___iom_t6(out, setw(spacing)), c" ".p());
        print_str(print___iom_t6(out, setw(8)), c"tot.size".p());
        print_str(print___iom_t6(out, setw(spacing)), c" ".p());
        print_str(print___iom_t6(out, setw(8)), c"avg.size".p());
        print_str(print___iom_t6(out, setw(spacing)), c" ".p());
        print_str(print___iom_t6(out, setw(8)), c"% of code\n".p());
        // Print instruction counts.
        let longest_mnemo = longest_mnemo.p();
        let count_digits = count_digits.p();
        let print_line = move |name: Ptr<i8>, count: u32, total_size: u32| {
            print_str(print___iom_t6(out, setw(*longest_mnemo)).shl_2(Some(left_plain)), name);
            print___iom_t6(out, setw(*count_digits)).shl_2(Some(right_plain)).shl_u32(count);
            print_str(print___iom_t6(out, setw(spacing)), c" ".p());
            print___iom_t6(out, setw(8)).shl_u32(total_size);
            print_str(print___iom_t6(out, setw(spacing)), c" ".p());
            print___iom_t6(print___iom_t5(out.shl_2(Some(fixed_plain)), setprecision_2(2)), setw(8))
                .shl_f64(total_size as f64 / count as f64);
            print_str(print___iom_t6(out, setw(spacing)), c" ".p());
            print_str(
                print___iom_t6(print___iom_t5(out.shl_2(Some(fixed_plain)), setprecision_2(1)), setw(8))
                    .shl_f64(100.0 * total_size as f64 / self.total_code_size as f64),
                c"%\n".p(),
            );
        };
        for e in rt::each(sorted.begin_mut().__i, sorted.end_mut().__i) {
            print_line(WasmOpcodes::opcode_name(e.opcode), e.count, e.total_size);
        }
        print_str(out, c"\n".p());
        print_line(c"locals".p(), self.locals_count, self.locals_size);
        // Print most common immediate values.
        let begin_2 = self.immediates.begin_mut();
        let end_2 = self.immediates.end_mut();
        while ne(begin_2, end_2) {
            {
                let imm = begin_2.deref();
                let opcode = imm.first;
                print_str(
                    print_str(print_str(out, c"\nMost common immediates for ".p()), WasmOpcodes::opcode_name(opcode)),
                    c":\n".p(),
                );
                rt::scoped!(VectorI32PairI32, counts = VectorI32PairI32::new());
                counts.reserve(imm.second.size());
                let begin_3 = imm.second.begin_2();
                let end_3 = imm.second.end_3();
                while ne_tree_const_iterator(begin_3, end_3) {
                    let pair = begin_3.deref();
                    counts.push_back_move(pair::<i32, i32>::from_pair(make_pair_3(pair.first, pair.second)));
                    begin_3.inc();
                }
                sort_with_comp_2::<
                    _,
                    pair<i32, u32>,
                    Ptr<pair<i32, i32>>,
                    __unwrap_iter_impl<__wrap_iter<Ptr<pair<i32, i32>>>>,
                >(counts.begin_mut(), counts.end_mut(), |a: pair<i32, u32>, b: pair<i32, u32>| {
                    a.second > b.second
                });
                let imm_len: i32 = 9; // Length of "Immediate".
                let count_len = get_num_digits(counts.index_mut(0).second as u32).max(5);
                // How many most-common values to show.
                let print_top = counts.size().min(10);
                print_str(print___iom_t6(out, setw(imm_len)), c"Immediate".p());
                print_str(print___iom_t6(out, setw(spacing)), c" ".p());
                print_str(print_str(print___iom_t6(out, setw(count_len)), c"count".p()), c"\n".p());
                for i in 0..print_top {
                    print___iom_t6(out, setw(imm_len)).shl_i32(counts.index_mut(i).first);
                    print_str(print___iom_t6(out, setw(spacing)), c" ".p());
                    print_str(print___iom_t6(out, setw(count_len)).shl_i32(counts.index_mut(i).second), c"\n".p());
                }
            }
            begin_2.inc();
        }
    }
}

impl InstructionStatisticsEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { opcode: 0, count: 0, total_size: 0 } }
}

impl rt::Destroy for InstructionStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionStatistics) { InstructionStatistics::destroy(&*this) }
}

rt::forward!(InstructionStatisticsEntry as New: new() -> Self = Self::new);

/// A variant of FunctionBodyDisassembler that can produce "annotated hex dump"
/// format, e.g.:
///     0xfb, 0x07, 0x01,  // struct.new $type1
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedFunctionDis {
    pub base: FunctionBodyDisassembler,
}

rt::derives!(ExtendedFunctionDis, base: FunctionBodyDisassembler);

impl ExtendedFunctionDis {
    #[inline]
    pub unsafe fn destroy(&self) { FunctionBodyDisassembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        func_index: u32,
        detected: Ptr<WasmDetectedFeatures>,
        sig: Ptr<FunctionSig>,
        start: Ptr<u8>,
        end: Ptr<u8>,
        offset: u32,
        wire_bytes: ModuleWireBytes,
        names: Ptr<NamesProvider>,
    ) {
        FunctionBodyDisassembler::construct(
            self, zone, module, func_index, detected, sig, start, end, offset, wire_bytes, names,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTENDED_FUNCTION_DIS_VTABLE));
    }

    #[inline]
    pub unsafe fn hex_dump(&self, out: Ptr<MultiLineStringBuilder>, include_header: FunctionHeader) {
        self.m().out = out;
        if !self.more() {
            // Fuzzers...
            return;
        }
        // Print header.
        if matches!(include_header, FunctionHeader::PrintHeader) {
            shl(out.cast(), c"  // func ".p());
            self.names.print_function_name(
                out.cast(),
                self.func_index,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            print_signature_one_line(
                out.cast(),
                self.sig,
                self.func_index,
                self.names,
                true,
                IndexAsComment::IndexAsComment,
            );
            out.next_line(self.pc_offset());
        }
        // Decode and print locals.
        self.decode_locals(self.pc);
        if self.failed() {
            // TODO(jkummerow): Better error handling.
            shl_i8(shl_string(shl(out.cast(), c"Failed to decode locals: ".p()), self.error().message()), b'\n' as i8);
            return;
        }
        let pair { first: mut entries, second: length } =
            self.read_u32v::<FullValidationTag, Ptr<i8>>(self.pc, c"LEB32".p());
        self.print_hex_bytes(out.cast(), length, self.pc, 4);
        shl(shl_u32(shl(out.cast(), c" // ".p()), entries), c" entries in locals list".p());
        self.m().pc = self.pc.offset(length as isize);
        out.next_line(self.pc_offset());
        while {
            let v = entries;
            entries = v.wrapping_sub(1);
            v
        } > 0
        {
            let pair { first: count, second: count_length } =
                self.read_u32v::<FullValidationTag, Ptr<i8>>(self.pc, c"LEB32".p());
            let pair { first: mut type_, second: type_length } = read_value_type_full_validation_tag(
                self.p().cast(),
                self.pc.offset(count_length as isize),
                WasmEnabledFeatures::all(),
                self.detected,
            );
            populate_value_type(type_.p(), self.module);
            self.print_hex_bytes(out.cast(), count_length.wrapping_add(type_length), self.pc, 4);
            shl(
                shl(
                    shl_u32(shl(out.cast(), c" // ".p()), count),
                    if count != 1 { c" locals".p() } else { c" local".p() },
                ),
                c" of type ".p(),
            );
            self.names.print_value_type(out.cast(), type_);
            self.m().pc = self.pc.offset(count_length.wrapping_add(type_length) as isize);
            out.next_line(self.pc_offset());
        }
        // Main loop.
        while self.pc < self.end && self.ok() {
            let opcode = self.get_opcode();
            self.m().current_opcode = opcode; // Some immediates need to know this.
            rt::object!(immediates = StringBuilder::construct());
            let opcode_length = self.print_immediates_and_get_length(immediates);
            self.print_hex_bytes(out.cast(), opcode_length, self.pc, 4);
            if opcode == EXPR_END {
                shl(out.cast(), c" // end".p());
                if self.label_stack.size() > 0 {
                    let label = self.label_stack.back_mut();
                    if !label.start.is_null() {
                        shl(out.cast(), c" ".p());
                        out.write_2(label.start, label.length);
                    }
                    self.label_stack.pop_back();
                }
            } else {
                shl(shl(out.cast(), c" // ".p()), WasmOpcodes::opcode_name(opcode));
            }
            out.write_2(immediates.start(), immediates.length());
            if opcode == EXPR_BLOCK || opcode == EXPR_IF || opcode == EXPR_LOOP || opcode == EXPR_TRY {
                self.label_stack.emplace_back_with_3_args::<_, _, u32>(out.line_number(), out.length(), {
                    let v = self.label_occurrence_index;
                    self.m().label_occurrence_index = v.wrapping_add(1);
                    v
                });
            }
            self.m().pc = self.pc.offset(opcode_length as isize);
            out.next_line(self.pc_offset());
        }
        if self.pc != self.end {
            // TODO(jkummerow): Better error handling.
            shl(out.cast(), c"Beyond end of code\n".p());
        }
    }

    #[inline]
    pub unsafe fn hexdump_constant_expression(&self, out: Ptr<MultiLineStringBuilder>) {
        while self.pc < self.end && self.ok() {
            let opcode = self.get_opcode();
            self.m().current_opcode = opcode; // Some immediates need to know this.
            rt::object!(immediates = StringBuilder::construct());
            let mut length = self.print_immediates_and_get_length(immediates);
            // Don't print the final "end" separately.
            if self.pc.offset(length as isize).add(1) == self.end
                && *self.pc.offset(length as isize) as i32 == EXPR_END as i32
            {
                length = length.wrapping_add(1);
            }
            self.print_hex_bytes(out.cast(), length, self.pc, 4);
            shl(shl(out.cast(), c" // ".p()), WasmOpcodes::opcode_name(opcode));
            out.write_2(immediates.start(), immediates.length());
            self.m().pc = self.pc.offset(length as isize);
            out.next_line(self.pc_offset());
        }
    }

    #[inline]
    pub unsafe fn print_hex_bytes(
        &self,
        out: Ptr<StringBuilder>,
        num_bytes: u32,
        start: Ptr<u8>,
        fill_to_minimum: u32,
    ) {
        let chars_per_byte: i32 = 6; // Length of "0xFF, ".
        let max = num_bytes.max(fill_to_minimum).wrapping_mul(chars_per_byte as u32).wrapping_add(2);
        let mut ptr = out.allocate(max as usize);
        let v = ptr;
        ptr = v.add(1);
        *v.m() = b' ' as i8;
        let v_2 = ptr;
        ptr = v_2.add(1);
        *v_2.m() = b' ' as i8;
        ptr = print_hex_bytes_core(ptr, num_bytes, start);
        if fill_to_minimum > num_bytes {
            rt::memset(
                ptr.cast::<rt::c_void>(),
                b' ' as i32,
                fill_to_minimum.wrapping_sub(num_bytes).wrapping_mul(chars_per_byte as u32) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn collect_instruction_stats(&self, stats: Ptr<InstructionStatistics>) {
        let locals_length = self.decode_locals(self.pc);
        if self.failed() {
            return;
        }
        stats.record_locals(self.num_locals(), locals_length);
        self.consume_bytes(locals_length, c"skip".p());
        while self.pc < self.end && self.ok() {
            let opcode = self.get_opcode();
            if opcode == EXPR_I32_CONST {
                let imm = ImmI32Immediate::new_no_validation_tag(self.p().cast(), self.pc.add(1));
                stats.record_immediate(opcode, imm.value);
            } else if opcode == EXPR_LOCAL_GET || opcode == EXPR_GLOBAL_GET {
                let imm = IndexImmediate::new_no_validation_tag(
                    self.p().cast(),
                    self.pc.add(1),
                    Ptr::new(rt::EMPTY.as_ptr()),
                );
                stats.record_immediate(opcode, imm.index as i32);
            }
            let length = WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::opcode_length_full_validation_tag(self.p().cast(), self.pc);
            stats.record(opcode, length);
            self.m().pc = self.pc.offset(length as isize);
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
    unsafe fn destroy(this: *mut ExtendedFunctionDis) { ExtendedFunctionDis::destroy(&*this) }
}

pub static EXTENDED_FUNCTION_DIS_VTABLE: rt::Const<(rt::VTable<ExtendedFunctionDisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExtendedFunctionDisVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpingModuleDecoder {
    pub base: ModuleDecoderImpl,
    pub unused_detected_features: WasmDetectedFeatures,
}

rt::derives!(DumpingModuleDecoder, base: ModuleDecoderImpl);

impl DumpingModuleDecoder {
    #[inline]
    pub unsafe fn destroy(&self) { ModuleDecoderImpl::destroy(self); }

    #[inline]
    pub unsafe fn on_first_error(&self) {
        // Pretend we've reached the end of the section, but contrary to the
        // superclass implementation do so without moving {pc}, so whatever
        // bytes caused the failure can still be dumped correctly.
        self.m().end = self.pc;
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
        type_info: ptr::null(),
        slots: DumpingModuleDecoderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { (*p0).on_first_error() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HexDumpModuleDis {
    pub base: ITracer,
    pub out: Ptr<MultiLineStringBuilder>,
    pub module: Ptr<WasmModule>,
    pub names: Ptr<NamesProvider>,
    pub wire_bytes: ModuleWireBytes,
    pub zone: Zone,
    pub description: StringBuilder,
    pub queue: Ptr<u8>,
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

rt::derives!(HexDumpModuleDis, base: ITracer);

impl HexDumpModuleDis {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(HEX_DUMP_MODULE_DIS_VTABLE));
        self.decoder.destroy();
        self.description.destroy();
        self.zone.destroy();
        ITracer::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        out: Ptr<MultiLineStringBuilder>,
        module: Ptr<WasmModule>,
        names: Ptr<NamesProvider>,
        wire_bytes: ModuleWireBytes,
        allocator: Ptr<AccountingAllocator>,
    ) {
        *self.p().cast::<ITracer>().m() = ITracer::new();
        self.m().vptr = Ptr::new(rt::table!(HEX_DUMP_MODULE_DIS_VTABLE));
        self.m().out = out;
        self.m().module = module;
        self.m().names = names;
        self.m().wire_bytes = wire_bytes;
        self.zone.construct(allocator, c"disassembler".p());
        self.description.construct();
        self.m().queue = Ptr::null();
        self.m().queue_length = 0;
        self.m().line_bytes = 0;
        self.m().total_bytes = 0;
        self.decoder.construct(wire_bytes, self.p());
        self.m().next_type_index = 0;
        self.m().next_import_index = 0;
        self.m().next_table_index = 0;
        self.m().next_global_index = 0;
        self.m().next_tag_index = 0;
        self.m().next_segment_index = 0;
        self.m().next_data_segment_index = 0;
        self.m().next_string_index = 0;
    }

    /// Public entrypoint.
    #[inline]
    pub unsafe fn print_module(&self) {
        // If the module failed validation, create fakes to allow us to print
        // what we can.
        rt::scoped!(unique_ptr<WasmModule, default_delete<WasmModule>>, fake_module = unique_ptr::<WasmModule, default_delete<WasmModule>>::new());
        rt::scoped!(unique_ptr<NamesProvider, default_delete<NamesProvider>>, names_provider = unique_ptr::<NamesProvider, default_delete<NamesProvider>>::new());
        let original_names = self.names;
        if self.names.is_null() {
            fake_module.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<WasmModule>()).cast::<WasmModule>();
                p.construct();
                p
            });
            names_provider.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<NamesProvider>()).cast::<NamesProvider>();
                p.construct(fake_module.get(), self.wire_bytes.module_bytes());
                p
            });
            self.m().names = names_provider.get();
        }
        shl(self.out.cast(), c"[".p());
        self.out.next_line(0);
        let no_verify_functions = false;
        {
            rt::object!(Result<shared_ptr<WasmModule>>, t = self.decoder.decode_module(no_verify_functions));
        }
        self.next_line();
        shl(self.out.cast(), c"]".p());
        if self.total_bytes != self.wire_bytes.length() {
            print_str(
                print_str(
                    print_str(cerr.p(), c"WARNING: OUTPUT INCOMPLETE. Disassembled ".p()).shl_usize(self.total_bytes),
                    c" out of ".p(),
                )
                .shl_usize(self.wire_bytes.length()),
                c" bytes.\n".p(),
            );
        }
        // Reset members that we set to point to locals above.
        self.m().names = original_names;
    }

    /// Tracer hooks.
    #[inline]
    pub unsafe fn bytes(&self, start: Ptr<u8>, count: u32) {
        if count > Self::MAX_BYTES_PER_LINE {
            rt::dcheck!(self.queue.is_null());
            self.m().queue = start;
            self.m().queue_length = count;
            self.m().total_bytes = self.total_bytes.wrapping_add(count as usize);
            return;
        }
        if self.line_bytes == 0 && count > 0 {
            shl(self.out.cast(), c"  ".p());
        }
        self.print_hex_bytes(self.out.cast(), count, start);
        self.m().line_bytes = self.line_bytes.wrapping_add(count);
        self.m().total_bytes = self.total_bytes.wrapping_add(count as usize);
    }

    #[inline]
    pub unsafe fn description(&self, desc: Ptr<i8>) { shl(self.description.p(), desc); }

    #[inline]
    pub unsafe fn description_with_length(&self, desc: Ptr<i8>, length: usize) {
        // Arbitrary strings from the wire bytes go through here. We could pass
        // them through as they are, but it's nice to escape control characters.
        write_escaped(self.description.p(), desc, length);
    }

    #[inline]
    pub unsafe fn description_u32(&self, number: u32) {
        if self.description.length() != 0 {
            shl(self.description.p(), c" ".p());
        }
        shl_u32(self.description.p(), number);
    }

    #[inline]
    pub unsafe fn description_usize(&self, number: usize) {
        if self.description.length() != 0 {
            shl(self.description.p(), c" ".p());
        }
        shl_usize(self.description.p(), number);
    }

    #[inline]
    pub unsafe fn description_value_type(&self, type_: ValueType) {
        if self.description.length() != 0 {
            shl(self.description.p(), c" ".p());
        }
        self.names.print_value_type(self.description.p(), type_);
    }

    #[inline]
    pub unsafe fn description_heap_type(&self, type_: HeapType) {
        if self.description.length() != 0 {
            shl(self.description.p(), c" ".p());
        }
        self.names.print_heap_type(self.description.p(), type_);
    }

    #[inline]
    pub unsafe fn description_function_sig(&self, sig: Ptr<FunctionSig>) {
        // ignored
        print_signature_one_line(self.description.p(), sig, 0, self.names, false, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn function_name(&self, func_index: u32) {
        shl(shl_u32(self.description.p(), func_index), c" ".p());
        self.names.print_function_name(
            self.description.p(),
            func_index,
            FunctionNamesBehavior::DevTools,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn next_line_if_full(&self) {
        if !self.queue.is_null() || self.line_bytes >= Self::PAD_BYTES {
            self.next_line();
        }
    }

    #[inline]
    pub unsafe fn next_line_if_non_empty(&self) {
        if !self.queue.is_null() || self.line_bytes > 0 {
            self.next_line();
        }
    }

    #[inline]
    pub unsafe fn next_line(&self) {
        if !self.queue.is_null() {
            // Print queued hex bytes first, unless there have also been unqueued
            // bytes.
            if self.line_bytes > 0 {
                // Keep the queued bytes together on the next line.
                while self.line_bytes < Self::PAD_BYTES {
                    shl(self.out.cast(), c"      ".p());
                    self.m().line_bytes = self.line_bytes.wrapping_add(1);
                }
                shl(self.out.cast(), c" // ".p());
                self.out.write_2(self.description.start(), self.description.length());
                self.out.next_line(self.pc_offset_with_pc(self.queue));
            }
            while self.queue_length > Self::MAX_BYTES_PER_LINE {
                shl(self.out.cast(), c"  ".p());
                self.print_hex_bytes(self.out.cast(), Self::MAX_BYTES_PER_LINE, self.queue);
                self.m().queue_length = self.queue_length.wrapping_sub(Self::MAX_BYTES_PER_LINE);
                self.m().queue = self.queue.offset(Self::MAX_BYTES_PER_LINE as isize);
                self.out.next_line(self.pc_offset_with_pc(self.queue));
            }
            if self.queue_length > 0 {
                shl(self.out.cast(), c"  ".p());
                self.print_hex_bytes(self.out.cast(), self.queue_length, self.queue);
            }
            if self.line_bytes == 0 {
                if self.queue_length > Self::PAD_BYTES {
                    self.out.next_line(self.pc_offset_with_pc(self.queue.offset(self.queue_length as isize)));
                    shl(self.out.cast(), c"                           // ".p());
                } else {
                    for _ in self.queue_length..Self::PAD_BYTES {
                        shl(self.out.cast(), c"      ".p());
                    }
                    shl(self.out.cast(), c" // ".p());
                }
                self.out.write_2(self.description.start(), self.description.length());
            }
            self.m().queue = Ptr::null();
        } else {
            // No queued bytes; just write the accumulated description.
            if self.description.length() != 0 {
                if self.line_bytes == 0 {
                    shl(self.out.cast(), c"  ".p());
                }
                while self.line_bytes < Self::PAD_BYTES {
                    shl(self.out.cast(), c"      ".p());
                    self.m().line_bytes = self.line_bytes.wrapping_add(1);
                }
                shl(self.out.cast(), c" // ".p());
                self.out.write_2(self.description.start(), self.description.length());
            }
        }
        self.out.next_line(self.pc_offset());
        self.m().line_bytes = 0;
        self.description.rewind_to_start();
    }

    /// We don't care about offsets, but we can use these hooks to provide
    /// helpful indexing comments in long lists.
    #[inline]
    pub unsafe fn type_offset(&self, offset: u32) {
        if self.module.is_null() || self.module.types.size() > 3 {
            shl(shl_u32(shl(self.description.p(), c"type #".p()), self.next_type_index), c" ".p());
            self.names.print_type_name_u32(self.description.p(), self.next_type_index, IndexAsComment::DontPrintIndex);
            self.m().next_type_index = self.next_type_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn import_offset(&self, offset: u32) {
        shl_u32(shl(self.description.p(), c"import #".p()), {
            let v = self.next_import_index;
            self.m().next_import_index = v.wrapping_add(1);
            v
        });
        self.next_line();
    }

    #[inline]
    pub unsafe fn imports_done(&self, module: Ptr<WasmModule>) {
        self.m().next_table_index = module.tables.size() as u32;
        self.m().next_global_index = module.globals.size() as u32;
        self.m().next_tag_index = module.tags.size() as u32;
    }

    #[inline]
    pub unsafe fn table_offset(&self, offset: u32) {
        if self.module.is_null() || self.module.tables.size() > 3 {
            shl_u32(shl(self.description.p(), c"table #".p()), {
                let v = self.next_table_index;
                self.m().next_table_index = v.wrapping_add(1);
                v
            });
        }
    }

    #[inline]
    pub unsafe fn memory_offset(&self, offset: u32) {}

    #[inline]
    pub unsafe fn tag_offset(&self, offset: u32) {
        if self.module.is_null() || self.module.tags.size() > 3 {
            shl(
                shl_u32(shl(self.description.p(), c"tag #".p()), {
                    let v = self.next_tag_index;
                    self.m().next_tag_index = v.wrapping_add(1);
                    v
                }),
                c":".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn global_offset(&self, offset: u32) {
        shl(
            shl_u32(shl(self.description.p(), c"global #".p()), {
                let v = self.next_global_index;
                self.m().next_global_index = v.wrapping_add(1);
                v
            }),
            c":".p(),
        );
    }

    #[inline]
    pub unsafe fn start_offset(&self, offset: u32) {}

    #[inline]
    pub unsafe fn element_offset(&self, offset: u32) {
        if self.module.is_null() || self.module.elem_segments.size() > 3 {
            shl_u32(shl(self.description.p(), c"segment #".p()), {
                let v = self.next_segment_index;
                self.m().next_segment_index = v.wrapping_add(1);
                v
            });
            self.next_line();
        }
    }

    #[inline]
    pub unsafe fn data_offset(&self, offset: u32) {
        if self.module.is_null() || self.module.data_segments.size() > 3 {
            shl_u32(shl(self.description.p(), c"data segment #".p()), {
                let v = self.next_data_segment_index;
                self.m().next_data_segment_index = v.wrapping_add(1);
                v
            });
            self.next_line();
        }
    }

    #[inline]
    pub unsafe fn string_offset(&self, offset: u32) {
        if self.module.is_null() || self.module.stringref_literals.size() > 3 {
            shl_u32(shl(self.description.p(), c"string literal #".p()), {
                let v = self.next_string_index;
                self.m().next_string_index = v.wrapping_add(1);
                v
            });
            self.next_line();
        }
    }

    /// We handle recgroups via {description()} hooks.
    #[inline]
    pub unsafe fn rec_group_offset(&self, offset: u32, group_size: u32) {}

    /// The following two hooks give us an opportunity to call the hex-dumping
    /// function body disassembler for initializers and functions.
    #[inline]
    pub unsafe fn initializer_expression(&self, start: Ptr<u8>, end: Ptr<u8>, expected_type: ValueType) {
        let mut detected = WasmDetectedFeatures::new();
        rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut sig = FixedSizeSignature0::<ValueType>::returns(expected_type));
        let offset = self.decoder.pc_offset();
        let mut module = self.module;
        if module.is_null() {
            module = self.decoder.shared_module().get();
        }
        rt::object!(
            d = ExtendedFunctionDis::construct(
                self.zone.p(),
                module,
                0,
                detected.p(),
                sig.p().cast(),
                start,
                end,
                offset,
                self.wire_bytes,
                self.names
            )
        );
        d.hexdump_constant_expression(self.out);
        self.m().total_bytes = self.total_bytes.wrapping_add(rt::ptr_diff(end, start) as usize);
    }

    #[inline]
    pub unsafe fn function_body(&self, func: Ptr<WasmFunction>, start: Ptr<u8>) {
        let end = start.offset(func.code.length() as isize);
        let mut detected = WasmDetectedFeatures::new();
        rt::dcheck!(rt::ptr_diff(start, self.wire_bytes.start()) == self.pc_offset() as isize);
        let offset = self.pc_offset();
        let mut module = self.module;
        if module.is_null() {
            module = self.decoder.shared_module().get();
        }
        rt::object!(
            d = ExtendedFunctionDis::construct(
                self.zone.p(),
                module,
                func.func_index,
                detected.p(),
                func.sig,
                start,
                end,
                offset,
                self.wire_bytes,
                self.names
            )
        );
        d.hex_dump(self.out, FunctionHeader::SkipHeader);
        self.m().total_bytes = self.total_bytes.wrapping_add(func.code.length() as usize);
    }

    /// We have to do extra work for the name section here, because the regular
    /// decoder mostly just skips over it.
    #[inline]
    pub unsafe fn name_section(&self, start: Ptr<u8>, end: Ptr<u8>, offset: u32) {
        rt::scoped!(Decoder, decoder = Decoder::with_start(start, end, offset));
        while decoder.ok() && decoder.more() {
            let name_type = decoder.consume_u8_with_tracer(c"name type: ".p(), self.p().cast());
            self.description(Self::name_type_name(name_type));
            self.next_line();
            let payload_length = decoder.consume_u32v_with_tracer(c"payload length:".p(), self.p().cast());
            self.description_u32(payload_length);
            self.next_line();
            if !decoder.check_available(payload_length) {
                break;
            }
            match NameSectionKindCode::try_from_raw(name_type) {
                Some(NameSectionKindCode::ModuleCode) => {
                    consume_string_with_tracer(
                        decoder.p(),
                        Utf8Variant::LossyUtf8,
                        c"module name".p(),
                        self.p().cast(),
                    );
                }
                Some(
                    NameSectionKindCode::FunctionCode
                    | NameSectionKindCode::TypeCode
                    | NameSectionKindCode::TableCode
                    | NameSectionKindCode::MemoryCode
                    | NameSectionKindCode::GlobalCode
                    | NameSectionKindCode::ElementSegmentCode
                    | NameSectionKindCode::DataSegmentCode
                    | NameSectionKindCode::TagCode,
                ) => {
                    self.dump_name_map(decoder.p());
                }
                Some(
                    NameSectionKindCode::LocalCode | NameSectionKindCode::LabelCode | NameSectionKindCode::FieldCode,
                ) => {
                    self.dump_indirect_name_map(decoder.p());
                }
                _ => {
                    self.bytes(decoder.pc(), payload_length);
                    self.next_line();
                    decoder.consume_bytes(payload_length, c"skip".p());
                }
            }
        }
    }

    pub const MAX_BYTES_PER_LINE: u32 = 8;

    pub const PAD_BYTES: u32 = 4;

    #[inline]
    pub unsafe fn print_hex_bytes(&self, out: Ptr<StringBuilder>, num_bytes: u32, start: Ptr<u8>) {
        let ptr = out.allocate(num_bytes.wrapping_mul(6) as usize);
        print_hex_bytes_core(ptr, num_bytes, start);
    }

    #[inline]
    pub unsafe fn dump_name_map(&self, decoder: Ptr<Decoder>) {
        let count = decoder.consume_u32v_with_tracer(c"names count".p(), self.p().cast());
        self.description_u32(count);
        self.next_line();
        for _ in 0..count {
            let index = decoder.consume_u32v_with_tracer(c"index".p(), self.p().cast());
            self.description_u32(index);
            self.description(c" ".p());
            consume_string_with_tracer(decoder, Utf8Variant::LossyUtf8, c"name".p(), self.p().cast());
            if !decoder.ok() {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn dump_indirect_name_map(&self, decoder: Ptr<Decoder>) {
        let outer_count = decoder.consume_u32v_with_tracer(c"outer count".p(), self.p().cast());
        self.description_u32(outer_count);
        self.next_line();
        for _ in 0..outer_count {
            let outer_index = decoder.consume_u32v_with_tracer(c"outer index".p(), self.p().cast());
            self.description_u32(outer_index);
            let inner_count = decoder.consume_u32v_with_tracer(c" inner count".p(), self.p().cast());
            self.description_u32(inner_count);
            self.next_line();
            for _ in 0..inner_count {
                let inner_index = decoder.consume_u32v_with_tracer(c"inner index".p(), self.p().cast());
                self.description_u32(inner_index);
                self.description(c" ".p());
                consume_string_with_tracer(decoder, Utf8Variant::LossyUtf8, c"name".p(), self.p().cast());
                if !decoder.ok() {
                    break;
                }
            }
            if !decoder.ok() {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn name_type_name(name_type: u8) -> Ptr<i8> {
        match NameSectionKindCode::try_from_raw(name_type) {
            // clang-format off
            Some(NameSectionKindCode::ModuleCode) => c"module".p(),
            Some(NameSectionKindCode::FunctionCode) => c"function".p(),
            Some(NameSectionKindCode::TypeCode) => c"type".p(),
            Some(NameSectionKindCode::TableCode) => c"table".p(),
            Some(NameSectionKindCode::MemoryCode) => c"memory".p(),
            Some(NameSectionKindCode::GlobalCode) => c"global".p(),
            Some(NameSectionKindCode::ElementSegmentCode) => c"element segment".p(),
            Some(NameSectionKindCode::DataSegmentCode) => c"data segment".p(),
            Some(NameSectionKindCode::TagCode) => c"tag".p(),
            Some(NameSectionKindCode::LocalCode) => c"local".p(),
            Some(NameSectionKindCode::LabelCode) => c"label".p(),
            Some(NameSectionKindCode::FieldCode) => c"field".p(),
            _ => c"unknown".p(),
        }
    }

    #[inline]
    pub unsafe fn pc_offset(&self) -> u32 { self.total_bytes as u32 }

    #[inline]
    pub unsafe fn pc_offset_with_pc(&self, pc: Ptr<u8>) -> u32 { rt::ptr_diff(pc, self.wire_bytes.start()) as u32 }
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
    pub description_7: unsafe fn(*mut HexDumpModuleDis, *const FunctionSig),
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
    unsafe fn destroy(this: *mut HexDumpModuleDis) { HexDumpModuleDis::destroy(&*this) }
}

pub static HEX_DUMP_MODULE_DIS_VTABLE: rt::Const<(rt::VTable<HexDumpModuleDisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HexDumpModuleDisVtable {
            type_offset: |p0, p1| unsafe { (*p0).type_offset(p1) },
            import_offset: |p0, p1| unsafe { (*p0).import_offset(p1) },
            imports_done: |p0, p1| unsafe { (*p0).imports_done(Ptr::new(p1)) },
            table_offset: |p0, p1| unsafe { (*p0).table_offset(p1) },
            memory_offset: |p0, p1| unsafe { (*p0).memory_offset(p1) },
            tag_offset: |p0, p1| unsafe { (*p0).tag_offset(p1) },
            global_offset: |p0, p1| unsafe { (*p0).global_offset(p1) },
            start_offset: |p0, p1| unsafe { (*p0).start_offset(p1) },
            element_offset: |p0, p1| unsafe { (*p0).element_offset(p1) },
            data_offset: |p0, p1| unsafe { (*p0).data_offset(p1) },
            string_offset: |p0, p1| unsafe { (*p0).string_offset(p1) },
            rec_group_offset: |p0, p1, p2| unsafe { (*p0).rec_group_offset(p1, p2) },
            bytes: |p0, p1, p2| unsafe { (*p0).bytes(Ptr::new(p1), p2) },
            description: |p0, p1| unsafe { (*p0).description(Ptr::new(p1)) },
            description_2: |p0, p1, p2| unsafe { (*p0).description_with_length(Ptr::new(p1), p2) },
            description_3: |p0, p1| unsafe { (*p0).description_u32(p1) },
            description_4: |p0, p1| unsafe { (*p0).description_usize(p1) },
            description_5: |p0, p1| unsafe { (*p0).description_value_type(rt::same_bytes(p1)) },
            description_6: |p0, p1| unsafe { (*p0).description_heap_type(rt::same_bytes(p1)) },
            description_7: |p0, p1| unsafe { (*p0).description_function_sig(Ptr::new(p1)) },
            next_line: |p0| unsafe { (*p0).next_line() },
            next_line_if_full: |p0| unsafe { (*p0).next_line_if_full() },
            next_line_if_non_empty: |p0| unsafe { (*p0).next_line_if_non_empty() },
            initializer_expression: |p0, p1, p2, p3| unsafe {
                (*p0).initializer_expression(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            function_body: |p0, p1, p2| unsafe { (*p0).function_body(Ptr::new(p1), Ptr::new(p2)) },
            function_name: |p0, p1| unsafe { (*p0).function_name(p1) },
            name_section: |p0, p1, p2, p3| unsafe { (*p0).name_section(Ptr::new(p1), Ptr::new(p2), p3) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionStatistics {
    pub bucket_size: usize,
    pub buckets: vector<usize, allocator<usize>>,
    pub total_bytes: usize,
}

impl FunctionStatistics {
    #[inline]
    pub unsafe fn destroy(&self) { self.buckets.destroy(); }

    #[inline]
    pub unsafe fn new(bucket_size: usize, bucket_count: usize) -> Self {
        Self { bucket_size, buckets: vector::<usize, allocator<usize>>::with_n(bucket_count), total_bytes: 0 }
    }

    #[inline]
    pub unsafe fn add_function(&self, size: usize) {
        let mut index: usize = rt::div(size, self.bucket_size);
        index = self.buckets.size().wrapping_sub(1).min(index);
        let p = self.buckets.index_mut(index);
        *p.m() = (*p).wrapping_add(1);
        self.m().total_bytes = self.total_bytes.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn write_to(&self, out: Ptr<ostream>) {
        let fct_count = accumulate(self.buckets.begin_mut(), self.buckets.end_mut(), 0) as usize;
        if fct_count == 0 {
            print_str(out, c"No functions found in module.\n".p());
            return;
        }
        let max_w: i32 =
            rt::f64_to_i32(log10(self.bucket_size.wrapping_mul(self.buckets.size()).wrapping_sub(1)) + 1.0);
        print_str(out, c"Function distribution:\n".p());
        let mut i: usize = 0;
        while i < self.buckets.size() {
            let lower = i.wrapping_mul(self.bucket_size);
            let upper = (i + 1).wrapping_mul(self.bucket_size).wrapping_sub(1);
            let last = i + 1 == self.buckets.size();
            print_str(print___iom_t6(out, setw(max_w)).shl_usize(lower), c" - ".p());
            print_str(
                print_i8(print___iom_t6(out, setw(max_w)).shl_usize(upper), if last { b'+' as i8 } else { b' ' as i8 }),
                c" bytes: ".p(),
            );
            let count = *self.buckets.index_mut(i);
            print___iom_t6(out, setw(6)).shl_usize(count);
            let percent: f64 = 100.0 * count as f64 / fct_count as f64;
            print_str(
                print___iom_t5(
                    print___iom_t6(print_str(out, c"  (".p()).shl_2(Some(fixed_plain)), setw(4)),
                    setprecision_2(1),
                )
                .shl_f64(percent),
                c"%)\n".p(),
            );
            i += 1;
        }
        print_i8(print_str(out, c"Total function count: ".p()).shl_usize(fct_count), b'\n' as i8);
        print_str(
            print_str(out, c"Average size per function: ".p()).shl_usize(self.total_bytes / fct_count),
            c" bytes\n".p(),
        );
    }
}

impl rt::Destroy for FunctionStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionStatistics) { FunctionStatistics::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConverter {
    pub allocator: AccountingAllocator,
    pub output: FormatConverterOutput,
    pub out: Ptr<ostream>,
    pub status: FormatConverterStatus,
    pub print_offsets: bool,
    pub raw_bytes: vector<u8, allocator<u8>>,
    pub wire_bytes: ModuleWireBytes,
    pub module: shared_ptr<WasmModule>,
    pub offsets_provider: unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>,
    pub names_provider: unique_ptr<NamesProvider, default_delete<NamesProvider>>,
}

impl FormatConverter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.names_provider.destroy::<(), (), (), ()>();
        self.offsets_provider.destroy::<(), (), (), ()>();
        self.module.destroy();
        self.raw_bytes.destroy();
        self.output.destroy();
        self.allocator.destroy();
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
    pub filestream: OptionalOfstream,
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
    pub unsafe fn construct(&self, mut filename: Ptr<i8>) {
        self.filestream.construct();
        if strcmp(filename.raw(), c"-".as_ptr()) == 0 {
            self.m().mode = FormatConverterOutputMode::Stdout;
        } else {
            self.m().mode = FormatConverterOutputMode::File;
            self.filestream.emplace_with_2_args_3(filename.p(), Ptr::to(&mut (ios_base::OUT | ios_base::BINARY)));
            if !self.filestream.arrow_mut().is_open() {
                print_str(print_str(print_str(cerr.p(), c"Failed to open ".p()), filename), c" for writing!\n".p());
                self.m().mode = FormatConverterOutputMode::Error;
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if matches!(self.mode, FormatConverterOutputMode::File) {
            self.filestream.arrow_mut().close();
        }
        self.filestream.destroy();
    }

    #[inline]
    pub unsafe fn ok(&self) -> bool { !matches!(self.mode, FormatConverterOutputMode::Error) }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<ostream> {
        if matches!(self.mode, FormatConverterOutputMode::File) {
            self.filestream.value_mut_2().cast()
        } else {
            cout.p()
        }
    }
}

impl FormatConverter {
    #[inline]
    pub unsafe fn construct(&self, input: Ptr<i8>, output: Ptr<i8>, print_offsets: bool) {
        self.allocator.construct();
        self.output.construct(output);
        self.m().out = self.output.get();
        self.m().status = FormatConverterStatus::NotReady;
        self.m().print_offsets = print_offsets;
        self.m().raw_bytes = vector::<u8, allocator<u8>>::new();
        self.m().wire_bytes = ModuleWireBytes::new(Vector::new());
        self.m().module = <shared_ptr<WasmModule>>::new();
        self.m().offsets_provider = unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::new();
        self.m().names_provider = unique_ptr::<NamesProvider, default_delete<NamesProvider>>::new();
        if !self.output.ok() {
            return;
        }
        if !self.load_file(Ptr::to(&mut rt::scoped(string::with_value(input, rt::zeroed!(allocator<i8>))).0)) {
            return;
        }
        self.m().wire_bytes = ModuleWireBytes::new(self.raw_bytes());
        self.m().status = FormatConverterStatus::IoInitialized;
        self.offsets_provider.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(allocate_offsets_provider()).0));
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module_for_disassembler(self.raw_bytes(), self.offsets_provider.get().cast())
        );
        if result.failed() {
            let error = result.error();
            print_str(
                print_str(
                    print_string(print_str(cerr.p(), c"Decoding error: ".p()), error.message()),
                    c" at offset ".p(),
                )
                .shl_u32((*error).offset()),
                c"\n".p(),
            );
            return;
        }
        self.m().status = FormatConverterStatus::ModuleReady;
        self.module.assign(*result.value());
        self.names_provider.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_names_provider(self.module.get(), self.raw_bytes())).0,
        ));
    }

    #[inline]
    pub unsafe fn status(&self) -> FormatConverterStatus { self.status }

    #[inline]
    pub unsafe fn list_functions(&self) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        let m = self.module();
        let num_functions = m.functions.size() as u32;
        let small_function_percentage =
            self.module.num_small_functions.to_value() as f64 * 100.0 / self.module.num_declared_functions as f64;
        print_str(
            print_str(
                print_str(
                    print_str(print_str(self.out, c"There are ".p()).shl_u32(num_functions), c" functions (".p())
                        .shl_u32(m.num_imported_functions),
                    c" imported, ".p(),
                )
                .shl_u32(m.num_declared_functions),
                c" locally defined; ".p(),
            )
            .shl_f64(small_function_percentage),
            c"% of them \"small\"); the following have names:\n".p(),
        );
        for i in 0..num_functions {
            rt::object!(sb = StringBuilder::construct());
            self.names().print_function_name(
                sb,
                i,
                FunctionNamesBehavior::WasmInternal,
                IndexAsComment::DontPrintIndex,
            );
            if sb.length() == 0 {
                continue;
            }
            rt::scoped!(string, name = string::with_value_and_n(sb.start(), sb.length(), rt::zeroed!(allocator<i8>)));
            print_str(print_string(print_str(self.out.shl_u32(i), c" ".p()), name.p()), c"\n".p());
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
    pub unsafe fn sort_and_print_sig_uses(&self, uses: Ptr<MapU32U32>, module: Ptr<WasmModule>, kind: Ptr<i8>) {
        rt::scoped!(
            VectorU32PairU32,
            sig_uses_vector = VectorU32PairU32::with_first_first_2(uses.begin_mut_2(), uses.end_mut_3())
        );
        sort_with_comp::<
            _,
            Option<unsafe fn(usize, usize) -> bool>,
            Ptr<pair<u32, u32>>,
            _,
            _,
            __unwrap_iter_impl<__wrap_iter<Ptr<pair<u32, u32>>>>,
        >(sig_uses_vector.begin_mut(), sig_uses_vector.end_mut(), Some(Self::sig_uses_vector_comparison_plain));
        print_str(
            print_str(self.out.shl_usize(sig_uses_vector.size()), c" different signatures get used by ".p()),
            kind,
        )
        .shl(Some(endl_plain));
        for sig_use in rt::values(sig_uses_vector.begin_mut().__i, sig_uses_vector.end_mut().__i) {
            let sig_index = sig_use.first;
            let use_count = sig_use.second;
            let sig = module.signature(ModuleTypeIndex { base: TypeIndex { index: sig_index } });
            print_function_sig(
                print_str(
                    print_str(print_str(self.out.shl_u32(use_count), c" ".p()), kind),
                    c" use the signature ".p(),
                ),
                sig,
            )
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn list_signatures(&self) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        let m = self.module();
        let num_functions = m.functions.size() as u32;
        rt::object!(sig_uses = MapU32U32::construct());
        rt::object!(export_sig_uses = MapU32U32::construct());
        for i in 0..num_functions {
            let f = m.functions.index(i as usize);
            let p = sig_uses.index_copy_2(f.sig_index.index.p());
            *p.m() = (*p).wrapping_add(1);
            if f.exported {
                let p_2 = export_sig_uses.index_copy_2(f.sig_index.index.p());
                *p_2.m() = (*p_2).wrapping_add(1);
            }
        }
        {
            rt::object!(MapU32U32, t = MapU32U32::construct_copy_map::<pair<u32, u32>>(sig_uses));
            self.sort_and_print_sig_uses(t, m, c"functions".p());
        }
        self.out.shl(Some(endl_plain));
        rt::object!(MapU32U32, t = MapU32U32::construct_copy_map::<pair<u32, u32>>(export_sig_uses));
        self.sort_and_print_sig_uses(t, m, c"exported functions".p());
    }

    #[inline]
    pub unsafe fn section_stats(&self) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        rt::scoped!(Decoder, decoder = Decoder::new(self.raw_bytes(), 0));
        decoder.consume_bytes(Self::MODULE_HEADER_SIZE as u32, c"module header".p());
        let module_size = self.raw_bytes().size() as u32;
        let digits = get_num_digits(module_size);
        let min_name_length: usize = 8;
        // 18 = kMinNameLength + strlen(" section: ").
        print_str(print___iom_t6(self.out, setw(18)).shl_2(Some(left_plain)), c"Module size: ".p());
        print_str(
            print___iom_t6(self.out, setw(digits)).shl_2(Some(right_plain)).shl_u32(module_size),
            c" bytes\n".p(),
        );
        let it = WasmSectionIterator::new(decoder.p(), *NO_TRACE.p());
        while it.more() {
            let name = section_name(it.section_code());
            let mut name_len: usize = rt::strlen(name);
            print_str(print_str(self.out, section_name(it.section_code())), c" section: ".p());
            while name_len < min_name_length {
                print_str(self.out, c" ".p());
                name_len += 1;
            }
            let length = it.section_length();
            print_str(
                print___iom_t6(self.out, setw(if name_len > min_name_length { 0 } else { digits })).shl_u32(length),
                c" bytes / ".p(),
            );
            print___iom_t6(print___iom_t5(self.out.shl_2(Some(fixed_plain)), setprecision_2(1)), setw(4))
                .shl_f64(100.0 * length as f64 / module_size as f64);
            print_str(self.out, c"% of total\n".p());
            it.advance(true);
        }
    }

    #[inline]
    pub unsafe fn strip(&self) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        rt::scoped!(Decoder, decoder = Decoder::new(self.raw_bytes(), 0));
        self.out.write(decoder.pc().cast(), Self::MODULE_HEADER_SIZE as isize);
        decoder.consume_bytes(Self::MODULE_HEADER_SIZE as u32, c"skip".p());
        let it = WasmSectionIterator::new(decoder.p(), *NO_TRACE.p());
        while it.more() {
            'next: {
                if it.section_code() == NAME_SECTION_CODE {
                    break 'next;
                }
                self.out.write(it.section_start().cast(), it.section_length() as isize);
            }
            it.advance(true);
        }
    }

    #[inline]
    pub unsafe fn instruction_stats(&self) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        rt::object!(zone = Zone::construct(self.allocator.p(), c"disassembler".p()));
        rt::object!(stats = InstructionStatistics::construct());
        let mut i = self.module().num_imported_functions;
        while (i as usize) < self.module().functions.size() {
            {
                let func = self.module().functions.index(i as usize);
                let mut detected = WasmDetectedFeatures::new();
                let code = self.wire_bytes.get_function_bytes(func);
                rt::object!(
                    d = ExtendedFunctionDis::construct(
                        zone,
                        self.module(),
                        i,
                        detected.p(),
                        func.sig,
                        code.begin(),
                        code.end(),
                        func.code.offset(),
                        self.wire_bytes,
                        self.names()
                    )
                );
                d.collect_instruction_stats(stats);
                stats.record_code_size(code.size());
            }
            i = i.wrapping_add(1);
        }
        stats.write_to(self.out);
    }

    #[inline]
    pub unsafe fn function_stats(&self, bucket_size: usize, bucket_count: usize) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        rt::scoped!(FunctionStatistics, stats = FunctionStatistics::new(bucket_size, bucket_count));
        let mut i = self.module().num_imported_functions;
        while (i as usize) < self.module().functions.size() {
            let func = self.module().functions.index(i as usize);
            stats.add_function(self.wire_bytes.get_function_bytes(func).size());
            i = i.wrapping_add(1);
        }
        stats.write_to(self.out);
    }

    #[inline]
    pub unsafe fn type_stats(&self) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        let count = |value: u32, list: Ptr<vector<u32, allocator<u32>>>| {
            if list.size() <= value as usize {
                list.resize_with_value(value.wrapping_add(1) as usize, Ptr::to(&mut 0));
            }
            let p = list.index_mut(value as usize);
            *p.m() = (*p).wrapping_add(1);
        };
        let num_types = self.module().types.size() as u32;
        let mut num_structs: u32 = 0;
        let mut num_arrays: u32 = 0;
        let mut num_funcs: u32 = 0;
        let mut num_conts: u32 = 0;
        let mut num_has_descriptor: u32 = 0;
        let mut num_is_descriptor: u32 = 0;
        let mut num_with_super: u32 = 0;
        let mut num_final: u32 = 0;
        let mut num_shared: u32 = 0;
        rt::scoped!(vector<u32, allocator<u32>>, field_counts = vector::<u32, allocator<u32>>::new());
        rt::scoped!(vector<u32, allocator<u32>>, params = vector::<u32, allocator<u32>>::new());
        rt::scoped!(vector<u32, allocator<u32>>, results = vector::<u32, allocator<u32>>::new());
        rt::scoped!(vector<u32, allocator<u32>>, depths = vector::<u32, allocator<u32>>::new());
        let range = self.module().types.p();
        for type_ in rt::each(range.begin().__i, range.end().__i) {
            if type_.supertype.valid() {
                num_with_super = num_with_super.wrapping_add(1);
            }
            if type_.has_descriptor() {
                num_has_descriptor = num_has_descriptor.wrapping_add(1);
            }
            if type_.is_descriptor() {
                num_is_descriptor = num_is_descriptor.wrapping_add(1);
            }
            if type_.is_final {
                num_final = num_final.wrapping_add(1);
            }
            if *type_.is_shared.to_ref() {
                num_shared = num_shared.wrapping_add(1);
            }
            count(type_.subtyping_depth as u32, depths.p());
            match type_.kind {
                TypeDefinition::FUNCTION => {
                    num_funcs = num_funcs.wrapping_add(1);
                    count(type_.function_sig.parameter_count() as u32, params.p());
                    count(type_.function_sig.return_count() as u32, results.p());
                }
                TypeDefinition::STRUCT => {
                    num_structs = num_structs.wrapping_add(1);
                    count((*type_.struct_type()).field_count(), field_counts.p());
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
        rt::dcheck!(num_types == num_structs.wrapping_add(num_arrays).wrapping_add(num_funcs).wrapping_add(num_conts));
        print_str(self.out.shl_u32(num_types), c" types\n".p());
        print_str(self.out.shl_u32(num_final), c" types are final\n".p());
        print_str(self.out.shl_u32(num_shared), c" types are shared\n".p());
        print_str(self.out.shl_u32(num_has_descriptor), c" types have a descriptor\n".p());
        print_str(self.out.shl_u32(num_is_descriptor), c" types are descriptors\n".p());
        print_str(print_str(self.out, c"\n".p()).shl_u32(num_with_super), c" types have a supertype:\n".p());
        let mut i: usize = 1;
        while i < depths.size() {
            'next: {
                let count_2 = *depths.index_mut(i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    print_str(print_str(self.out, c" - ".p()).shl_u32(count_2), c" types have subtyping depth ".p())
                        .shl_usize(i),
                    c"\n".p(),
                );
            }
            i += 1;
        }
        print_str(print_str(self.out, c"\n".p()).shl_u32(num_arrays), c" array types\n".p());
        print_str(print_str(self.out, c"\n".p()).shl_u32(num_conts), c" continuation types\n".p());
        print_str(
            print_str(self.out, c"\n".p()).shl_u32(num_structs),
            c" struct types, field count distribution:\n".p(),
        );
        let mut i: usize = 0;
        while i < field_counts.size() {
            'next: {
                let count_2 = *field_counts.index_mut(i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    print_str(print_str(self.out, c" - ".p()).shl_u32(count_2), c" structs have ".p()).shl_usize(i),
                    c" fields\n".p(),
                );
            }
            i += 1;
        }
        print_str(print_str(self.out, c"\n".p()).shl_u32(num_funcs), c" function types, signature distribution:\n".p());
        let mut i: usize = 0;
        while i < params.size() {
            'next: {
                let count_2 = *params.index_mut(i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    print_str(print_str(self.out, c" - ".p()).shl_u32(count_2), c" functions have ".p()).shl_usize(i),
                    c" parameters\n".p(),
                );
            }
            i += 1;
        }
        print_str(self.out, c"\n".p());
        let mut i: usize = 0;
        while i < results.size() {
            'next: {
                let count_2 = *results.index_mut(i);
                if count_2 == 0 {
                    break 'next;
                }
                print_str(
                    print_str(print_str(self.out, c" - ".p()).shl_u32(count_2), c" functions have ".p()).shl_usize(i),
                    c" results\n".p(),
                );
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn disassemble_function(&self, func_index: u32, mode: OutputMode) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        rt::object!(sb = MultiLineStringBuilder::construct());
        if func_index as usize >= self.module().functions.size() {
            shl(sb.cast(), c"Invalid function index!\n".p());
            return;
        }
        if func_index < self.module().num_imported_functions {
            shl(sb.cast(), c"Can't disassemble imported functions!\n".p());
            return;
        }
        let func = self.module().functions.index(func_index as usize);
        rt::object!(zone = Zone::construct(self.allocator.p(), c"disassembler".p()));
        let mut detected = WasmDetectedFeatures::new();
        let code = self.wire_bytes.get_function_bytes(func);
        rt::object!(
            d = ExtendedFunctionDis::construct(
                zone,
                self.module(),
                func_index,
                detected.p(),
                func.sig,
                code.begin(),
                code.end(),
                func.code.offset(),
                self.wire_bytes,
                self.names()
            )
        );
        sb.set_current_line_bytecode_offset(func.code.offset());
        if matches!(mode, OutputMode::Wat) {
            d.decode_as_wat(sb, Indentation::new(0, 1), FunctionHeader::PrintHeader, Ptr::null());
        } else if matches!(mode, OutputMode::HexDump) {
            d.hex_dump(sb, FunctionHeader::PrintHeader);
        }
        // Print any types that were used by the function.
        sb.next_line(0);
        // If we ever want to support disassembling more than one function, we
        // should find a way to reuse the {offsets_provider} (which is currently
        // consumed and released by the {ModuleDisassembler}).
        rt::object!(
            md = ModuleDisassembler::construct(
                sb,
                self.module(),
                self.names(),
                self.wire_bytes,
                self.allocator.p(),
                unique_ptr::new_move(self.offsets_provider.p()),
                Ptr::null()
            )
        );
        let range = d.used_types();
        let begin = range.begin_mut_2();
        let end = range.end_mut_2();
        while tree::ne_tree_const_iterator(begin, end) {
            let type_index = *begin.deref();
            md.print_type_definition(type_index, Indentation::new(0, 1), IndexAsComment::IndexAsComment);
            begin.inc();
        }
        sb.write_to(self.out, self.print_offsets, Ptr::null());
    }

    #[inline]
    pub unsafe fn wat_for_module(&self) {
        rt::dcheck!(matches!(self.status, FormatConverterStatus::ModuleReady));
        rt::object!(sb = MultiLineStringBuilder::construct());
        rt::object!(
            md = ModuleDisassembler::construct(
                sb,
                self.module(),
                self.names(),
                self.wire_bytes,
                self.allocator.p(),
                unique_ptr::new_move(self.offsets_provider.p()),
                Ptr::null()
            )
        );
        // 100 GB is an approximation of "unlimited".
        let max_mb: usize = 100_000;
        md.print_module(Indentation::new(0, 2), max_mb);
        sb.write_to(self.out, self.print_offsets, Ptr::null());
    }

    #[inline]
    pub unsafe fn hexdump_for_module(&self) {
        rt::dcheck!(!matches!(self.status, FormatConverterStatus::NotReady));
        rt::dcheck!(
            !matches!(self.status, FormatConverterStatus::IoInitialized)
                || (self.module().is_null() && self.names().is_null())
        );
        rt::object!(sb = MultiLineStringBuilder::construct());
        rt::object!(
            md = HexDumpModuleDis::construct(sb, self.module(), self.names(), self.wire_bytes, self.allocator.p())
        );
        md.print_module();
        sb.write_to(self.out, self.print_offsets, Ptr::null());
    }

    #[inline]
    pub unsafe fn mjsunit(&self) {
        rt::dcheck!(!matches!(self.status, FormatConverterStatus::NotReady));
        rt::dcheck!(
            !matches!(self.status, FormatConverterStatus::IoInitialized)
                || (self.module().is_null() && self.names().is_null())
        );
        rt::object!(sb = MultiLineStringBuilder::construct());
        rt::object!(
            md = MjsunitModuleDis::construct(
                sb,
                self.module(),
                self.names(),
                self.wire_bytes,
                self.allocator.p(),
                false
            )
        );
        md.print_module(string_view::new(), true);
        // Printing offsets into mjsunit test cases is not (yet?) supported:
        // the MultiLineStringBuilder doesn't know how to emit them in a
        // JS-compatible way, so the MjsunitModuleDis doesn't even collect them.
        let offsets = false;
        sb.write_to(self.out, offsets, Ptr::null());
    }

    pub const MODULE_HEADER_SIZE: i32 = 8;

    #[inline]
    pub unsafe fn load_file(&self, path: Ptr<string>) -> bool {
        if eq_str(path, c"-".p()) {
            return self.load_file_from_stream(cin.p());
        }
        rt::object!(input = ifstream::construct_with_value_string(path, ios_base::BINARY));
        if !input.is_open() {
            print_str(print_string(print_str(cerr.p(), c"Failed to open ".p()), path), c"!\n".p());
            return false;
        }
        self.load_file_from_stream(input.cast())
    }

    #[inline]
    pub unsafe fn load_file_from_stream(&self, input: Ptr<istream>) -> bool {
        let c0 = input.get();
        let c1 = input.get();
        let c2 = input.get();
        let c3 = input.peek();
        input.putback(c2 as i8);
        input.putback(c1 as i8);
        input.putback(c0 as i8);
        if c0 == 0 && c1 == b'a' as i32 && c2 == b's' as i32 && c3 == b'm' as i32 {
            // Wasm binary module.
            self.raw_bytes.assign_move(Ptr::to(
                &mut rt::scoped(vector::<u8, allocator<u8>>::with_first(
                    istreambuf_iterator::from_istream(input),
                    istreambuf_iterator::new(),
                ))
                .0,
            ));
            return true;
        }
        loop {
            let result = self.try_parse_literal(input, self.raw_bytes.p());
            if matches!(result, ParseLiteralResult::Success) {
                return true;
            }
            if matches!(result, ParseLiteralResult::EOF) {
                break;
            }
            rt::dcheck!(matches!(result, ParseLiteralResult::TryNext));
            self.raw_bytes.clear();
        }
        print_str(cerr.p(), c"That's not a Wasm module!\n".p());
        false
    }

    #[inline]
    pub unsafe fn is_whitespace(&self, c: i32) -> bool {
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
        &self,
        input: Ptr<istream>,
        output_bytes: Ptr<vector<u8, allocator<u8>>>,
    ) -> ParseLiteralResult {
        let mut c = input.get();
        // Skip anything before the first opening '['.
        while c != b'[' as i32 && c != -1 {
            c = input.get();
        }
        let mut state = TryParseLiteralState::BeforeValue;
        let mut value: i32 = 0;
        loop {
            c = input.get();
            // Skip whitespace, except inside values.
            if (state as i32) < TryParseLiteralState::Decimal as i32 {
                while self.is_whitespace(c) {
                    c = input.get();
                }
            }
            // End of file before ']' is unexpected = invalid.
            if c == -1 {
                return ParseLiteralResult::EOF;
            }
            // Skip comments.
            if c == b'/' as i32 && input.peek() == b'/' as i32 {
                // Line comment. Skip until '\n'.
                loop {
                    c = input.get();
                    if !(c != b'\n' as i32 && c != -1) {
                        break;
                    }
                }
                continue;
            }
            if c == b'/' as i32 && input.peek() == b'*' as i32 {
                // Block comment. Skip until "*/".
                input.get(); // Consume '*' of opening "/*".
                loop {
                    c = input.get();
                    if c == b'*' as i32 && input.peek() == b'/' as i32 {
                        input.get(); // Consume '/'.
                        break;
                    }
                    if c == -1 {
                        break;
                    }
                }
                continue;
            }
            if matches!(state, TryParseLiteralState::BeforeValue) {
                if c == b'0' as i32 && (input.peek() == b'x' as i32 || input.peek() == b'X' as i32) {
                    input.get(); // Consume the 'x'.
                    state = TryParseLiteralState::Hex;
                    continue;
                }
                if c >= b'0' as i32 && c <= b'9' as i32 {
                    state = TryParseLiteralState::Decimal;
                    // Fall through to handling Decimal below.
                } else if c == b']' as i32 {
                    return if output_bytes.size() > 8 {
                        ParseLiteralResult::Success
                    } else {
                        ParseLiteralResult::TryNext
                    };
                } else {
                    return if c == -1 { ParseLiteralResult::EOF } else { ParseLiteralResult::TryNext };
                }
            }
            rt::dcheck!(matches!(
                state,
                TryParseLiteralState::Decimal | TryParseLiteralState::Hex | TryParseLiteralState::AfterValue
            ));
            if c == b',' as i32 {
                rt::dcheck!(value < 256);
                output_bytes.push_back_move(value as u8);
                state = TryParseLiteralState::BeforeValue;
                value = 0;
                continue;
            }
            if c == b']' as i32 {
                rt::dcheck!(value < 256);
                output_bytes.push_back_move(value as u8);
                return if output_bytes.size() > 8 { ParseLiteralResult::Success } else { ParseLiteralResult::TryNext };
            }
            if matches!(state, TryParseLiteralState::AfterValue) {
                // Didn't take the ',' or ']' paths above, anything else is invalid.
                rt::dcheck!(c != b',' as i32 && c != b']' as i32);
                return if c == -1 { ParseLiteralResult::EOF } else { ParseLiteralResult::TryNext };
            }
            rt::dcheck!(matches!(state, TryParseLiteralState::Decimal | TryParseLiteralState::Hex));
            if self.is_whitespace(c) {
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
    pub unsafe fn raw_bytes(&self) -> Vector<u8> { vector_of_vector_2(self.raw_bytes.p()) }

    #[inline]
    pub unsafe fn module(&self) -> Ptr<WasmModule> { self.module.get() }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<NamesProvider> { self.names_provider.get() }
}

impl rt::Destroy for FormatConverter {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormatConverter) { FormatConverter::destroy(&*this) }
}

impl DumpingModuleDecoder {
    pub unsafe fn construct(&self, wire_bytes: ModuleWireBytes, module_dis: Ptr<HexDumpModuleDis>) {
        self.m().vptr = Ptr::new(rt::table!(DUMPING_MODULE_DECODER_VTABLE));
        ModuleDecoderImpl::construct(
            self,
            WasmEnabledFeatures::all(),
            wire_bytes.module_bytes(),
            self.unused_detected_features.p(),
            module_dis.cast(),
        );
        self.m().vptr = Ptr::new(rt::table!(DUMPING_MODULE_DECODER_VTABLE));
        self.m().unused_detected_features = WasmDetectedFeatures::new();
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
    pub input: Ptr<i8>,
    pub output: Ptr<i8>,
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
            input: Ptr::null(),
            output: Ptr::null(),
            action: Action::Unset,
            func_index: -1,
            offsets: false,
            fct_bucket_size: 100,
            fct_bucket_count: 20,
        }
    }
}

pub unsafe fn parse_int(s: Ptr<i8>, out: Ptr<i32>) -> bool {
    let mut end = Ptr::<i8>::null();
    if *s.add(0) == 0 {
        return false;
    }
    *__errno_location() = 0;
    let l = strtol(s.raw(), end.p().raw(), 10);
    if *__errno_location() != 0 || *end != 0 || l > i32::MAX as isize || l < i32::MIN as isize {
        return false;
    }
    *out.m() = l as i32;
    true
}

pub unsafe fn parse_options(argc: i32, argv: Ptr<Ptr<i8>>, options: Ptr<Options>) -> i32 {
    let mut i: i32 = 1;
    while i < argc {
        if strcmp((*argv.offset(i as isize)).raw(), c"--help".as_ptr()) == 0
            || strcmp((*argv.offset(i as isize)).raw(), c"-h".as_ptr()) == 0
            || strcmp((*argv.offset(i as isize)).raw(), c"help".as_ptr()) == 0
        {
            options.m().action = Action::Help;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--list-functions".as_ptr()) == 0 {
            options.m().action = Action::ListFunctions;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--list-signatures".as_ptr()) == 0 {
            options.m().action = Action::ListSignatures;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--section-stats".as_ptr()) == 0 {
            options.m().action = Action::SectionStats;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--instruction-stats".as_ptr()) == 0 {
            options.m().action = Action::InstructionStats;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--function-stats".as_ptr()) == 0 {
            options.m().action = Action::FunctionStats;
            if i < argc - 1 && parse_int(*argv.offset((i + 1) as isize), options.fct_bucket_size.p()) {
                i += 1;
                if options.fct_bucket_size <= 0 {
                    print_str(
                        cerr.p(),
                        c"invalid argument for --function-stats: bucket size may not be negative\n".p(),
                    );
                    return print_help(argv);
                }
            }
            if i < argc - 1 && parse_int(*argv.offset((i + 1) as isize), options.fct_bucket_count.p()) {
                i += 1;
                if options.fct_bucket_count <= 0 {
                    print_str(
                        cerr.p(),
                        c"invalid argument for --function-stats: bucket count may not be negative\n".p(),
                    );
                    return print_help(argv);
                }
            }
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--type-stats".as_ptr()) == 0 {
            options.m().action = Action::TypeStats;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--full-wat".as_ptr()) == 0 {
            options.m().action = Action::FullWat;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--full-hexdump".as_ptr()) == 0 {
            options.m().action = Action::FullHexdump;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--mjsunit".as_ptr()) == 0 {
            options.m().action = Action::Mjsunit;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--single-wat".as_ptr()) == 0 {
            options.m().action = Action::SingleWat;
            if i == argc - 1
                || !parse_int(
                    *argv.offset({
                        i = i.wrapping_add(1);
                        i
                    } as isize),
                    options.func_index.p(),
                )
            {
                return print_help(argv);
            }
        } else if strncmp((*argv.offset(i as isize)).raw(), c"--single-wat=".as_ptr(), 13) == 0 {
            options.m().action = Action::SingleWat;
            if !parse_int((*argv.offset(i as isize)).add(13), options.func_index.p()) {
                return print_help(argv);
            }
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--single-hexdump".as_ptr()) == 0 {
            options.m().action = Action::SingleHexdump;
            if i == argc - 1
                || !parse_int(
                    *argv.offset({
                        i = i.wrapping_add(1);
                        i
                    } as isize),
                    options.func_index.p(),
                )
            {
                return print_help(argv);
            }
        } else if strncmp((*argv.offset(i as isize)).raw(), c"--single-hexdump=".as_ptr(), 17) == 0 {
            if !parse_int((*argv.offset(i as isize)).add(17), options.func_index.p()) {
                return print_help(argv);
            }
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--strip".as_ptr()) == 0 {
            options.m().action = Action::Strip;
        } else if strcmp((*argv.offset(i as isize)).raw(), c"-o".as_ptr()) == 0 {
            if i == argc - 1 {
                return print_help(argv);
            }
            i = i.wrapping_add(1);
            options.m().output = *argv.offset(i as isize);
        } else if strncmp((*argv.offset(i as isize)).raw(), c"-o=".as_ptr(), 3) == 0 {
            options.m().output = (*argv.offset(i as isize)).add(3);
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--output".as_ptr()) == 0 {
            if i == argc - 1 {
                return print_help(argv);
            }
            i = i.wrapping_add(1);
            options.m().output = *argv.offset(i as isize);
        } else if strncmp((*argv.offset(i as isize)).raw(), c"--output=".as_ptr(), 9) == 0 {
            options.m().output = (*argv.offset(i as isize)).add(9);
        } else if strcmp((*argv.offset(i as isize)).raw(), c"--offsets".as_ptr()) == 0 {
            options.m().offsets = true;
        } else if !options.input.is_null() {
            return print_help(argv);
        } else {
            options.m().input = *argv.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    // When piping data into wami, specifying the input as "-" is optional.
    if options.input.is_null() && isatty(0) == 0 {
        options.m().input = c"-".p();
    }
    if options.output.is_null() {
        // Refuse to send binary data to the terminal.
        if matches!(options.action, Action::Strip) {
            // Piping binary output to another command is okay.
            if isatty(1) != 0 {
                return print_help(argv);
            }
        }
        options.m().output = c"-".p(); // Default output: stdout.
    }
    if matches!(options.action, Action::Unset) || options.input.is_null() {
        return print_help(argv);
    }
    0
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    let mut options = Options::new();
    if parse_options(argc, argv, options.p()) != 0 {
        return 1;
    }
    if matches!(options.action, Action::Help) {
        print_help(argv);
        return 0;
    }
    // Bootstrap the basics.
    if !V8::initialize_icu_default_location(*argv.add(0), Ptr::null()) {
        print_str(cerr.p(), c"Failed to initialize ICU".p()).shl(Some(endl_plain));
        return 1;
    }
    V8::initialize_external_startup_data(*argv.add(0));
    rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
    V8::initialize_platform(platform.get());
    V8::initialize();
    rt::object!(fc = FormatConverter::construct(options.input, options.output, options.offsets));
    if matches!(fc.status(), FormatConverterStatus::NotReady) {
        return 1;
    }
    // Allow hex dumping invalid modules.
    if !matches!(fc.status(), FormatConverterStatus::ModuleReady) && !matches!(options.action, Action::FullHexdump) {
        print_str(cerr.p(), c"Consider using --full-hexdump to learn more.\n".p());
        return 1;
    }
    match options.action {
        Action::ListFunctions => {
            fc.list_functions();
        }
        Action::ListSignatures => {
            fc.list_signatures();
        }
        Action::SectionStats => {
            fc.section_stats();
        }
        Action::InstructionStats => {
            fc.instruction_stats();
        }
        Action::FunctionStats => {
            fc.function_stats(options.fct_bucket_size as usize, options.fct_bucket_count as usize);
        }
        Action::TypeStats => {
            fc.type_stats();
        }
        Action::SingleWat => {
            fc.disassemble_function(options.func_index as u32, OutputMode::Wat);
        }
        Action::SingleHexdump => {
            fc.disassemble_function(options.func_index as u32, OutputMode::HexDump);
        }
        Action::FullWat => {
            fc.wat_for_module();
        }
        Action::FullHexdump => {
            fc.hexdump_for_module();
        }
        Action::Mjsunit => {
            fc.mjsunit();
        }
        Action::Strip => {
            fc.strip();
        }
        Action::Help | Action::Unset => {
            unreachable!();
        }
    }
    V8::dispose();
    V8::dispose_platform();
    0
}
