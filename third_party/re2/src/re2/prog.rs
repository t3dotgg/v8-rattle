// Copyright 2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prog.cc, third_party/re2/src/re2/prog.h

use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::call_once::once_flag;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3, FormatSpecTemplate655355_917503_2,
};
use crate::lib::absl::strings::str_format::{str_format_i32, str_format_with_2_args, str_format_with_arg};
use crate::lib::algorithm::{find_if, sort_with_comp_ptr, sort_wrap_iter, unique};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_ptr};
use crate::lib::memory::allocator;
use crate::lib::string::{memchr, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairI32, VectorI32Vector, vector};
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{str_format, str_format_u8};
use crate::third_party::re2::src::re2::bitmap256::Bitmap256;
use crate::third_party::re2::src::re2::dfa::DFA;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::sparse_array::{IndexValue, SparseArray};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use rt::{Place as _, Ptr, Text as _};

// Compiled representation of regular expressions.
// See regexp.h for the Regexp class, which represents a regular
// expression symbolically.

/// Opcodes for Inst
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstOp {
    /// choose between out and out1
    InstAlt = 0,
    /// Alt: out is [00-FF] and back, out1 is match; or vice versa.
    InstAltMatch,
    /// next (possible case-folded) byte must be in [lo, hi]
    InstByteRange,
    /// capturing parenthesis number cap
    InstCapture,
    /// empty-width special (^ $ ...); bit(s) set in empty
    InstEmptyWidth,
    /// found a match!
    InstMatch,
    /// no-op; occasionally unavoidable
    InstNop,
    /// never match; occasionally unavoidable
    InstFail,
    NumInst,
}

impl InstOp {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NumInst as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Bit flags for empty-width specials
pub type EmptyOp = u32;
/// ^ - beginning of line
pub const EMPTY_BEGIN_LINE: EmptyOp = 1 << 0;
/// $ - end of line
pub const EMPTY_END_LINE: EmptyOp = 1 << 1;
/// \A - beginning of text
pub const EMPTY_BEGIN_TEXT: EmptyOp = 1 << 2;
/// \z - end of text
pub const EMPTY_END_TEXT: EmptyOp = 1 << 3;
/// \b - word boundary
pub const EMPTY_WORD_BOUNDARY: EmptyOp = 1 << 4;
/// \B - not \b
pub const EMPTY_NON_WORD_BOUNDARY: EmptyOp = 1 << 5;
pub const EMPTY_ALL_FLAGS: EmptyOp = (1 << 6) - 1;

/// Compiled form of regexp program.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prog {
    /// regexp has explicit start anchor
    pub anchor_start: bool,
    /// regexp has explicit end anchor
    pub anchor_end: bool,
    /// whether program runs backward over input
    pub reversed: bool,
    /// has Flatten been called?
    pub did_flatten: bool,
    /// has is_one_pass been called?
    pub did_onepass: bool,
    /// entry point for program
    pub start: i32,
    /// unanchored entry point for program
    pub start_unanchored: i32,
    /// number of instructions
    pub size: i32,
    /// bytemap[x] < bytemap_range
    pub bytemap_range: i32,
    /// whether prefix is case-insensitive
    pub prefix_foldcase: bool,
    /// size of prefix (0 if no prefix)
    pub prefix_size: usize,
    /// "Shift DFA" for prefix
    pub prefix_dfa: Ptr<usize>,
    /// count of lists (see above)
    pub list_count: i32,
    /// count of instructions by opcode
    pub inst_count: [i32; InstOp::NumInst as usize],
    /// sparse array enumerating list heads
    /// not populated if size is overly large
    pub list_heads: PODArray<u16>,
    /// upper bound (inclusive) on text.size()
    pub bit_state_text_max_size: usize,
    /// pointer to instruction array
    pub inst: PODArray<ProgInst>,
    /// data for OnePass nodes
    pub onepass_nodes: PODArray<u8>,
    /// Maximum memory for DFAs.
    pub dfa_mem: isize,
    /// DFA cached for kFirstMatch/kManyMatch
    pub dfa_first: Ptr<DFA>,
    /// DFA cached for kLongestMatch/kFullMatch
    pub dfa_longest: Ptr<DFA>,
    /// map from input bytes to byte classes
    pub bytemap: [u8; 256],
    pub dfa_first_once: once_flag,
    pub dfa_longest_once: once_flag,
}

impl Prog {
    /// first byte of prefix
    #[inline(always)]
    pub unsafe fn prefix_front(&self) -> Ptr<i32> { Ptr::new(&raw const self.prefix_dfa as *mut i32) }

    /// last byte of prefix
    #[inline(always)]
    pub unsafe fn prefix_back(&self) -> Ptr<i32> {
        Ptr::new(&raw const self.prefix_dfa as *mut u8).add(4).cast::<i32>()
    }
}

/// Single instruction in regexp program.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProgInst {
    /// 28 bits: out, 1 bit: last, 3 (low) bits: opcode
    pub out_opcode: u32,
    /// opcode == InstAlt
    ///   alternate next instruction
    pub out1: u32,
}

impl ProgInst {
    /// opcode == InstCapture
    ///   Index of capture register (holds text
    ///   position recorded by capturing parentheses).
    ///   For \n (the submatch for the nth parentheses),
    ///   the left parenthesis captures into register 2*n
    ///   and the right one captures into register 2*n+1.
    #[inline(always)]
    pub unsafe fn cap_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.out1 as *mut i32) }

    /// opcode == InstMatch
    ///   Match ID to identify this match (for re2::Set).
    #[inline(always)]
    pub unsafe fn match_id_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.out1 as *mut i32) }

    ///   byte range is lo_-hi_ inclusive
    #[inline(always)]
    pub unsafe fn lo_value(&self) -> Ptr<u8> { Ptr::new(&raw const self.out1 as *mut u8) }

    #[inline(always)]
    pub unsafe fn hi_value(&self) -> Ptr<u8> { Ptr::new(&raw const self.out1 as *mut u8).add(1) }

    /// 15 bits: hint, 1 (low) bit: foldcase
    #[inline(always)]
    pub unsafe fn hint_foldcase(&self) -> Ptr<u16> { Ptr::new(&raw const self.out1 as *mut u8).add(2).cast::<u16>() }

    /// opcode == InstEmptyWidth
    ///   empty is bitwise OR of kEmpty* flags above.
    #[inline(always)]
    pub unsafe fn empty_value(&self) -> Ptr<EmptyOp> { Ptr::new(&raw const self.out1 as *mut EmptyOp) }
}

impl ProgInst {
    #[inline]
    pub unsafe fn opcode(&self) -> InstOp { InstOp::from_raw(self.out_opcode & 7) }

    #[inline]
    pub unsafe fn last(&self) -> i32 { ((self.out_opcode >> 3) & 1) as i32 }

    #[inline]
    pub unsafe fn out(&self) -> i32 { (self.out_opcode >> 4) as i32 }

    #[inline]
    pub unsafe fn out1(&self) -> i32 { self.out1 as i32 }

    #[inline]
    pub unsafe fn cap(&self) -> i32 { *self.cap_value() }

    #[inline]
    pub unsafe fn lo(&self) -> i32 { *self.lo_value() as i32 }

    #[inline]
    pub unsafe fn hi(&self) -> i32 { *self.hi_value() as i32 }

    #[inline]
    pub unsafe fn foldcase(&self) -> i32 { (*self.hint_foldcase() & 1) as i32 }

    #[inline]
    pub unsafe fn hint(&self) -> i32 { *self.hint_foldcase() as i32 >> 1 }

    #[inline]
    pub unsafe fn match_id(&self) -> i32 { *self.match_id_value() }

    #[inline]
    pub unsafe fn empty(&self) -> EmptyOp { *self.empty_value() }

    #[inline]
    pub unsafe fn greedy(&self, p: Ptr<Prog>) -> bool {
        matches!(p.inst(self.out()).opcode(), InstOp::InstByteRange)
            || (matches!(p.inst(self.out()).opcode(), InstOp::InstNop)
                && matches!(p.inst(p.inst(self.out()).out()).opcode(), InstOp::InstByteRange))
    }

    /// Does this inst (an InstByteRange) match c?
    #[inline]
    pub unsafe fn matches(&self, mut c: i32) -> bool {
        if self.foldcase() != 0 && b'A' as i32 <= c && c <= b'Z' as i32 {
            c += b'a' as i32 - b'A' as i32;
        }
        *self.lo_value() as i32 <= c && c <= *self.hi_value() as i32
    }

    /// Maximum instruction id.
    /// (Must fit in out_opcode. PatchList/last steal another bit.)
    pub const MAX_INST: i32 = (1 << 28) - 1;

    #[inline]
    pub unsafe fn set_opcode(&self, opcode: InstOp) {
        self.m().out_opcode = ((self.out() << 4) | (self.last() << 3) | opcode as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_last(&self) {
        self.m().out_opcode = ((self.out() << 4) | (1 << 3) | self.opcode() as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_out(&self, out: i32) {
        self.m().out_opcode = ((out << 4) | (self.last() << 3) | self.opcode() as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_out_opcode(&self, out: i32, opcode: InstOp) {
        self.m().out_opcode = ((out << 4) | (self.last() << 3) | opcode as i32) as u32;
    }
}

/// Whether to anchor the search.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProgAnchor {
    /// match anywhere
    Unanchored,
    /// match only starting at beginning of text
    Anchored,
}

/// Kind of match to look for (for anchor != FullMatch)
///
/// LongestMatch mode finds the overall longest
/// match but still makes its submatch choices the way
/// Perl would, not in the way prescribed by POSIX.
/// The POSIX rules are much more expensive to implement,
/// and no one has needed them.
///
/// FullMatch is not strictly necessary -- we could use
/// LongestMatch and then check the length of the match -- but
/// the matching code can run faster if it knows to consider only
/// full matches.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProgMatchKind {
    /// like Perl, PCRE
    FirstMatch,
    /// like egrep or POSIX
    LongestMatch,
    /// match only entire text; implies anchor==Anchored
    FullMatch,
    /// for search_dfa, records set of matches
    ManyMatch,
}

impl Prog {
    #[inline]
    pub unsafe fn inst(&self, id: i32) -> Ptr<ProgInst> { self.inst.index(id) }

    #[inline]
    pub unsafe fn start(&self) -> i32 { self.start }

    #[inline]
    pub unsafe fn set_start(&self, start: i32) { self.m().start = start; }

    #[inline]
    pub unsafe fn start_unanchored(&self) -> i32 { self.start_unanchored }

    #[inline]
    pub unsafe fn set_start_unanchored(&self, start: i32) { self.m().start_unanchored = start; }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.size }

    #[inline]
    pub unsafe fn reversed(&self) -> bool { self.reversed }

    #[inline]
    pub unsafe fn set_reversed(&self, reversed: bool) { self.m().reversed = reversed; }

    #[inline]
    pub unsafe fn list_count(&self) -> i32 { self.list_count }

    #[inline]
    pub unsafe fn inst_count(&self, op: InstOp) -> i32 { *self.inst_count.p().cast::<i32>().offset(op as isize) }

    #[inline]
    pub unsafe fn list_heads(&self) -> Ptr<u16> { self.list_heads.data() }

    #[inline]
    pub unsafe fn bit_state_text_max_size(&self) -> usize { self.bit_state_text_max_size }

    #[inline]
    pub unsafe fn set_dfa_mem(&self, dfa_mem: isize) { self.m().dfa_mem = dfa_mem; }

    #[inline]
    pub unsafe fn anchor_start(&self) -> bool { self.anchor_start }

    #[inline]
    pub unsafe fn set_anchor_start(&self, b: bool) { self.m().anchor_start = b; }

    #[inline]
    pub unsafe fn anchor_end(&self) -> bool { self.anchor_end }

    #[inline]
    pub unsafe fn set_anchor_end(&self, b: bool) { self.m().anchor_end = b; }

    #[inline]
    pub unsafe fn bytemap_range(&self) -> i32 { self.bytemap_range }

    #[inline]
    pub unsafe fn bytemap(&self) -> Ptr<u8> { self.bytemap.p().cast() }

    #[inline]
    pub unsafe fn can_prefix_accel(&self) -> bool { self.prefix_size != 0 }

    /// Accelerates to the first likely occurrence of the prefix.
    /// Returns a pointer to the first byte or NULL if not found.
    #[inline]
    pub unsafe fn prefix_accel(&self, data: Ptr<rt::c_void>, size: usize) -> Ptr<rt::c_void> {
        if self.prefix_foldcase {
            self.prefix_accel_shift_dfa(data, size)
        } else if self.prefix_size != 1 {
            self.prefix_accel_front_and_back(data, size)
        } else {
            memchr(data, *self.prefix_front(), size)
        }
    }

    /// Returns whether byte c is a word character: ASCII only.
    /// Used by the implementation of \b and \B.
    /// This is not right for Unicode, but:
    ///   - it's hard to get right in a byte-at-a-time matching world
    ///     (the DFA has only one-byte lookahead).
    ///   - even if the lookahead were possible, the Progs would be huge.
    /// This crude approximation is the same one PCRE uses.
    #[inline]
    pub unsafe fn is_word_char(c: u8) -> bool {
        (b'A' <= c && c <= b'Z') || (b'a' <= c && c <= b'z') || (b'0' <= c && c <= b'9') || c == b'_'
    }

    /// Bit-state backtracking.  Fast on small cases but uses memory
    /// proportional to the product of the list count and the text size.
    #[inline]
    pub unsafe fn can_bit_state(&self) -> bool { !self.list_heads.data().is_null() }

    /// $0 through $4
    pub const MAX_ONE_PASS_CAPTURE: i32 = 5;
}

/// std::string_view in MSVC has iterators that aren't just pointers and
/// that don't allow comparisons between different objects - not even if
/// those objects are views into the same string! Thus, we provide these
/// conversion functions for convenience.
#[inline]
pub unsafe fn begin_ptr(s: string_view) -> Ptr<i8> { s.data() }

#[inline]
pub unsafe fn end_ptr(s: string_view) -> Ptr<i8> { s.data().add(s.size()) }

impl ProgInst {
    // Compiled regular expression representation.
    // Tested by compile_test.cc

    // Constructors per Inst opcode

    /// Constructors per opcode
    pub unsafe fn init_alt(&self, out: u32, out1: u32) {
        self.set_out_opcode(out as i32, InstOp::InstAlt);
        self.m().out1 = out1;
    }

    pub unsafe fn init_byte_range(&self, lo: i32, hi: i32, foldcase: i32, out: u32) {
        self.set_out_opcode(out as i32, InstOp::InstByteRange);
        *self.lo_value().m() = (lo & 0xFF) as u8;
        *self.hi_value().m() = (hi & 0xFF) as u8;
        *self.hint_foldcase().m() = (foldcase & 1) as u16;
    }

    pub unsafe fn init_capture(&self, cap: i32, out: u32) {
        self.set_out_opcode(out as i32, InstOp::InstCapture);
        *self.cap_value().m() = cap;
    }

    pub unsafe fn init_empty_width(&self, empty: EmptyOp, out: u32) {
        self.set_out_opcode(out as i32, InstOp::InstEmptyWidth);
        *self.empty_value().m() = empty;
    }

    pub unsafe fn init_match(&self, id: i32) {
        self.set_opcode(InstOp::InstMatch);
        *self.match_id_value().m() = id;
    }

    pub unsafe fn init_nop(&self, out: u32) { self.set_opcode(InstOp::InstNop); }

    pub unsafe fn init_fail(&self) { self.set_opcode(InstOp::InstFail); }

    /// Returns string representation for debugging.
    pub unsafe fn dump(&self, ret: Ptr<string>) {
        match self.opcode() {
            InstOp::InstAlt => {
                str_format_with_2_args(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(c"alt -> %d | %d".p())),
                    Ptr::to(&mut self.out()),
                    self.out1.p(),
                );
            }
            InstOp::InstAltMatch => {
                str_format_with_2_args(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(c"altmatch -> %d | %d".p())),
                    Ptr::to(&mut self.out()),
                    self.out1.p(),
                );
            }
            InstOp::InstByteRange => {
                str_format_u8(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate655355_917503_2::new(c"byte%s [%02x-%02x] %d -> %d".p())),
                    if self.foldcase() != 0 { c"/i".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                    self.lo_value(),
                    self.hi_value(),
                    Ptr::to(&mut self.hint()),
                    Ptr::to(&mut self.out()),
                );
            }
            InstOp::InstCapture => {
                str_format_with_2_args::<i32, _, _, _>(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(c"capture %d -> %d".p())),
                    self.cap_value(),
                    Ptr::to(&mut self.out()),
                );
            }
            InstOp::InstEmptyWidth => {
                str_format_with_2_args(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(c"emptywidth %#x -> %d".p())),
                    Ptr::to(&mut (*self.empty_value() as i32)),
                    Ptr::to(&mut self.out()),
                );
            }
            InstOp::InstMatch => {
                str_format_with_arg(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"match! %d".p())),
                    Ptr::to(&mut self.match_id()),
                );
            }
            InstOp::InstNop => {
                str_format_with_arg(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"nop -> %d".p())),
                    Ptr::to(&mut self.out()),
                );
            }
            InstOp::InstFail => {
                str_format(ret, Ptr::to(&mut FormatSpecTemplate0::new(c"fail".p())));
            }
            _ => {
                str_format_with_arg(
                    ret,
                    Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"opcode %d".p())),
                    Ptr::to(&mut (self.opcode() as i32)),
                );
            }
        }
    }
}

impl Prog {
    pub unsafe fn construct(&self) {
        self.m().anchor_start = false;
        self.m().anchor_end = false;
        self.m().reversed = false;
        self.m().did_flatten = false;
        self.m().did_onepass = false;
        self.m().start = 0;
        self.m().start_unanchored = 0;
        self.m().size = 0;
        self.m().bytemap_range = 0;
        self.m().prefix_foldcase = false;
        self.m().prefix_size = 0;
        self.m().list_count = 0;
        self.m().list_heads = PODArray::<u16>::new();
        self.m().bit_state_text_max_size = 0;
        self.m().inst = PODArray::<ProgInst>::new();
        self.m().onepass_nodes = PODArray::<u8>::new();
        self.m().dfa_mem = 0;
        self.m().dfa_first = Ptr::null();
        self.m().dfa_longest = Ptr::null();
        self.m().dfa_first_once = once_flag::new();
        self.m().dfa_longest_once = once_flag::new();
    }

    pub unsafe fn destroy(&self) {
        self.delete_dfa(self.dfa_longest);
        self.delete_dfa(self.dfa_first);
        if self.prefix_foldcase {
            if !self.prefix_dfa.is_null() {
                rt::operator_delete_array(self.prefix_dfa.cast::<rt::c_void>());
            }
        }
        self.onepass_nodes.destroy();
        self.inst.destroy();
        self.list_heads.destroy();
    }
}

#[inline]
pub unsafe fn add_to_queue(q: Ptr<SparseSet>, id: i32) {
    if id != 0 {
        q.insert(id);
    }
}

pub unsafe fn prog_to_string(ret: Ptr<string>, prog: Ptr<Prog>, q: Ptr<SparseSet>) {
    *ret.m() = string::new();
    let _s = rt::guard(ret);
    let mut i = q.begin();
    while i != q.end() {
        let id = *i;
        let ip = prog.inst(id);
        {
            let mut t = FormatSpecTemplate2::<655355, 524292>::new(c"%d. %s\n".p());
            rt::object!(string, t_2 = ip.dump());
            rt::object!(string, t_3 = str_format_with_2_args::<i32, string, 655355, 524292>(t.p(), id.p(), t_2));
            ret.add_assign(t_3);
        }
        add_to_queue(q, ip.out());
        if matches!(ip.opcode(), InstOp::InstAlt) || matches!(ip.opcode(), InstOp::InstAltMatch) {
            add_to_queue(q, ip.out1());
        }
        i = i.add(1);
    }
    core::mem::forget(_s);
}

pub unsafe fn flattened_prog_to_string(ret: Ptr<string>, prog: Ptr<Prog>, start: i32) {
    *ret.m() = string::new();
    let _s = rt::guard(ret);
    let mut id = start;
    while id < prog.size() {
        let ip = prog.inst(id);
        if ip.last() != 0 {
            let mut t = FormatSpecTemplate2::<655355, 524292>::new(c"%d. %s\n".p());
            rt::object!(string, t_2 = ip.dump());
            rt::object!(string, t_3 = str_format_with_2_args::<i32, string, 655355, 524292>(t.p(), id.p(), t_2));
            ret.add_assign(t_3);
        } else {
            let mut t = FormatSpecTemplate2::<655355, 524292>::new(c"%d+ %s\n".p());
            rt::object!(string, t_2 = ip.dump());
            rt::object!(string, t_3 = str_format_with_2_args::<i32, string, 655355, 524292>(t.p(), id.p(), t_2));
            ret.add_assign(t_3);
        }
        id = id.wrapping_add(1);
    }
    core::mem::forget(_s);
}

impl Prog {
    /// Returns string representation of program for debugging.
    pub unsafe fn dump(&self, ret: Ptr<string>) {
        if self.did_flatten {
            flattened_prog_to_string(ret, self.p(), self.start);
            return;
        }
        rt::scoped!(SparseSet, q = SparseSet::new(self.size));
        add_to_queue(q.p(), self.start);
        prog_to_string(ret, self.p(), q.p());
    }

    pub unsafe fn dump_unanchored(&self, ret: Ptr<string>) {
        if self.did_flatten {
            flattened_prog_to_string(ret, self.p(), self.start_unanchored);
            return;
        }
        rt::scoped!(SparseSet, q = SparseSet::new(self.size));
        add_to_queue(q.p(), self.start_unanchored);
        prog_to_string(ret, self.p(), q.p());
    }

    pub unsafe fn dump_byte_map(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _map = rt::guard(ret);
        let mut c: i32 = 0;
        while c < 256 {
            {
                let b = *self.bytemap.p().cast::<u8>().offset(c as isize) as i32;
                let lo = c;
                while c < 256 - 1 && *self.bytemap.p().cast::<u8>().offset((c + 1) as isize) as i32 == b {
                    c += 1;
                }
                let hi = c;
                let mut t = FormatSpecTemplate3::<655355, 655355, 655355>::new(c"[%02x-%02x] -> %d\n".p());
                rt::object!(string, t_2 = str_format_i32::<i32>(t.p(), lo.p(), hi.p(), b.p()));
                ret.add_assign(t_2);
            }
            c = c.wrapping_add(1);
        }
        core::mem::forget(_map);
    }
}

/// Is ip a guaranteed match at end of text, perhaps after some capturing?
pub unsafe fn is_match(prog: Ptr<Prog>, mut ip: Ptr<ProgInst>) -> bool {
    loop {
        match ip.opcode() {
            InstOp::InstAlt
            | InstOp::InstAltMatch
            | InstOp::InstByteRange
            | InstOp::InstFail
            | InstOp::InstEmptyWidth => return false,
            InstOp::InstCapture | InstOp::InstNop => {
                ip = prog.inst(ip.out());
            }
            InstOp::InstMatch => return true,
            _ => {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                        208,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<31>(Ptr::new(rt::literal(b"Unexpected opcode in IsMatch: \0")))
                            .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                    );
                }
                return false;
            }
        }
    }
}

impl Prog {
    /// Run peep-hole optimizer on program.
    /// Peep-hole optimizer.
    pub unsafe fn optimize(&self) {
        rt::scoped!(SparseSet, q = SparseSet::new(self.size));
        // Eliminate nops.  Most are taken out during compilation
        // but a few are hard to avoid.
        q.clear();
        add_to_queue(q.p(), self.start);
        let mut i = q.begin();
        while i != q.end() {
            let id = *i;
            let ip = self.inst(id);
            let mut j = ip.out();
            let mut jp = Ptr::<ProgInst>::null();
            while j != 0
                && matches!(
                    ({
                        jp = self.inst(j);
                        jp
                    })
                    .opcode(),
                    InstOp::InstNop
                )
            {
                j = jp.out();
            }
            ip.set_out(j);
            add_to_queue(q.p(), ip.out());
            if matches!(ip.opcode(), InstOp::InstAlt) {
                j = ip.out1();
                while j != 0
                    && matches!(
                        ({
                            jp = self.inst(j);
                            jp
                        })
                        .opcode(),
                        InstOp::InstNop
                    )
                {
                    j = jp.out();
                }
                ip.m().out1 = j as u32;
                add_to_queue(q.p(), ip.out1());
            }
            i = i.add(1);
        }
        // Insert InstAltMatch instructions
        // Look for
        //   ip: Alt -> j | k
        // 	  j: byte_range [00-FF] -> ip
        //    k: Match
        // or the reverse (the above is the greedy one).
        // Rewrite Alt to AltMatch.
        q.clear();
        add_to_queue(q.p(), self.start);
        let mut i = q.begin();
        while i != q.end() {
            'next: {
                let id = *i;
                let ip = self.inst(id);
                add_to_queue(q.p(), ip.out());
                if matches!(ip.opcode(), InstOp::InstAlt) {
                    add_to_queue(q.p(), ip.out1());
                }
                if matches!(ip.opcode(), InstOp::InstAlt) {
                    let mut j = self.inst(ip.out());
                    let k = self.inst(ip.out1());
                    if matches!(j.opcode(), InstOp::InstByteRange)
                        && j.out() == id
                        && j.lo() == 0
                        && j.hi() == 0xFF
                        && is_match(self.p(), k)
                    {
                        ip.set_opcode(InstOp::InstAltMatch);
                        break 'next;
                    }
                    if is_match(self.p(), j)
                        && matches!(k.opcode(), InstOp::InstByteRange)
                        && k.out() == id
                        && k.lo() == 0
                        && k.hi() == 0xFF
                    {
                        ip.set_opcode(InstOp::InstAltMatch);
                    }
                }
            }
            i = i.add(1);
        }
    }

    /// Returns the set of kEmpty flags that are in effect at
    /// position p within context.
    pub unsafe fn empty_flags(text: string_view, p: Ptr<i8>) -> u32 {
        let mut flags: i32 = 0;
        // ^ and \A
        if p == text.data() {
            flags |= EMPTY_BEGIN_TEXT as i32 | EMPTY_BEGIN_LINE as i32;
        } else if *p.offset(-1) as u8 == b'\n' {
            flags |= EMPTY_BEGIN_LINE as i32;
        }
        // $ and \z
        if p == text.data().add(text.size()) {
            flags |= EMPTY_END_TEXT as i32 | EMPTY_END_LINE as i32;
        } else if p < text.data().add(text.size()) && *p.add(0) as u8 == b'\n' {
            flags |= EMPTY_END_LINE as i32;
        }
        // \b and \B
        if p == text.data() && p == text.data().add(text.size()) {
            // no word boundary here
        } else if p == text.data() {
            if Self::is_word_char(*p.add(0) as u8) {
                flags |= EMPTY_WORD_BOUNDARY as i32;
            }
        } else if p == text.data().add(text.size()) {
            if Self::is_word_char(*p.offset(-1) as u8) {
                flags |= EMPTY_WORD_BOUNDARY as i32;
            }
        } else if Self::is_word_char(*p.offset(-1) as u8) != Self::is_word_char(*p.add(0) as u8) {
            flags |= EMPTY_WORD_BOUNDARY as i32;
        }
        if (flags & EMPTY_WORD_BOUNDARY as i32) == 0 {
            flags |= EMPTY_NON_WORD_BOUNDARY as i32;
        }
        flags as u32
    }
}

/// ByteMapBuilder implements a coloring algorithm.
///
/// The first phase is a series of "mark and merge" batches: we mark one or more
/// [lo-hi] ranges, then merge them into our internal state. Batching is not for
/// performance; rather, it means that the ranges are treated indistinguishably.
///
/// Internally, the ranges are represented using a bitmap that stores the splits
/// and a vector that stores the colors; both of them are indexed by the ranges'
/// last bytes. Thus, in order to merge a [lo-hi] range, we split at lo-1 and at
/// hi (if not already split), then recolor each range in between. The color map
/// (i.e. from the old color to the new color) is maintained for the lifetime of
/// the batch and so underpins this somewhat obscure approach to set operations.
///
/// The second phase builds the bytemap from our internal state: we recolor each
/// range, then store the new color (which is now the byte class) in each of the
/// corresponding array elements. Finally, we output the number of byte classes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteMapBuilder {
    pub splits: Bitmap256,
    pub colors: [i32; 256],
    pub nextcolor: i32,
    pub colormap: VectorI32PairI32,
    pub ranges: VectorI32PairI32,
}

impl ByteMapBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.ranges.destroy();
        self.colormap.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().splits = Bitmap256::new();
        self.m().colormap = VectorI32PairI32::new();
        self.m().ranges = VectorI32PairI32::new();
        // Initial state: the [0-255] range has color 256.
        // This will avoid problems during the second phase,
        // in which we assign byte classes numbered from 0.
        self.splits.set(255);
        self.m().colors[255] = 256;
        self.m().nextcolor = 257;
    }
}

impl rt::Destroy for ByteMapBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ByteMapBuilder) { ByteMapBuilder::destroy(&*this) }
}

impl ByteMapBuilder {
    pub unsafe fn mark(&self, lo: i32, hi: i32) {
        // Ignore any [0-255] ranges. They cause us to recolor every range, which
        // has no effect on the eventual result and is therefore a waste of time.
        if lo == 0 && hi == 255 {
            return;
        }
        self.ranges.emplace_back_with_2_args::<Ptr<i32>, Ptr<i32>, _, _>(lo, hi);
    }

    pub unsafe fn merge(&self) {
        let it = __wrap_iter::from_ptr(self.ranges.begin_mut());
        while !eq_wrap_iter_ptr(it, self.ranges.end_mut()) {
            let lo = it.first.wrapping_sub(1);
            let hi = it.second;
            if 0 <= lo && !self.splits.test(lo) {
                self.splits.set(lo);
                let next = self.splits.find_next_set_bit(lo.wrapping_add(1));
                *self.colors.p().cast::<i32>().offset(lo as isize).m() =
                    *self.colors.p().cast::<i32>().offset(next as isize);
            }
            if !self.splits.test(hi) {
                self.splits.set(hi);
                let next = self.splits.find_next_set_bit(hi.wrapping_add(1));
                *self.colors.p().cast::<i32>().offset(hi as isize).m() =
                    *self.colors.p().cast::<i32>().offset(next as isize);
            }
            let mut c = lo.wrapping_add(1);
            while c < 256 {
                let next = self.splits.find_next_set_bit(c);
                *self.colors.p().cast::<i32>().offset(next as isize).m() =
                    self.recolor(*self.colors.p().cast::<i32>().offset(next as isize));
                if next == hi {
                    break;
                }
                c = next.wrapping_add(1);
            }
            it.inc();
        }
        self.colormap.clear();
        self.ranges.clear();
    }

    pub unsafe fn build(&self, bytemap: Ptr<u8>, bytemap_range: Ptr<i32>) {
        // Assign byte classes numbered from 0.
        self.m().nextcolor = 0;
        let mut c: i32 = 0;
        while c < 256 {
            let next = self.splits.find_next_set_bit(c);
            let b = self.recolor(*self.colors.p().cast::<i32>().offset(next as isize)) as u8;
            while c <= next {
                *bytemap.offset(c as isize).m() = b;
                c = c.wrapping_add(1);
            }
        }
        *bytemap_range.m() = self.nextcolor;
    }

    pub unsafe fn recolor(&self, oldcolor: i32) -> i32 {
        // Yes, this is a linear search. There can be at most 256
        // colors and there will typically be far fewer than that.
        // Also, we need to consider keys *and* values in order to
        // avoid recoloring a given range more than once per batch.
        let it = __wrap_iter::from_ptr(find_if::<_, pair<i32, i32>, _>(
            self.colormap.begin_mut(),
            self.colormap.end_mut(),
            move |kv: pair<i32, i32>| kv.first == oldcolor || kv.second == oldcolor,
        ));
        if !eq_wrap_iter_ptr(it, self.colormap.end_mut()) {
            return it.second;
        }
        let newcolor = self.nextcolor;
        self.m().nextcolor = self.nextcolor.wrapping_add(1);
        self.colormap.emplace_back_with_2_args::<Ptr<i32>, Ptr<i32>, _, _>(oldcolor, newcolor);
        newcolor
    }
}

impl Prog {
    /// Compute bytemap.
    pub unsafe fn compute_byte_map(&self) {
        // Fill in bytemap with byte classes for the program.
        // Ranges of bytes that are treated indistinguishably
        // will be mapped to a single byte class.
        rt::object!(builder = ByteMapBuilder::construct());
        // Don't repeat the work for ^ and $.
        let mut marked_line_boundaries = false;
        // Don't repeat the work for \b and \B.
        let mut marked_word_boundaries = false;
        let mut id: i32 = 0;
        while id < self.size() {
            'next: {
                let ip = self.inst(id);
                if matches!(ip.opcode(), InstOp::InstByteRange) {
                    let lo = ip.lo();
                    let hi = ip.hi();
                    builder.mark(lo, hi);
                    if ip.foldcase() != 0 && lo <= b'z' as i32 && hi >= b'a' as i32 {
                        let mut foldlo = lo;
                        let mut foldhi = hi;
                        if foldlo < b'a' as i32 {
                            foldlo = b'a' as i32;
                        }
                        if foldhi > b'z' as i32 {
                            foldhi = b'z' as i32;
                        }
                        if foldlo <= foldhi {
                            foldlo = foldlo.wrapping_add(b'A' as i32 - b'a' as i32);
                            foldhi = foldhi.wrapping_add(b'A' as i32 - b'a' as i32);
                            builder.mark(foldlo, foldhi);
                        }
                    }
                    // If this Inst is not the last Inst in its list AND the next Inst is
                    // also a byte_range AND the Insts have the same out, defer the merge.
                    if ip.last() == 0
                        && matches!(self.inst(id + 1).opcode(), InstOp::InstByteRange)
                        && ip.out() == self.inst(id + 1).out()
                    {
                        break 'next;
                    }
                    builder.merge();
                } else if matches!(ip.opcode(), InstOp::InstEmptyWidth) {
                    if (ip.empty() & (EMPTY_BEGIN_LINE | EMPTY_END_LINE)) as i32 != 0 && !marked_line_boundaries {
                        builder.mark(b'\n' as i32, b'\n' as i32);
                        builder.merge();
                        marked_line_boundaries = true;
                    }
                    if (ip.empty() & (EMPTY_WORD_BOUNDARY | EMPTY_NON_WORD_BOUNDARY)) as i32 != 0
                        && !marked_word_boundaries
                    {
                        // We require two batches here: the first for ranges that are word
                        // characters, the second for ranges that are not word characters.
                        {
                            let mut t = rt::room!([bool; 2]);
                            *t.p().cast::<bool>().m() = true;
                            *t.p().cast::<bool>().add(1).m() = false;
                            let range = initializer_list::<bool>::of(t.p().raw());
                            for isword in rt::values(range.begin(), range.end()) {
                                let mut j: i32 = 0;
                                let mut i: i32 = 0;
                                while i < 256 {
                                    j = i + 1;
                                    while j < 256 && Self::is_word_char(i as u8) == Self::is_word_char(j as u8) {
                                        j += 1;
                                    }
                                    if Self::is_word_char(i as u8) == isword {
                                        builder.mark(i, j.wrapping_sub(1));
                                    }
                                    i = j;
                                }
                                builder.merge();
                            }
                        }
                        marked_word_boundaries = true;
                    }
                }
            }
            id += 1;
        }
        builder.build(self.bytemap.p().cast(), self.bytemap_range.p());
    }

    /// Flattens the Prog from "tree" form to "list" form. This is an in-place
    /// operation in the sense that the old instructions are lost.
    /// Prog::flatten() implements a graph rewriting algorithm.
    ///
    /// The overall process is similar to epsilon removal, but retains some epsilon
    /// transitions: those from Capture and empty_width instructions; and those from
    /// nullable subexpressions. (The latter avoids quadratic blowup in transitions
    /// in the worst case.) It might be best thought of as Alt instruction elision.
    ///
    /// In conceptual terms, it divides the Prog into "trees" of instructions, then
    /// traverses the "trees" in order to produce "lists" of instructions. A "tree"
    /// is one or more instructions that grow from one "root" instruction to one or
    /// more "leaf" instructions; if a "tree" has exactly one instruction, then the
    /// "root" is also the "leaf". In most cases, a "root" is the successor of some
    /// "leaf" (i.e. the "leaf" instruction's out() returns the "root" instruction)
    /// and is considered a "successor root". A "leaf" can be a byte_range, Capture,
    /// empty_width or Match instruction. However, this is insufficient for handling
    /// nested nullable subexpressions correctly, so in some cases, a "root" is the
    /// dominator of the instructions reachable from some "successor root" (i.e. it
    /// has an unreachable predecessor) and is considered a "dominator root". Since
    /// only Alt instructions can be "dominator roots" (other instructions would be
    /// "leaves"), only Alt instructions are required to be marked as predecessors.
    ///
    /// Dividing the Prog into "trees" comprises two passes: marking the "successor
    /// roots" and the predecessors; and marking the "dominator roots". Sorting the
    /// "successor roots" by their bytecode offsets enables iteration in order from
    /// greatest to least during the second pass; by working backwards in this case
    /// and flooding the graph no further than "leaves" and already marked "roots",
    /// it becomes possible to mark "dominator roots" without doing excessive work.
    ///
    /// Traversing the "trees" is just iterating over the "roots" in order of their
    /// marking and flooding the graph no further than "leaves" and "roots". When a
    /// "leaf" is reached, the instruction is copied with its successor remapped to
    /// its "root" number. When a "root" is reached, a Nop instruction is generated
    /// with its successor remapped similarly. As each "list" is produced, its last
    /// instruction is marked as such. After all of the "lists" have been produced,
    /// a pass over their instructions remaps their successors to bytecode offsets.
    pub unsafe fn flatten(&self) {
        if self.did_flatten {
            return;
        }
        self.m().did_flatten = true;
        // Scratch structures. It's important that these are reused by functions
        // that we call in loops because they would thrash the heap otherwise.
        rt::scoped!(SparseSet, reachable = SparseSet::new(self.size()));
        rt::scoped!(vector<i32, allocator<i32>>, stk = vector::<i32, allocator<i32>>::new());
        stk.reserve(self.size() as usize);
        // First pass: Marks "successor roots" and predecessors.
        // Builds the mapping from inst-ids to root-ids.
        rt::scoped!(SparseArray<i32>, rootmap = SparseArray::<i32>::with_max_size(self.size()));
        rt::scoped!(SparseArray<i32>, predmap = SparseArray::<i32>::with_max_size(self.size()));
        rt::scoped!(VectorI32Vector, predvec = VectorI32Vector::new());
        self.mark_successors(rootmap.p(), predmap.p(), predvec.p(), reachable.p(), stk.p());
        // Second pass: Marks "dominator roots".
        rt::scoped!(SparseArray<i32>, sorted = SparseArray::<i32>::new_copy(rootmap.p()));
        sort_with_comp_ptr::<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, _>(
            sorted.begin(),
            sorted.end(),
            Some(SparseArray::<i32>::less_plain),
        );
        let mut i = sorted.end().sub(1);
        while i != sorted.begin() {
            if i.index() != self.start_unanchored() && i.index() != self.start() {
                self.mark_dominator(i.index(), rootmap.p(), predmap.p(), predvec.p(), reachable.p(), stk.p());
            }
            i = i.sub(1);
        }
        // Third pass: Emits "lists". Remaps outs to root-ids.
        // Builds the mapping from root-ids to flat-ids.
        rt::scoped!(vector<i32, allocator<i32>>, flatmap = vector::<i32, allocator<i32>>::with_n(rootmap.size() as usize));
        rt::scoped!(vector<ProgInst, allocator<ProgInst>>, flat = vector::<ProgInst, allocator<ProgInst>>::new());
        flat.reserve(self.size() as usize);
        let mut i = rootmap.begin();
        while i != rootmap.end() {
            *flatmap.index_mut(*i.value() as usize).m() = flat.size() as i32;
            self.emit_list(i.index(), rootmap.p(), flat.p(), reachable.p(), stk.p());
            flat.back_mut().set_last();
            // We have the bounds of the "list", so this is the
            // most convenient point at which to compute hints.
            self.compute_hints(flat.p(), *flatmap.index_mut(*i.value() as usize), flat.size() as i32);
            i = i.add(1);
        }
        self.m().list_count = flatmap.size() as i32;
        for i in 0..InstOp::NumInst as i32 {
            *self.inst_count.p().cast::<i32>().offset(i as isize).m() = 0;
        }
        // Fourth pass: Remaps outs to flat-ids.
        // Counts instructions by opcode.
        let mut id: i32 = 0;
        while id < flat.size() as i32 {
            let ip = flat.index_mut(id as usize);
            // handled in emit_list()
            if !matches!(ip.opcode(), InstOp::InstAltMatch) {
                ip.set_out(*flatmap.index_mut(ip.out() as usize));
            }
            let p = self.inst_count.p().cast::<i32>().offset(ip.opcode() as isize);
            *p.m() = (*p).wrapping_add(1);
            id += 1;
        }
        // Remap start_unanchored and start.
        if self.start_unanchored() != 0 {
            if self.start_unanchored() == self.start() {
                self.set_start_unanchored(*flatmap.index_mut(1));
                self.set_start(*flatmap.index_mut(1));
            } else {
                self.set_start_unanchored(*flatmap.index_mut(1));
                self.set_start(*flatmap.index_mut(2));
            }
        }
        // Finally, replace the old instructions with the new instructions.
        self.m().size = flat.size() as i32;
        self.inst.assign_move(Ptr::to(&mut rt::scoped(PODArray::<ProgInst>::with_len(self.size)).0));
        rt::memmove(
            self.inst.data().cast::<rt::c_void>(),
            flat.data_mut().cast::<rt::c_void>(),
            (self.size as usize).wrapping_mul(size_of::<ProgInst>()),
        );
        // Populate the list heads for BitState.
        // 512 instructions limits the memory footprint to 1KiB.
        if self.size <= 512 {
            self.list_heads.assign_move(Ptr::to(&mut rt::scoped(PODArray::<u16>::with_len(self.size)).0));
            // 0xFF makes it more obvious if we try to look up a non-head.
            rt::memset(
                self.list_heads.data().cast::<rt::c_void>(),
                0xFFi32,
                (self.size as usize).wrapping_mul(size_of::<u16>()),
            );
            let mut i: i32 = 0;
            while i < self.list_count {
                *self.list_heads.index(*flatmap.index_mut(i as usize)).m() = i as u16;
                i += 1;
            }
        }
        // BitState allocates a bitmap of size list_count * (text.size()+1)
        // for tracking pairs of possibilities that it has already explored.
        let bit_state_bitmap_max_size = (256i32 * 1024) as usize; // max size in bits
        self.m().bit_state_text_max_size = rt::div(bit_state_bitmap_max_size, self.list_count as usize).wrapping_sub(1);
    }

    /// Walks the Prog; the "successor roots" or predecessors of the reachable
    /// instructions are marked in rootmap or predmap/predvec, respectively.
    /// reachable and stk are preallocated scratch structures.
    pub unsafe fn mark_successors(
        &self,
        rootmap: Ptr<SparseArray<i32>>,
        predmap: Ptr<SparseArray<i32>>,
        predvec: Ptr<VectorI32Vector>,
        reachable: Ptr<SparseSet>,
        stk: Ptr<vector<i32, allocator<i32>>>,
    ) {
        // Mark the InstFail instruction.
        rootmap.set_new(0, Ptr::to(&mut rootmap.size()));
        // Mark the start_unanchored and start instructions.
        if !rootmap.has_index(self.start_unanchored()) {
            rootmap.set_new(self.start_unanchored(), Ptr::to(&mut rootmap.size()));
        }
        if !rootmap.has_index(self.start()) {
            rootmap.set_new(self.start(), Ptr::to(&mut rootmap.size()));
        }
        reachable.clear();
        stk.clear();
        stk.push_back_move(self.start_unanchored());
        'outer: while !stk.empty() {
            let mut id = *stk.back_mut();
            stk.pop_back();
            loop {
                if reachable.contains(id) {
                    continue 'outer;
                }
                reachable.insert_new(id);
                let ip = self.inst(id);
                match ip.opcode() {
                    InstOp::InstAltMatch | InstOp::InstAlt => {
                        // Mark this instruction as a predecessor of each out.
                        {
                            let mut t = rt::room!([i32; 2]);
                            *t.p().cast::<i32>().m() = ip.out();
                            *t.p().cast::<i32>().add(1).m() = ip.out1();
                            let range = initializer_list::<i32>::of(t.p().raw());
                            for out in rt::values(range.begin(), range.end()) {
                                if !predmap.has_index(out) {
                                    predmap.set_new(out, Ptr::to(&mut (predvec.size() as i32)));
                                    predvec.emplace_back();
                                }
                                predvec
                                    .index_mut(*predmap.get_existing(out) as usize)
                                    .emplace_back_with_arg::<Ptr<i32>, _>(id);
                            }
                        }
                        stk.push_back_move(ip.out1());
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstByteRange | InstOp::InstCapture | InstOp::InstEmptyWidth => {
                        // Mark the out of this instruction as a "root".
                        if !rootmap.has_index(ip.out()) {
                            rootmap.set_new(ip.out(), Ptr::to(&mut rootmap.size()));
                        }
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstNop => {
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstMatch | InstOp::InstFail => {}
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            687,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<19>(Ptr::new(rt::literal(b"unhandled opcode: \0")))
                                .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                        );
                    }
                }
                break;
            }
        }
    }

    /// Walks the Prog from the given "root" instruction; the "dominator root"
    /// of the reachable instructions (if such exists) is marked in rootmap.
    /// reachable and stk are preallocated scratch structures.
    pub unsafe fn mark_dominator(
        &self,
        root: i32,
        rootmap: Ptr<SparseArray<i32>>,
        predmap: Ptr<SparseArray<i32>>,
        predvec: Ptr<VectorI32Vector>,
        reachable: Ptr<SparseSet>,
        stk: Ptr<vector<i32, allocator<i32>>>,
    ) {
        reachable.clear();
        stk.clear();
        stk.push_back_copy(root);
        'outer: while !stk.empty() {
            let mut id = *stk.back_mut();
            stk.pop_back();
            loop {
                if reachable.contains(id) {
                    continue 'outer;
                }
                reachable.insert_new(id);
                if id != root && rootmap.has_index(id) {
                    // We reached another "tree" via epsilon transition.
                    continue 'outer;
                }
                let ip = self.inst(id);
                match ip.opcode() {
                    InstOp::InstAltMatch | InstOp::InstAlt => {
                        stk.push_back_move(ip.out1());
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstByteRange | InstOp::InstCapture | InstOp::InstEmptyWidth => {}
                    InstOp::InstNop => {
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstMatch | InstOp::InstFail => {}
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            747,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<19>(Ptr::new(rt::literal(b"unhandled opcode: \0")))
                                .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                        );
                    }
                }
                break;
            }
        }
        let mut i = reachable.begin();
        while i != reachable.end() {
            let mut id = *i;
            if predmap.has_index(id) {
                let range = predvec.index_mut(*predmap.get_existing(id) as usize);
                for pred in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    if !reachable.contains(pred) {
                        // id has a predecessor that cannot be reached from root!
                        // Therefore, id must be a "root" too - mark it as such.
                        if !rootmap.has_index(id) {
                            rootmap.set_new(id, Ptr::to(&mut rootmap.size()));
                        }
                    }
                }
            }
            i = i.add(1);
        }
    }

    /// Walks the Prog from the given "root" instruction; the reachable
    /// instructions are emitted in "list" form and appended to flat.
    /// reachable and stk are preallocated scratch structures.
    pub unsafe fn emit_list(
        &self,
        root: i32,
        rootmap: Ptr<SparseArray<i32>>,
        flat: Ptr<vector<ProgInst, allocator<ProgInst>>>,
        reachable: Ptr<SparseSet>,
        stk: Ptr<vector<i32, allocator<i32>>>,
    ) {
        reachable.clear();
        stk.clear();
        stk.push_back_copy(root);
        'outer: while !stk.empty() {
            let mut id = *stk.back_mut();
            stk.pop_back();
            loop {
                if reachable.contains(id) {
                    continue 'outer;
                }
                reachable.insert_new(id);
                if id != root && rootmap.has_index(id) {
                    // We reached another "tree" via epsilon transition. Emit a InstNop
                    // instruction so that the Prog does not become quadratically larger.
                    flat.emplace_back();
                    flat.back_mut().set_opcode(InstOp::InstNop);
                    flat.back_mut().set_out(*rootmap.get_existing(id));
                    continue 'outer;
                }
                let ip = self.inst(id);
                let on = ip.opcode();
                match on {
                    InstOp::InstAltMatch | InstOp::InstAlt => {
                        if on == InstOp::InstAltMatch {
                            flat.emplace_back();
                            flat.back_mut().set_opcode(InstOp::InstAltMatch);
                            flat.back_mut().set_out(flat.size() as i32);
                            flat.back_mut().m().out1 = (flat.size() as u32).wrapping_add(1);
                        }
                        stk.push_back_move(ip.out1());
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstByteRange | InstOp::InstCapture | InstOp::InstEmptyWidth => {
                        flat.emplace_back();
                        rt::memmove_inline(
                            flat.back_mut().cast::<rt::c_void>(),
                            ip.cast::<rt::c_void>(),
                            size_of::<ProgInst>(),
                        );
                        flat.back_mut().set_out(*rootmap.get_existing(ip.out()));
                    }
                    InstOp::InstNop => {
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstMatch | InstOp::InstFail => {
                        flat.emplace_back();
                        rt::memmove_inline(
                            flat.back_mut().cast::<rt::c_void>(),
                            ip.cast::<rt::c_void>(),
                            size_of::<ProgInst>(),
                        );
                    }
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            814,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<19>(Ptr::new(rt::literal(b"unhandled opcode: \0")))
                                .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                        );
                    }
                }
                break;
            }
        }
    }

    /// Computes hints for byte_range instructions in [begin, end).
    /// For each byte_range instruction in [begin, end), computes a hint to execution
    /// engines: the delta to the next instruction (in flat) worth exploring iff the
    /// current instruction matched.
    ///
    /// Implements a coloring algorithm related to ByteMapBuilder, but in this case,
    /// colors are instructions and recoloring ranges precisely identifies conflicts
    /// between instructions. Iterating backwards over [begin, end) is guaranteed to
    /// identify the nearest conflict (if any) with only linear complexity.
    pub unsafe fn compute_hints(&self, flat: Ptr<vector<ProgInst, allocator<ProgInst>>>, begin: i32, end: i32) {
        let mut splits = Bitmap256::new();
        rt::local!(colors, [i32; 256]);
        let mut dirty = false;
        let mut id = end;
        while id >= begin {
            'next: {
                if id == end || !matches!(flat.index_mut(id as usize).opcode(), InstOp::InstByteRange) {
                    if dirty {
                        dirty = false;
                        splits.clear();
                    }
                    splits.set(255);
                    colors.m()[255] = id;
                    // At this point, the [0-255] range is colored with id.
                    // Thus, hints cannot point beyond id; and if id == end,
                    // hints that would have pointed to id will be 0 instead.
                    break 'next;
                }
                dirty = true;
                // We recolor the [lo-hi] range with id. Note that first ratchets backwards
                // from end to the nearest conflict (if any) during recoloring.
                let mut first = end;
                let recolor = {
                    let splits = splits.p();
                    let first = first.p();
                    let id = id.p();
                    move |mut lo: i32, hi: i32| {
                        // Like ByteMapBuilder, we split at lo-1 and at hi.
                        lo = lo.wrapping_sub(1);
                        if 0 <= lo && !splits.test(lo) {
                            splits.set(lo);
                            let next = splits.find_next_set_bit(lo.wrapping_add(1));
                            *colors.cast::<i32>().offset(lo as isize).m() = *colors.cast::<i32>().offset(next as isize);
                        }
                        if !splits.test(hi) {
                            splits.set(hi);
                            let next = splits.find_next_set_bit(hi.wrapping_add(1));
                            *colors.cast::<i32>().offset(hi as isize).m() = *colors.cast::<i32>().offset(next as isize);
                        }
                        let mut c = lo.wrapping_add(1);
                        while c < 256 {
                            let next = splits.find_next_set_bit(c);
                            // Ratchet backwards...
                            *first.m() = (*first).min(*colors.cast::<i32>().offset(next as isize));
                            // Recolor with id - because it's the new nearest conflict!
                            *colors.cast::<i32>().offset(next as isize).m() = *id;
                            if next == hi {
                                break;
                            }
                            c = next.wrapping_add(1);
                        }
                    }
                };
                let ip = flat.index_mut(id as usize);
                let mut lo = ip.lo();
                let hi = ip.hi();
                recolor(lo, hi);
                if ip.foldcase() != 0 && lo <= b'z' as i32 && hi >= b'a' as i32 {
                    let mut foldlo = lo;
                    let mut foldhi = hi;
                    if foldlo < b'a' as i32 {
                        foldlo = b'a' as i32;
                    }
                    if foldhi > b'z' as i32 {
                        foldhi = b'z' as i32;
                    }
                    if foldlo <= foldhi {
                        foldlo = foldlo.wrapping_add(b'A' as i32 - b'a' as i32);
                        foldhi = foldhi.wrapping_add(b'A' as i32 - b'a' as i32);
                        recolor(foldlo, foldhi);
                    }
                }
                if first != end {
                    let hint = first.wrapping_sub(id).min(32767) as u16;
                    *ip.hint_foldcase().m() |= hint << 1;
                }
            }
            id = id.wrapping_sub(1);
        }
    }
}

/// The final state will always be this, which frees up a register for the hot
/// loop and thus avoids the spilling that can occur when building with Clang.
pub const SHIFT_DFA_FINAL: usize = 9;

/// This function takes the prefix as std::string (i.e. not const std::string&
/// as normal) because it's going to clobber it, so a temporary is convenient.
pub unsafe fn build_shift_dfa(prefix: Ptr<string>) -> Ptr<usize> {
    // This constant is for convenience now and also for correctness later when
    // we clobber the prefix, but still need to know how long it was initially.
    let size = prefix.size();
    // Construct the NFA.
    // The table is indexed by input byte; each element is a bitfield of states
    // reachable by the input byte. Given a bitfield of the current states, the
    // bitfield of states reachable from those is - for this specific purpose -
    // always ((ncurr << 1) | 1). Intersecting the reachability bitfields gives
    // the bitfield of the next states reached by stepping over the input byte.
    // Credits for this technique: the Hyperscan paper by Geoff Langdale et al.
    let mut nfa: [u16; 256] = [0; 256];
    for i in 0..size {
        let mut b = *prefix.index_mut(i) as u8;
        *nfa.p().cast::<u16>().offset(b as isize).m() |= 1i32.wrapping_shl((i + 1) as u32) as u16;
    }
    // This is the `\C*?` for unanchored search.
    for b in 0..256i32 {
        *nfa.p().cast::<u16>().offset(b as isize).m() |= 1;
    }
    // This maps from DFA state to NFA states; the reverse mapping is used when
    // recording transitions and gets implemented with plain old linear search.
    // The "Shift DFA" technique limits this to ten states when using uint64_t;
    // to allow for the initial state, we use at most nine bytes of the prefix.
    // That same limit is also why uint16_t is sufficient for the NFA bitfield.
    let mut states: [u16; SHIFT_DFA_FINAL + 1] = [0; SHIFT_DFA_FINAL + 1];
    states[0] = 1;
    for dcurr in 0..size {
        let mut b = *prefix.index_mut(dcurr) as u8;
        let ncurr = *states.p().cast::<u16>().add(dcurr);
        let nnext = *nfa.p().cast::<u16>().offset(b as isize) & ((ncurr << 1) | 1);
        let mut dnext = dcurr + 1;
        if dnext == size {
            dnext = SHIFT_DFA_FINAL;
        }
        *states.p().cast::<u16>().add(dnext).m() = nnext;
    }
    // Sort and unique the bytes of the prefix to avoid repeating work while we
    // record transitions. This clobbers the prefix, but it's no longer needed.
    sort_wrap_iter(prefix.begin_mut(), prefix.end_mut());
    prefix.erase_with_last(
        __wrap_iter::from_ptr(unique(prefix.begin_mut(), prefix.end_mut())),
        __wrap_iter::from_ptr(prefix.end_mut()),
    );
    // Construct the DFA.
    // The table is indexed by input byte; each element is effectively a packed
    // array of uint6_t; each array value will be multiplied by six in order to
    // avoid having to do so later in the hot loop as well as masking/shifting.
    // Credits for this technique: "Shift-based DFAs" on GitHub by Per Vognsen.
    let dfa = rt::operator_new_array(size_of::<[usize; 256]>()).cast::<usize>();
    rt::construct_array(dfa, 256usize, |e_2| *e_2.m() = 0);
    // Record a transition from each state for each of the bytes of the prefix.
    // Note that all other input bytes go back to the initial state by default.
    for dcurr in 0..size {
        let begin = prefix.begin_mut();
        let end = prefix.end_mut();
        while !eq_wrap_iter(begin, end) {
            let mut b = *begin.deref() as u8;
            let ncurr = *states.p().cast::<u16>().add(dcurr);
            let nnext = *nfa.p().cast::<u16>().offset(b as isize) & ((ncurr << 1) | 1);
            let mut dnext: usize = 0;
            while *states.p().cast::<u16>().add(dnext) != nnext {
                dnext = dnext.wrapping_add(1);
            }
            *dfa.offset(b as isize).m() |= dnext.wrapping_mul(6).wrapping_shl(dcurr.wrapping_mul(6) as u32);
            // Convert ASCII letters to uppercase and record the extra transitions.
            // Note that ASCII letters are guaranteed to be lowercase at this point
            // because that's how the parser normalises them. #FunFact: 'k' and 's'
            // match U+212A and U+017F, respectively, so they won't occur here when
            // using UTF-8 encoding because the parser will emit character classes.
            if b'a' <= b && b <= b'z' {
                b -= (b'a' as i32 - b'A' as i32) as u8;
                *dfa.offset(b as isize).m() |= dnext.wrapping_mul(6).wrapping_shl(dcurr.wrapping_mul(6) as u32);
            }
            begin.inc();
        }
    }
    // This lets the final state "saturate", which will matter for performance:
    // in the hot loop, we check for a match only at the end of each iteration,
    // so we must keep signalling the match until we get around to checking it.
    for b in 0..256i32 {
        *dfa.offset(b as isize).m() |= (SHIFT_DFA_FINAL * 6) << (SHIFT_DFA_FINAL * 6);
    }
    dfa
}

impl Prog {
    /// Configures prefix accel using the analysis performed during compilation.
    pub unsafe fn configure_prefix_accel(&self, prefix: Ptr<string>, prefix_foldcase: bool) {
        self.m().prefix_foldcase = prefix_foldcase;
        self.m().prefix_size = prefix.size();
        if self.prefix_foldcase {
            // Use prefix_accel_shift_dfa().
            // ... and no more than nine bytes of the prefix. (See above for details.)
            self.m().prefix_size = self.prefix_size.min(SHIFT_DFA_FINAL);
            rt::object!(string, t = prefix.substr(0, self.prefix_size));
            self.m().prefix_dfa = build_shift_dfa(t);
        } else if self.prefix_size != 1 {
            // Use prefix_accel_front_and_back().
            *self.prefix_front().m() = *prefix.front() as i32;
            *self.prefix_back().m() = *prefix.back() as i32;
        } else {
            // Use memchr(3).
            *self.prefix_front().m() = *prefix.front() as i32;
        }
    }

    /// An implementation of prefix accel that uses prefix_dfa to perform
    /// case-insensitive search.
    pub unsafe fn prefix_accel_shift_dfa(&self, mut data: Ptr<rt::c_void>, mut size: usize) -> Ptr<rt::c_void> {
        if size < self.prefix_size {
            return Ptr::null();
        }
        let mut curr: usize = 0;
        // At the time of writing, rough benchmarks on a Broadwell machine showed
        // that this unroll factor (i.e. eight) achieves a speedup factor of two.
        if size >= 8 {
            let mut p = data.cast::<u8>();
            let endp = p.add(size & !7i32 as usize);
            loop {
                let b0 = *p.add(0);
                let b1 = *p.add(1);
                let b2 = *p.add(2);
                let b3 = *p.add(3);
                let b4 = *p.add(4);
                let b5 = *p.add(5);
                let b6 = *p.add(6);
                let b7 = *p.add(7);
                let next0 = *self.prefix_dfa.offset(b0 as isize);
                let next1 = *self.prefix_dfa.offset(b1 as isize);
                let next2 = *self.prefix_dfa.offset(b2 as isize);
                let next3 = *self.prefix_dfa.offset(b3 as isize);
                let next4 = *self.prefix_dfa.offset(b4 as isize);
                let next5 = *self.prefix_dfa.offset(b5 as isize);
                let next6 = *self.prefix_dfa.offset(b6 as isize);
                let next7 = *self.prefix_dfa.offset(b7 as isize);
                let curr0 = next0 >> (curr & 63);
                let curr1 = next1 >> (curr0 & 63);
                let curr2 = next2 >> (curr1 & 63);
                let curr3 = next3 >> (curr2 & 63);
                let curr4 = next4 >> (curr3 & 63);
                let curr5 = next5 >> (curr4 & 63);
                let curr6 = next6 >> (curr5 & 63);
                let curr7 = next7 >> (curr6 & 63);
                if (curr7 & 63) == SHIFT_DFA_FINAL * 6 {
                    // At the time of writing, using the same masking subexpressions from
                    // the preceding lines caused Clang to clutter the hot loop computing
                    // them - even though they aren't actually needed for shifting! Hence
                    // these rewritten conditions, which achieve a speedup factor of two.
                    if (curr7.wrapping_sub(curr0) & 63) == 0 {
                        return p.add(1).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                    if (curr7.wrapping_sub(curr1) & 63) == 0 {
                        return p.add(2).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                    if (curr7.wrapping_sub(curr2) & 63) == 0 {
                        return p.add(3).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                    if (curr7.wrapping_sub(curr3) & 63) == 0 {
                        return p.add(4).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                    if (curr7.wrapping_sub(curr4) & 63) == 0 {
                        return p.add(5).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                    if (curr7.wrapping_sub(curr5) & 63) == 0 {
                        return p.add(6).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                    if (curr7.wrapping_sub(curr6) & 63) == 0 {
                        return p.add(7).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                    if (curr7.wrapping_sub(curr7) & 63) == 0 {
                        return p.add(8).offset((self.prefix_size as isize).wrapping_neg()).cast();
                    }
                }
                curr = curr7;
                p = p.add(8);
                if p == endp {
                    break;
                }
            }
            data = p.cast();
            size = size & 7;
        }
        let mut p = data.cast::<u8>();
        let endp = p.add(size);
        while p != endp {
            let b = *p;
            p = p.add(1);
            let next = *self.prefix_dfa.offset(b as isize);
            curr = next >> (curr & 63);
            if (curr & 63) == SHIFT_DFA_FINAL * 6 {
                return p.offset((self.prefix_size as isize).wrapping_neg()).cast();
            }
        }
        Ptr::null()
    }
}

/// Finds the least significant non-zero bit in n.
pub unsafe fn find_lsb_set(n: u32) -> i32 { rt::ctz(n) }

impl Prog {
    /// An implementation of prefix accel that looks for prefix_front and
    /// prefix_back to return fewer false positives than memchr(3) alone.
    pub unsafe fn prefix_accel_front_and_back(&self, mut data: Ptr<rt::c_void>, mut size: usize) -> Ptr<rt::c_void> {
        if size < self.prefix_size {
            return Ptr::null();
        }
        // Don't bother searching the last prefix_size-1 bytes for prefix_front.
        // This also means that probing for prefix_back doesn't go out of bounds.
        size = size.wrapping_sub(self.prefix_size.wrapping_sub(1));
        // Use AVX2 to look for prefix_front and prefix_back 32 bytes at a time.
        if size >= size_of::<rt::x86::__m256i>() {
            let mut fp = data.cast::<rt::x86::__m256i>();
            let mut bp = data.cast::<i8>().add(self.prefix_size).sub(1).cast::<rt::x86::__m256i>();
            let endfp = fp.add(size / size_of::<rt::x86::__m256i>());
            let f_set1: rt::x86::__m256i = rt::x86::_mm256_set1_epi8(*self.prefix_front() as i8);
            let b_set1: rt::x86::__m256i = rt::x86::_mm256_set1_epi8(*self.prefix_back() as i8);
            loop {
                {
                    let f_loadu: rt::x86::__m256i = rt::x86::_mm256_loadu_si256(fp.raw());
                    fp = fp.add(1);
                    let b_loadu: rt::x86::__m256i = rt::x86::_mm256_loadu_si256(bp.raw());
                    bp = bp.add(1);
                    let f_cmpeq: rt::x86::__m256i = rt::x86::_mm256_cmpeq_epi8(f_set1, f_loadu);
                    let b_cmpeq: rt::x86::__m256i = rt::x86::_mm256_cmpeq_epi8(b_set1, b_loadu);
                    let fb_testz: i32 = rt::x86::_mm256_testz_si256(f_cmpeq, b_cmpeq);
                    if fb_testz == 0 {
                        // ZF: 1 means zero, 0 means non-zero.
                        let fb_and: rt::x86::__m256i = rt::x86::_mm256_and_si256(f_cmpeq, b_cmpeq);
                        let fb_movemask: i32 = rt::x86::_mm256_movemask_epi8(fb_and);
                        let fb_ctz = find_lsb_set(fb_movemask as u32);
                        return fp.sub(1).cast::<i8>().offset(fb_ctz as isize).cast();
                    }
                }
                if fp == endfp {
                    break;
                }
            }
            data = fp.cast();
            size = size % size_of::<rt::x86::__m256i>();
        }
        let p0 = data.cast::<i8>();
        let mut p = p0;
        loop {
            p = memchr(p.cast(), *self.prefix_front(), size.wrapping_sub(rt::ptr_diff(p, p0) as usize)).cast();
            if p.is_null() || *p.add(self.prefix_size.wrapping_sub(1)) as i32 == *self.prefix_back() {
                return p.cast();
            }
            p = p.add(1);
        }
    }
}
