// Copyright 2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prog.cc, third_party/re2/src/re2/prog.h

use crate::imports::construct_with_file_and_severity;
use crate::include::v8_maybe::Destroy;
use crate::lib::absl::base::call_once::once_flag;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3, FormatSpecTemplate655355_262148_655355_2,
};
use crate::lib::absl::strings::str_format::{str_format, str_format_3};
use crate::lib::algorithm::{sort_with_comp_2, sort_wrap_iter, unique};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_ptr};
use crate::lib::memory::allocator;
use crate::lib::string::{memchr, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairI32, VectorI32Vector, vector};
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::str_format_format_spec_template;
use crate::test_::unittests::copies::lib::algorithm::find_if_i32_pair;
use crate::third_party::re2::src::re2::bitmap256::Bitmap256;
use crate::third_party::re2::src::re2::dfa::DFA;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::sparse_array::{IndexValue, SparseArray};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;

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
    pub prefix_dfa: *mut usize,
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
    pub dfa_first: *mut DFA,
    /// DFA cached for kLongestMatch/kFullMatch
    pub dfa_longest: *mut DFA,
    /// map from input bytes to byte classes
    pub bytemap: [u8; 256],
    pub dfa_first_once: once_flag,
    pub dfa_longest_once: once_flag,
}

impl Prog {
    /// first byte of prefix
    #[inline(always)]
    pub unsafe fn prefix_front(&self) -> *mut i32 { &raw const self.prefix_dfa as *mut i32 }

    /// last byte of prefix
    #[inline(always)]
    pub unsafe fn prefix_back(&self) -> *mut i32 { (&raw const self.prefix_dfa as *mut u8).add(4) as *mut i32 }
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
    pub unsafe fn cap_value(&self) -> *mut i32 { &raw const self.out1 as *mut i32 }

    /// opcode == InstMatch
    ///   Match ID to identify this match (for re2::Set).
    #[inline(always)]
    pub unsafe fn match_id_value(&self) -> *mut i32 { &raw const self.out1 as *mut i32 }

    ///   byte range is lo_-hi_ inclusive
    #[inline(always)]
    pub unsafe fn lo_value(&self) -> *mut u8 { &raw const self.out1 as *mut u8 }

    #[inline(always)]
    pub unsafe fn hi_value(&self) -> *mut u8 { (&raw const self.out1 as *mut u8).add(1) }

    /// 15 bits: hint, 1 (low) bit: foldcase
    #[inline(always)]
    pub unsafe fn hint_foldcase(&self) -> *mut u16 { (&raw const self.out1 as *mut u8).add(2) as *mut u16 }

    /// opcode == InstEmptyWidth
    ///   empty is bitwise OR of kEmpty* flags above.
    #[inline(always)]
    pub unsafe fn empty_value(&self) -> *mut EmptyOp { &raw const self.out1 as *mut EmptyOp }
}

impl ProgInst {
    #[inline]
    pub unsafe fn opcode(this: *mut Self) -> InstOp { InstOp::from_raw((*this).out_opcode & 7) }

    #[inline]
    pub unsafe fn last(this: *mut Self) -> i32 { (((*this).out_opcode >> 3) & 1) as i32 }

    #[inline]
    pub unsafe fn out(this: *mut Self) -> i32 { ((*this).out_opcode >> 4) as i32 }

    #[inline]
    pub unsafe fn out1(this: *mut Self) -> i32 { (*this).out1 as i32 }

    #[inline]
    pub unsafe fn cap(this: *mut Self) -> i32 { *(*this).cap_value() }

    #[inline]
    pub unsafe fn lo(this: *mut Self) -> i32 { *(*this).lo_value() as i32 }

    #[inline]
    pub unsafe fn hi(this: *mut Self) -> i32 { *(*this).hi_value() as i32 }

    #[inline]
    pub unsafe fn foldcase(this: *mut Self) -> i32 { (*(*this).hint_foldcase() & 1) as i32 }

    #[inline]
    pub unsafe fn hint(this: *mut Self) -> i32 { *(*this).hint_foldcase() as i32 >> 1 }

    #[inline]
    pub unsafe fn match_id(this: *mut Self) -> i32 { *(*this).match_id_value() }

    #[inline]
    pub unsafe fn empty(this: *mut Self) -> EmptyOp { *(*this).empty_value() }

    #[inline]
    pub unsafe fn greedy(this: *mut Self, p: *mut Prog) -> bool {
        matches!(Self::opcode(Prog::inst(p, Self::out(this))), InstOp::InstByteRange)
            || (matches!(Self::opcode(Prog::inst(p, Self::out(this))), InstOp::InstNop)
                && matches!(
                    Self::opcode(Prog::inst(p, Self::out(Prog::inst(p, Self::out(this))))),
                    InstOp::InstByteRange
                ))
    }

    /// Does this inst (an InstByteRange) match c?
    #[inline]
    pub unsafe fn matches(this: *mut Self, mut c: i32) -> bool {
        if Self::foldcase(this) != 0 && b'A' as i32 <= c && c <= b'Z' as i32 {
            c += b'a' as i32 - b'A' as i32;
        }
        *(*this).lo_value() as i32 <= c && c <= *(*this).hi_value() as i32
    }

    /// Maximum instruction id.
    /// (Must fit in out_opcode. PatchList/last steal another bit.)
    pub const MAX_INST: i32 = (1 << 28) - 1;

    #[inline]
    pub unsafe fn set_opcode(this: *mut Self, opcode: InstOp) {
        (*this).out_opcode = ((Self::out(this) << 4) | (Self::last(this) << 3) | opcode as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_last(this: *mut Self) {
        (*this).out_opcode = ((Self::out(this) << 4) | (1 << 3) | Self::opcode(this) as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_out(this: *mut Self, out: i32) {
        (*this).out_opcode = ((out << 4) | (Self::last(this) << 3) | Self::opcode(this) as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_out_opcode(this: *mut Self, out: i32, opcode: InstOp) {
        (*this).out_opcode = ((out << 4) | (Self::last(this) << 3) | opcode as i32) as u32;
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
    pub unsafe fn inst(this: *mut Self, id: i32) -> *mut ProgInst { (*this).inst.index(id) }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> i32 { (*this).start }

    #[inline]
    pub unsafe fn set_start(this: *mut Self, start: i32) { (*this).start = start; }

    #[inline]
    pub unsafe fn start_unanchored(this: *mut Self) -> i32 { (*this).start_unanchored }

    #[inline]
    pub unsafe fn set_start_unanchored(this: *mut Self, start: i32) { (*this).start_unanchored = start; }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).size }

    #[inline]
    pub unsafe fn reversed(this: *mut Self) -> bool { (*this).reversed }

    #[inline]
    pub unsafe fn set_reversed(this: *mut Self, reversed: bool) { (*this).reversed = reversed; }

    #[inline]
    pub unsafe fn list_count(this: *mut Self) -> i32 { (*this).list_count }

    #[inline]
    pub unsafe fn inst_count(this: *mut Self, op: InstOp) -> i32 {
        *(&raw mut (*this).inst_count as *mut i32).offset(op as isize)
    }

    #[inline]
    pub unsafe fn list_heads(this: *mut Self) -> *mut u16 { (*this).list_heads.data() }

    #[inline]
    pub unsafe fn bit_state_text_max_size(this: *mut Self) -> usize { (*this).bit_state_text_max_size }

    #[inline]
    pub unsafe fn set_dfa_mem(this: *mut Self, dfa_mem: isize) { (*this).dfa_mem = dfa_mem; }

    #[inline]
    pub unsafe fn anchor_start(this: *mut Self) -> bool { (*this).anchor_start }

    #[inline]
    pub unsafe fn set_anchor_start(this: *mut Self, b: bool) { (*this).anchor_start = b; }

    #[inline]
    pub unsafe fn anchor_end(this: *mut Self) -> bool { (*this).anchor_end }

    #[inline]
    pub unsafe fn set_anchor_end(this: *mut Self, b: bool) { (*this).anchor_end = b; }

    #[inline]
    pub unsafe fn bytemap_range(this: *mut Self) -> i32 { (*this).bytemap_range }

    #[inline]
    pub unsafe fn bytemap(this: *mut Self) -> *const u8 { &raw mut (*this).bytemap as *const u8 }

    #[inline]
    pub unsafe fn can_prefix_accel(this: *mut Self) -> bool { (*this).prefix_size != 0 }

    /// Accelerates to the first likely occurrence of the prefix.
    /// Returns a pointer to the first byte or NULL if not found.
    #[inline]
    pub unsafe fn prefix_accel(this: *mut Self, data: *const rt::c_void, size: usize) -> *const rt::c_void {
        if (*this).prefix_foldcase {
            Self::prefix_accel_shift_dfa(this, data, size)
        } else if (*this).prefix_size != 1 {
            Self::prefix_accel_front_and_back(this, data, size)
        } else {
            memchr(data, *(*this).prefix_front(), size)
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
    pub unsafe fn can_bit_state(this: *mut Self) -> bool { !(*this).list_heads.data().is_null() }

    /// $0 through $4
    pub const MAX_ONE_PASS_CAPTURE: i32 = 5;
}

/// std::string_view in MSVC has iterators that aren't just pointers and
/// that don't allow comparisons between different objects - not even if
/// those objects are views into the same string! Thus, we provide these
/// conversion functions for convenience.
#[inline]
pub unsafe fn begin_ptr(s: string_view) -> *const i8 { s.data() }

#[inline]
pub unsafe fn end_ptr(s: string_view) -> *const i8 { s.data().add(s.size()) }

impl ProgInst {
    // Compiled regular expression representation.
    // Tested by compile_test.cc

    // Constructors per Inst opcode

    /// Constructors per opcode
    pub unsafe fn init_alt(this: *mut Self, out: u32, out1: u32) {
        Self::set_out_opcode(this, out as i32, InstOp::InstAlt);
        (*this).out1 = out1;
    }

    pub unsafe fn init_byte_range(this: *mut Self, lo: i32, hi: i32, foldcase: i32, out: u32) {
        Self::set_out_opcode(this, out as i32, InstOp::InstByteRange);
        *(*this).lo_value() = (lo & 0xFF) as u8;
        *(*this).hi_value() = (hi & 0xFF) as u8;
        *(*this).hint_foldcase() = (foldcase & 1) as u16;
    }

    pub unsafe fn init_capture(this: *mut Self, cap: i32, out: u32) {
        Self::set_out_opcode(this, out as i32, InstOp::InstCapture);
        *(*this).cap_value() = cap;
    }

    pub unsafe fn init_empty_width(this: *mut Self, empty: EmptyOp, out: u32) {
        Self::set_out_opcode(this, out as i32, InstOp::InstEmptyWidth);
        *(*this).empty_value() = empty;
    }

    pub unsafe fn init_match(this: *mut Self, id: i32) {
        Self::set_opcode(this, InstOp::InstMatch);
        *(*this).match_id_value() = id;
    }

    pub unsafe fn init_nop(this: *mut Self, out: u32) { Self::set_opcode(this, InstOp::InstNop); }

    pub unsafe fn init_fail(this: *mut Self) { Self::set_opcode(this, InstOp::InstFail); }

    /// Returns string representation for debugging.
    pub unsafe fn dump(ret: *mut string, this: *mut Self) {
        match Self::opcode(this) {
            InstOp::InstAlt => {
                str_format_3::<655355, 655355, i32, u32>(
                    ret,
                    &FormatSpecTemplate2::<655355, 655355>::new(c"alt -> %d | %d".as_ptr()),
                    &Self::out(this),
                    &raw const (*this).out1,
                );
            }
            InstOp::InstAltMatch => {
                str_format_3::<655355, 655355, i32, u32>(
                    ret,
                    &FormatSpecTemplate2::<655355, 655355>::new(c"altmatch -> %d | %d".as_ptr()),
                    &Self::out(this),
                    &raw const (*this).out1,
                );
            }
            InstOp::InstByteRange => {
                str_format_format_spec_template(
                    ret,
                    &FormatSpecTemplate655355_262148_655355_2::new(c"byte%s [%02x-%02x] %d -> %d".as_ptr()),
                    if Self::foldcase(this) != 0 { c"/i".as_ptr() } else { rt::EMPTY.as_ptr() },
                    (*this).lo_value(),
                    (*this).hi_value(),
                    &Self::hint(this),
                    &Self::out(this),
                );
            }
            InstOp::InstCapture => {
                str_format_3::<655355, 655355, i32, i32>(
                    ret,
                    &FormatSpecTemplate2::<655355, 655355>::new(c"capture %d -> %d".as_ptr()),
                    (*this).cap_value(),
                    &Self::out(this),
                );
            }
            InstOp::InstEmptyWidth => {
                str_format_3::<655355, 655355, i32, i32>(
                    ret,
                    &FormatSpecTemplate2::<655355, 655355>::new(c"emptywidth %#x -> %d".as_ptr()),
                    &(*(*this).empty_value() as i32),
                    &Self::out(this),
                );
            }
            InstOp::InstMatch => {
                str_format::<655355, *const i32, i32>(
                    ret,
                    &FormatSpecTemplate::<655355>::new(c"match! %d".as_ptr()),
                    &Self::match_id(this),
                );
            }
            InstOp::InstNop => {
                str_format::<655355, *const i32, i32>(
                    ret,
                    &FormatSpecTemplate::<655355>::new(c"nop -> %d".as_ptr()),
                    &Self::out(this),
                );
            }
            InstOp::InstFail => {
                crate::test_::unittests::copies::lib::absl::strings::str_format::str_format(
                    ret,
                    &FormatSpecTemplate0::new(c"fail".as_ptr()),
                );
            }
            _ => {
                str_format::<655355, *const i32, i32>(
                    ret,
                    &FormatSpecTemplate::<655355>::new(c"opcode %d".as_ptr()),
                    &(Self::opcode(this) as i32),
                );
            }
        }
    }
}

impl Prog {
    pub unsafe fn construct(this: *mut Self) {
        (*this).anchor_start = false;
        (*this).anchor_end = false;
        (*this).reversed = false;
        (*this).did_flatten = false;
        (*this).did_onepass = false;
        (*this).start = 0;
        (*this).start_unanchored = 0;
        (*this).size = 0;
        (*this).bytemap_range = 0;
        (*this).prefix_foldcase = false;
        (*this).prefix_size = 0;
        (*this).list_count = 0;
        (*this).list_heads = PODArray::<u16>::new();
        (*this).bit_state_text_max_size = 0;
        (*this).inst = PODArray::<ProgInst>::new();
        (*this).onepass_nodes = PODArray::<u8>::new();
        (*this).dfa_mem = 0;
        (*this).dfa_first = std::ptr::null_mut::<DFA>();
        (*this).dfa_longest = std::ptr::null_mut::<DFA>();
        (*this).dfa_first_once = once_flag::new();
        (*this).dfa_longest_once = once_flag::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::delete_dfa(this, (*this).dfa_longest);
        Self::delete_dfa(this, (*this).dfa_first);
        if (*this).prefix_foldcase {
            if !(*this).prefix_dfa.is_null() {
                rt::operator_delete_array((*this).prefix_dfa as *mut rt::c_void);
            }
        }
        PODArray::<u8>::destroy(&raw mut (*this).onepass_nodes);
        PODArray::<ProgInst>::destroy(&raw mut (*this).inst);
        PODArray::<u16>::destroy(&raw mut (*this).list_heads);
    }
}

rt::forward!(Prog as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[inline]
pub unsafe fn add_to_queue(q: *mut SparseSet, id: i32) {
    if id != 0 {
        SparseSet::insert(q, id);
    }
}

pub unsafe fn prog_to_string(ret: *mut string, prog: *mut Prog, q: *mut SparseSet) {
    *ret = string::new();
    let _s = rt::guard(ret);
    let mut i = SparseSet::begin(q);
    while i != SparseSet::end(q) {
        let id = *i;
        let ip = Prog::inst(prog, id);
        {
            let mut t = rt::room!(FormatSpecTemplate2<655355, 524292>);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            str_format_3::<655355, 524292, i32, string>(
                t_3.p(),
                {
                    t = FormatSpecTemplate2::<655355, 524292>::new(c"%d. %s\n".as_ptr());
                    &raw const t
                },
                &raw const id,
                {
                    ProgInst::dump(t_2.p(), ip);
                    t_2.live()
                },
            );
            string::add_assign(ret, t_3.live());
        }
        add_to_queue(q, ProgInst::out(ip));
        if matches!(ProgInst::opcode(ip), InstOp::InstAlt) || matches!(ProgInst::opcode(ip), InstOp::InstAltMatch) {
            add_to_queue(q, ProgInst::out1(ip));
        }
        i = i.add(1);
    }
    core::mem::forget(_s);
}

pub unsafe fn flattened_prog_to_string(ret: *mut string, prog: *mut Prog, start: i32) {
    *ret = string::new();
    let _s = rt::guard(ret);
    let mut id = start;
    while id < Prog::size(prog) {
        let ip = Prog::inst(prog, id);
        if ProgInst::last(ip) != 0 {
            {
                let mut t = rt::room!(FormatSpecTemplate2<655355, 524292>);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                str_format_3::<655355, 524292, i32, string>(
                    t_3.p(),
                    {
                        t = FormatSpecTemplate2::<655355, 524292>::new(c"%d. %s\n".as_ptr());
                        &raw const t
                    },
                    &raw const id,
                    {
                        ProgInst::dump(t_2.p(), ip);
                        t_2.live()
                    },
                );
                string::add_assign(ret, t_3.live());
            }
        } else {
            {
                let mut t = rt::room!(FormatSpecTemplate2<655355, 524292>);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                str_format_3::<655355, 524292, i32, string>(
                    t_3.p(),
                    {
                        t = FormatSpecTemplate2::<655355, 524292>::new(c"%d+ %s\n".as_ptr());
                        &raw const t
                    },
                    &raw const id,
                    {
                        ProgInst::dump(t_2.p(), ip);
                        t_2.live()
                    },
                );
                string::add_assign(ret, t_3.live());
            }
        }
        id = id.wrapping_add(1);
    }
    core::mem::forget(_s);
}

impl Prog {
    /// Returns string representation of program for debugging.
    pub unsafe fn dump(ret: *mut string, this: *mut Self) {
        if (*this).did_flatten {
            flattened_prog_to_string(ret, this, (*this).start);
            return;
        }
        rt::scoped!(SparseSet, q = SparseSet::new((*this).size));
        add_to_queue(&raw mut q, (*this).start);
        prog_to_string(ret, this, &raw mut q);
    }

    pub unsafe fn dump_unanchored(ret: *mut string, this: *mut Self) {
        if (*this).did_flatten {
            flattened_prog_to_string(ret, this, (*this).start_unanchored);
            return;
        }
        rt::scoped!(SparseSet, q = SparseSet::new((*this).size));
        add_to_queue(&raw mut q, (*this).start_unanchored);
        prog_to_string(ret, this, &raw mut q);
    }

    pub unsafe fn dump_byte_map(ret: *mut string, this: *mut Self) {
        *ret = string::new();
        let _map = rt::guard(ret);
        let mut c: i32 = 0;
        while c < 256 {
            let b = *(&raw mut (*this).bytemap as *mut u8).offset(c as isize) as i32;
            let lo = c;
            while c < 256 - 1 && *(&raw mut (*this).bytemap as *mut u8).offset((c + 1) as isize) as i32 == b {
                c += 1;
            }
            let hi = c;
            {
                let mut t = rt::room!(FormatSpecTemplate3<655355, 655355, 655355>);
                rt::temp!(t_2, string);
                crate::lib::absl::strings::str_format::str_format_format_spec_template::<i32>(
                    t_2.p(),
                    {
                        t = FormatSpecTemplate3::<655355, 655355, 655355>::new(c"[%02x-%02x] -> %d\n".as_ptr());
                        &raw const t
                    },
                    &raw const lo,
                    &raw const hi,
                    &raw const b,
                );
                string::add_assign(ret, t_2.live());
            }
            c = c.wrapping_add(1);
        }
        core::mem::forget(_map);
    }
}

/// Is ip a guaranteed match at end of text, perhaps after some capturing?
pub unsafe fn is_match(prog: *mut Prog, mut ip: *mut ProgInst) -> bool {
    loop {
        match ProgInst::opcode(ip) {
            InstOp::InstAlt
            | InstOp::InstAltMatch
            | InstOp::InstByteRange
            | InstOp::InstFail
            | InstOp::InstEmptyWidth => return false,
            InstOp::InstCapture | InstOp::InstNop => {
                ip = Prog::inst(prog, ProgInst::out(ip));
            }
            InstOp::InstMatch => return true,
            _ => {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p(),
                        c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                        208,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_v_inst_op(
                        LogMessage::shl_i8::<31>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"Unexpected opcode in IsMatch: \0"),
                        ),
                        &ProgInst::opcode(ip),
                    ));
                }
                return false;
            }
        }
    }
}

impl Prog {
    /// Run peep-hole optimizer on program.
    /// Peep-hole optimizer.
    pub unsafe fn optimize(this: *mut Self) {
        rt::scoped!(SparseSet, q = SparseSet::new((*this).size));
        // Eliminate nops.  Most are taken out during compilation
        // but a few are hard to avoid.
        SparseSet::clear(&raw mut q);
        add_to_queue(&raw mut q, (*this).start);
        let mut i = SparseSet::begin(&raw mut q);
        while i != SparseSet::end(&raw mut q) {
            let id = *i;
            let ip = Self::inst(this, id);
            let mut j = ProgInst::out(ip);
            let mut jp = std::ptr::null_mut::<ProgInst>();
            while j != 0
                && matches!(
                    ProgInst::opcode({
                        jp = Self::inst(this, j);
                        jp
                    }),
                    InstOp::InstNop
                )
            {
                j = ProgInst::out(jp);
            }
            ProgInst::set_out(ip, j);
            add_to_queue(&raw mut q, ProgInst::out(ip));
            if matches!(ProgInst::opcode(ip), InstOp::InstAlt) {
                j = ProgInst::out1(ip);
                while j != 0
                    && matches!(
                        ProgInst::opcode({
                            jp = Self::inst(this, j);
                            jp
                        }),
                        InstOp::InstNop
                    )
                {
                    j = ProgInst::out(jp);
                }
                (*ip).out1 = j as u32;
                add_to_queue(&raw mut q, ProgInst::out1(ip));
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
        SparseSet::clear(&raw mut q);
        add_to_queue(&raw mut q, (*this).start);
        let mut i = SparseSet::begin(&raw mut q);
        while i != SparseSet::end(&raw mut q) {
            'next: {
                let id = *i;
                let ip = Self::inst(this, id);
                add_to_queue(&raw mut q, ProgInst::out(ip));
                if matches!(ProgInst::opcode(ip), InstOp::InstAlt) {
                    add_to_queue(&raw mut q, ProgInst::out1(ip));
                }
                if matches!(ProgInst::opcode(ip), InstOp::InstAlt) {
                    let mut j = Self::inst(this, ProgInst::out(ip));
                    let k = Self::inst(this, ProgInst::out1(ip));
                    if matches!(ProgInst::opcode(j), InstOp::InstByteRange)
                        && ProgInst::out(j) == id
                        && ProgInst::lo(j) == 0
                        && ProgInst::hi(j) == 0xFF
                        && is_match(this, k)
                    {
                        ProgInst::set_opcode(ip, InstOp::InstAltMatch);
                        break 'next;
                    }
                    if is_match(this, j)
                        && matches!(ProgInst::opcode(k), InstOp::InstByteRange)
                        && ProgInst::out(k) == id
                        && ProgInst::lo(k) == 0
                        && ProgInst::hi(k) == 0xFF
                    {
                        ProgInst::set_opcode(ip, InstOp::InstAltMatch);
                    }
                }
            }
            i = i.add(1);
        }
    }

    /// Returns the set of kEmpty flags that are in effect at
    /// position p within context.
    pub unsafe fn empty_flags(text: string_view, p: *const i8) -> u32 {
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
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32PairI32::destroy(&raw mut (*this).ranges);
        VectorI32PairI32::destroy(&raw mut (*this).colormap);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).splits = Bitmap256::new();
        (*this).colormap = VectorI32PairI32::new();
        (*this).ranges = VectorI32PairI32::new();
        // Initial state: the [0-255] range has color 256.
        // This will avoid problems during the second phase,
        // in which we assign byte classes numbered from 0.
        Bitmap256::set(&raw mut (*this).splits, 255);
        (*this).colors[255] = 256;
        (*this).nextcolor = 257;
    }
}

impl rt::Destroy for ByteMapBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ByteMapBuilder) { ByteMapBuilder::destroy(this) }
}

impl ByteMapBuilder {
    pub unsafe fn mark(this: *mut Self, lo: i32, hi: i32) {
        // Ignore any [0-255] ranges. They cause us to recolor every range, which
        // has no effect on the eventual result and is therefore a waste of time.
        if lo == 0 && hi == 255 {
            return;
        }
        VectorI32PairI32::emplace_back::<i32, i32, *mut i32, *mut i32>(&raw mut (*this).ranges, lo, hi);
    }

    pub unsafe fn merge(this: *mut Self) {
        let mut it =
            __wrap_iter::<*const pair<i32, i32>>::from_ptr(VectorI32PairI32::begin_mut(&raw mut (*this).ranges));
        while !eq_wrap_iter_ptr::<pair<i32, i32>>(it, VectorI32PairI32::end_mut(&raw mut (*this).ranges)) {
            let lo = (*it.arrow()).first.wrapping_sub(1);
            let hi = (*it.arrow()).second;
            if 0 <= lo && !Bitmap256::test(&raw const (*this).splits, lo) {
                Bitmap256::set(&raw mut (*this).splits, lo);
                let next = Bitmap256::find_next_set_bit(&raw const (*this).splits, lo.wrapping_add(1));
                *(&raw mut (*this).colors as *mut i32).offset(lo as isize) =
                    *(&raw mut (*this).colors as *mut i32).offset(next as isize);
            }
            if !Bitmap256::test(&raw const (*this).splits, hi) {
                Bitmap256::set(&raw mut (*this).splits, hi);
                let next = Bitmap256::find_next_set_bit(&raw const (*this).splits, hi.wrapping_add(1));
                *(&raw mut (*this).colors as *mut i32).offset(hi as isize) =
                    *(&raw mut (*this).colors as *mut i32).offset(next as isize);
            }
            let mut c = lo.wrapping_add(1);
            while c < 256 {
                let next = Bitmap256::find_next_set_bit(&raw const (*this).splits, c);
                *(&raw mut (*this).colors as *mut i32).offset(next as isize) =
                    Self::recolor(this, *(&raw mut (*this).colors as *mut i32).offset(next as isize));
                if next == hi {
                    break;
                }
                c = next.wrapping_add(1);
            }
            __wrap_iter::<*const pair<i32, i32>>::inc(&raw mut it);
        }
        VectorI32PairI32::clear(&raw mut (*this).colormap);
        VectorI32PairI32::clear(&raw mut (*this).ranges);
    }

    pub unsafe fn build(this: *mut Self, bytemap: *mut u8, bytemap_range: *mut i32) {
        // Assign byte classes numbered from 0.
        (*this).nextcolor = 0;
        let mut c: i32 = 0;
        while c < 256 {
            let next = Bitmap256::find_next_set_bit(&raw const (*this).splits, c);
            let b = Self::recolor(this, *(&raw mut (*this).colors as *mut i32).offset(next as isize)) as u8;
            while c <= next {
                *bytemap.offset(c as isize) = b;
                c = c.wrapping_add(1);
            }
        }
        *bytemap_range = (*this).nextcolor;
    }

    pub unsafe fn recolor(this: *mut Self, oldcolor: i32) -> i32 {
        // Yes, this is a linear search. There can be at most 256
        // colors and there will typically be far fewer than that.
        // Also, we need to consider keys *and* values in order to
        // avoid recoloring a given range more than once per batch.
        let it = __wrap_iter::<*const pair<i32, i32>>::from_ptr(find_if_i32_pair(
            VectorI32PairI32::begin_mut(&raw mut (*this).colormap),
            VectorI32PairI32::end_mut(&raw mut (*this).colormap),
            move |kv: pair<i32, i32>| kv.first == oldcolor || kv.second == oldcolor,
        ));
        if !eq_wrap_iter_ptr::<pair<i32, i32>>(it, VectorI32PairI32::end_mut(&raw mut (*this).colormap)) {
            return (*it.arrow()).second;
        }
        let newcolor = (*this).nextcolor;
        (*this).nextcolor = (*this).nextcolor.wrapping_add(1);
        VectorI32PairI32::emplace_back::<i32, i32, *mut i32, *mut i32>(&raw mut (*this).colormap, oldcolor, newcolor);
        newcolor
    }
}

impl Prog {
    /// Compute bytemap.
    pub unsafe fn compute_byte_map(this: *mut Self) {
        // Fill in bytemap with byte classes for the program.
        // Ranges of bytes that are treated indistinguishably
        // will be mapped to a single byte class.
        rt::object!(builder = ByteMapBuilder::construct());
        // Don't repeat the work for ^ and $.
        let mut marked_line_boundaries = false;
        // Don't repeat the work for \b and \B.
        let mut marked_word_boundaries = false;
        let mut id: i32 = 0;
        while id < Self::size(this) {
            'next: {
                let ip = Self::inst(this, id);
                if matches!(ProgInst::opcode(ip), InstOp::InstByteRange) {
                    let lo = ProgInst::lo(ip);
                    let hi = ProgInst::hi(ip);
                    ByteMapBuilder::mark(builder, lo, hi);
                    if ProgInst::foldcase(ip) != 0 && lo <= b'z' as i32 && hi >= b'a' as i32 {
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
                            ByteMapBuilder::mark(builder, foldlo, foldhi);
                        }
                    }
                    // If this Inst is not the last Inst in its list AND the next Inst is
                    // also a byte_range AND the Insts have the same out, defer the merge.
                    if ProgInst::last(ip) == 0
                        && matches!(ProgInst::opcode(Self::inst(this, id + 1)), InstOp::InstByteRange)
                        && ProgInst::out(ip) == ProgInst::out(Self::inst(this, id + 1))
                    {
                        break 'next;
                    }
                    ByteMapBuilder::merge(builder);
                } else if matches!(ProgInst::opcode(ip), InstOp::InstEmptyWidth) {
                    if (ProgInst::empty(ip) & (EMPTY_BEGIN_LINE | EMPTY_END_LINE)) as i32 != 0
                        && !marked_line_boundaries
                    {
                        ByteMapBuilder::mark(builder, b'\n' as i32, b'\n' as i32);
                        ByteMapBuilder::merge(builder);
                        marked_line_boundaries = true;
                    }
                    if (ProgInst::empty(ip) & (EMPTY_WORD_BOUNDARY | EMPTY_NON_WORD_BOUNDARY)) as i32 != 0
                        && !marked_word_boundaries
                    {
                        // We require two batches here: the first for ranges that are word
                        // characters, the second for ranges that are not word characters.
                        {
                            let mut t = rt::room!([bool; 2]);
                            *(&raw mut t as *mut bool) = true;
                            *(&raw mut t as *mut bool).add(1) = false;
                            let range = initializer_list::<bool>::of(&raw mut t);
                            for isword in rt::values(range.begin(), range.end()) {
                                let mut j: i32 = 0;
                                let mut i: i32 = 0;
                                while i < 256 {
                                    j = i + 1;
                                    while j < 256 && Self::is_word_char(i as u8) == Self::is_word_char(j as u8) {
                                        j += 1;
                                    }
                                    if Self::is_word_char(i as u8) == isword {
                                        ByteMapBuilder::mark(builder, i, j.wrapping_sub(1));
                                    }
                                    i = j;
                                }
                                ByteMapBuilder::merge(builder);
                            }
                        }
                        marked_word_boundaries = true;
                    }
                }
            }
            id += 1;
        }
        ByteMapBuilder::build(builder, &raw mut (*this).bytemap as *mut u8, &raw mut (*this).bytemap_range);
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
    pub unsafe fn flatten(this: *mut Self) {
        if (*this).did_flatten {
            return;
        }
        (*this).did_flatten = true;
        // Scratch structures. It's important that these are reused by functions
        // that we call in loops because they would thrash the heap otherwise.
        rt::scoped!(SparseSet, reachable = SparseSet::new(Self::size(this)));
        rt::scoped!(vector<i32, allocator<i32>>, stk = vector::<i32, allocator<i32>>::new());
        vector::<i32, allocator<i32>>::reserve(&raw mut stk, Self::size(this) as usize);
        // First pass: Marks "successor roots" and predecessors.
        // Builds the mapping from inst-ids to root-ids.
        rt::scoped!(SparseArray<i32>, rootmap = SparseArray::<i32>::with_max_size(Self::size(this)));
        rt::scoped!(SparseArray<i32>, predmap = SparseArray::<i32>::with_max_size(Self::size(this)));
        rt::scoped!(VectorI32Vector, predvec = VectorI32Vector::new());
        Self::mark_successors(
            this,
            &raw mut rootmap,
            &raw mut predmap,
            &raw mut predvec,
            &raw mut reachable,
            &raw mut stk,
        );
        // Second pass: Marks "dominator roots".
        rt::scoped!(SparseArray<i32>, sorted = SparseArray::<i32>::new_copy(&raw const rootmap));
        sort_with_comp_2::<IndexValue<i32>, Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>(
            SparseArray::<i32>::begin(&raw mut sorted),
            SparseArray::<i32>::end(&raw mut sorted),
            Some(SparseArray::<i32>::less_plain),
        );
        let mut i = SparseArray::<i32>::end(&raw mut sorted).sub(1) as *const IndexValue<i32>;
        while i != SparseArray::<i32>::begin(&raw mut sorted) as *const IndexValue<i32> {
            if (*i).index() != Self::start_unanchored(this) && (*i).index() != Self::start(this) {
                Self::mark_dominator(
                    this,
                    (*i).index(),
                    &raw mut rootmap,
                    &raw mut predmap,
                    &raw mut predvec,
                    &raw mut reachable,
                    &raw mut stk,
                );
            }
            i = i.sub(1);
        }
        // Third pass: Emits "lists". Remaps outs to root-ids.
        // Builds the mapping from root-ids to flat-ids.
        rt::scoped!(vector<i32, allocator<i32>>, flatmap = vector::<i32, allocator<i32>>::with_n(SparseArray::<i32>::size(&raw const rootmap) as usize));
        rt::scoped!(vector<ProgInst, allocator<ProgInst>>, flat = vector::<ProgInst, allocator<ProgInst>>::new());
        vector::<ProgInst, allocator<ProgInst>>::reserve(&raw mut flat, Self::size(this) as usize);
        let mut i = SparseArray::<i32>::begin(&raw mut rootmap) as *const IndexValue<i32>;
        while i != SparseArray::<i32>::end(&raw mut rootmap) as *const IndexValue<i32> {
            *vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, *IndexValue::<i32>::value(i) as usize) =
                vector::<ProgInst, allocator<ProgInst>>::size(&raw const flat) as i32;
            Self::emit_list(this, (*i).index(), &raw mut rootmap, &raw mut flat, &raw mut reachable, &raw mut stk);
            ProgInst::set_last(vector::<ProgInst, allocator<ProgInst>>::back_mut(&raw mut flat));
            // We have the bounds of the "list", so this is the
            // most convenient point at which to compute hints.
            Self::compute_hints(
                this,
                &raw mut flat,
                *vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, *IndexValue::<i32>::value(i) as usize),
                vector::<ProgInst, allocator<ProgInst>>::size(&raw const flat) as i32,
            );
            i = i.add(1);
        }
        (*this).list_count = vector::<i32, allocator<i32>>::size(&raw const flatmap) as i32;
        for i in 0..InstOp::NumInst as i32 {
            *(&raw mut (*this).inst_count as *mut i32).offset(i as isize) = 0;
        }
        // Fourth pass: Remaps outs to flat-ids.
        // Counts instructions by opcode.
        let mut id: i32 = 0;
        while id < vector::<ProgInst, allocator<ProgInst>>::size(&raw const flat) as i32 {
            let ip = vector::<ProgInst, allocator<ProgInst>>::index_mut(&raw mut flat, id as usize);
            // handled in emit_list()
            if !matches!(ProgInst::opcode(ip), InstOp::InstAltMatch) {
                ProgInst::set_out(
                    ip,
                    *vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, ProgInst::out(ip) as usize),
                );
            }
            let p = (&raw mut (*this).inst_count as *mut i32).offset(ProgInst::opcode(ip) as isize);
            *p = (*p).wrapping_add(1);
            id += 1;
        }
        // Remap start_unanchored and start.
        if Self::start_unanchored(this) != 0 {
            if Self::start_unanchored(this) == Self::start(this) {
                Self::set_start_unanchored(this, *vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, 1));
                Self::set_start(this, *vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, 1));
            } else {
                Self::set_start_unanchored(this, *vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, 1));
                Self::set_start(this, *vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, 2));
            }
        }
        // Finally, replace the old instructions with the new instructions.
        (*this).size = vector::<ProgInst, allocator<ProgInst>>::size(&raw const flat) as i32;
        PODArray::<ProgInst>::assign_move(
            &raw mut (*this).inst,
            &mut rt::scoped(PODArray::<ProgInst>::with_len((*this).size)).0,
        );
        rt::memmove(
            (*this).inst.data() as *mut rt::c_void,
            vector::<ProgInst, allocator<ProgInst>>::data_mut(&raw mut flat) as *const rt::c_void,
            ((*this).size as usize).wrapping_mul(size_of::<ProgInst>()),
        );
        // Populate the list heads for BitState.
        // 512 instructions limits the memory footprint to 1KiB.
        if (*this).size <= 512 {
            PODArray::<u16>::assign_move(
                &raw mut (*this).list_heads,
                &mut rt::scoped(PODArray::<u16>::with_len((*this).size)).0,
            );
            // 0xFF makes it more obvious if we try to look up a non-head.
            rt::memset(
                (*this).list_heads.data() as *mut rt::c_void,
                0xFFi32,
                ((*this).size as usize).wrapping_mul(size_of::<u16>()),
            );
            let mut i: i32 = 0;
            while i < (*this).list_count {
                *(*this).list_heads.index(*vector::<i32, allocator<i32>>::index_mut(&raw mut flatmap, i as usize)) =
                    i as u16;
                i += 1;
            }
        }
        // BitState allocates a bitmap of size list_count * (text.size()+1)
        // for tracking pairs of possibilities that it has already explored.
        let bit_state_bitmap_max_size = (256i32 * 1024) as usize; // max size in bits
        (*this).bit_state_text_max_size =
            rt::div(bit_state_bitmap_max_size, (*this).list_count as usize).wrapping_sub(1);
    }

    /// Walks the Prog; the "successor roots" or predecessors of the reachable
    /// instructions are marked in rootmap or predmap/predvec, respectively.
    /// reachable and stk are preallocated scratch structures.
    pub unsafe fn mark_successors(
        this: *mut Self,
        rootmap: *mut SparseArray<i32>,
        predmap: *mut SparseArray<i32>,
        predvec: *mut VectorI32Vector,
        reachable: *mut SparseSet,
        stk: *mut vector<i32, allocator<i32>>,
    ) {
        // Mark the InstFail instruction.
        SparseArray::<i32>::set_new(rootmap, 0, &SparseArray::<i32>::size(rootmap));
        // Mark the start_unanchored and start instructions.
        if !SparseArray::<i32>::has_index(rootmap, Self::start_unanchored(this)) {
            SparseArray::<i32>::set_new(rootmap, Self::start_unanchored(this), &SparseArray::<i32>::size(rootmap));
        }
        if !SparseArray::<i32>::has_index(rootmap, Self::start(this)) {
            SparseArray::<i32>::set_new(rootmap, Self::start(this), &SparseArray::<i32>::size(rootmap));
        }
        SparseSet::clear(reachable);
        vector::<i32, allocator<i32>>::clear(stk);
        vector::<i32, allocator<i32>>::push_back_move(stk, Self::start_unanchored(this));
        'outer: while !vector::<i32, allocator<i32>>::empty(stk) {
            let mut id = *vector::<i32, allocator<i32>>::back_mut(stk);
            vector::<i32, allocator<i32>>::pop_back(stk);
            loop {
                if SparseSet::contains(reachable, id) {
                    continue 'outer;
                }
                SparseSet::insert_new(reachable, id);
                let ip = Self::inst(this, id);
                match ProgInst::opcode(ip) {
                    InstOp::InstAltMatch | InstOp::InstAlt => {
                        // Mark this instruction as a predecessor of each out.
                        {
                            let mut t = rt::room!([i32; 2]);
                            *(&raw mut t as *mut i32) = ProgInst::out(ip);
                            *(&raw mut t as *mut i32).add(1) = ProgInst::out1(ip);
                            let range = initializer_list::<i32>::of(&raw mut t);
                            for out in rt::values(range.begin(), range.end()) {
                                if !SparseArray::<i32>::has_index(predmap, out) {
                                    SparseArray::<i32>::set_new(predmap, out, &(VectorI32Vector::size(predvec) as i32));
                                    VectorI32Vector::emplace_back_2(predvec);
                                }
                                vector::<i32, allocator<i32>>::emplace_back_13(
                                    VectorI32Vector::index_mut(
                                        predvec,
                                        *SparseArray::<i32>::get_existing(predmap, out) as usize,
                                    ),
                                    id,
                                );
                            }
                        }
                        vector::<i32, allocator<i32>>::push_back_move(stk, ProgInst::out1(ip));
                        id = ProgInst::out(ip);
                        continue;
                    }
                    InstOp::InstByteRange | InstOp::InstCapture | InstOp::InstEmptyWidth => {
                        // Mark the out of this instruction as a "root".
                        if !SparseArray::<i32>::has_index(rootmap, ProgInst::out(ip)) {
                            SparseArray::<i32>::set_new(rootmap, ProgInst::out(ip), &SparseArray::<i32>::size(rootmap));
                        }
                        id = ProgInst::out(ip);
                        continue;
                    }
                    InstOp::InstNop => {
                        id = ProgInst::out(ip);
                        continue;
                    }
                    InstOp::InstMatch | InstOp::InstFail => {}
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            687,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_v_inst_op(
                            LogMessage::shl_i8::<19>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"unhandled opcode: \0"),
                            ),
                            &ProgInst::opcode(ip),
                        ));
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
        this: *mut Self,
        root: i32,
        rootmap: *mut SparseArray<i32>,
        predmap: *mut SparseArray<i32>,
        predvec: *mut VectorI32Vector,
        reachable: *mut SparseSet,
        stk: *mut vector<i32, allocator<i32>>,
    ) {
        SparseSet::clear(reachable);
        vector::<i32, allocator<i32>>::clear(stk);
        vector::<i32, allocator<i32>>::push_back_copy(stk, root);
        'outer: while !vector::<i32, allocator<i32>>::empty(stk) {
            let mut id = *vector::<i32, allocator<i32>>::back_mut(stk);
            vector::<i32, allocator<i32>>::pop_back(stk);
            loop {
                if SparseSet::contains(reachable, id) {
                    continue 'outer;
                }
                SparseSet::insert_new(reachable, id);
                if id != root && SparseArray::<i32>::has_index(rootmap, id) {
                    // We reached another "tree" via epsilon transition.
                    continue 'outer;
                }
                let ip = Self::inst(this, id);
                match ProgInst::opcode(ip) {
                    InstOp::InstAltMatch | InstOp::InstAlt => {
                        vector::<i32, allocator<i32>>::push_back_move(stk, ProgInst::out1(ip));
                        id = ProgInst::out(ip);
                        continue;
                    }
                    InstOp::InstByteRange | InstOp::InstCapture | InstOp::InstEmptyWidth => {}
                    InstOp::InstNop => {
                        id = ProgInst::out(ip);
                        continue;
                    }
                    InstOp::InstMatch | InstOp::InstFail => {}
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            747,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_v_inst_op(
                            LogMessage::shl_i8::<19>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"unhandled opcode: \0"),
                            ),
                            &ProgInst::opcode(ip),
                        ));
                    }
                }
                break;
            }
        }
        let mut i = SparseSet::begin(reachable) as *const i32;
        while i != SparseSet::end(reachable) as *const i32 {
            let mut id = *i;
            if SparseArray::<i32>::has_index(predmap, id) {
                let range =
                    VectorI32Vector::index_mut(predvec, *SparseArray::<i32>::get_existing(predmap, id) as usize);
                for pred in rt::values(
                    vector::<i32, allocator<i32>>::begin_mut(range).__i,
                    vector::<i32, allocator<i32>>::end_mut(range).__i,
                ) {
                    if !SparseSet::contains(reachable, pred) {
                        // id has a predecessor that cannot be reached from root!
                        // Therefore, id must be a "root" too - mark it as such.
                        if !SparseArray::<i32>::has_index(rootmap, id) {
                            SparseArray::<i32>::set_new(rootmap, id, &SparseArray::<i32>::size(rootmap));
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
        this: *mut Self,
        root: i32,
        rootmap: *mut SparseArray<i32>,
        flat: *mut vector<ProgInst, allocator<ProgInst>>,
        reachable: *mut SparseSet,
        stk: *mut vector<i32, allocator<i32>>,
    ) {
        SparseSet::clear(reachable);
        vector::<i32, allocator<i32>>::clear(stk);
        vector::<i32, allocator<i32>>::push_back_copy(stk, root);
        'outer: while !vector::<i32, allocator<i32>>::empty(stk) {
            let mut id = *vector::<i32, allocator<i32>>::back_mut(stk);
            vector::<i32, allocator<i32>>::pop_back(stk);
            loop {
                if SparseSet::contains(reachable, id) {
                    continue 'outer;
                }
                SparseSet::insert_new(reachable, id);
                if id != root && SparseArray::<i32>::has_index(rootmap, id) {
                    // We reached another "tree" via epsilon transition. Emit a InstNop
                    // instruction so that the Prog does not become quadratically larger.
                    vector::<ProgInst, allocator<ProgInst>>::emplace_back_2(flat);
                    ProgInst::set_opcode(vector::<ProgInst, allocator<ProgInst>>::back_mut(flat), InstOp::InstNop);
                    ProgInst::set_out(
                        vector::<ProgInst, allocator<ProgInst>>::back_mut(flat),
                        *SparseArray::<i32>::get_existing(rootmap, id),
                    );
                    continue 'outer;
                }
                let ip = Self::inst(this, id);
                let on = ProgInst::opcode(ip);
                match on {
                    InstOp::InstAltMatch | InstOp::InstAlt => {
                        if on == InstOp::InstAltMatch {
                            vector::<ProgInst, allocator<ProgInst>>::emplace_back_2(flat);
                            ProgInst::set_opcode(
                                vector::<ProgInst, allocator<ProgInst>>::back_mut(flat),
                                InstOp::InstAltMatch,
                            );
                            ProgInst::set_out(
                                vector::<ProgInst, allocator<ProgInst>>::back_mut(flat),
                                vector::<ProgInst, allocator<ProgInst>>::size(flat) as i32,
                            );
                            (*vector::<ProgInst, allocator<ProgInst>>::back_mut(flat)).out1 =
                                (vector::<ProgInst, allocator<ProgInst>>::size(flat) as u32).wrapping_add(1);
                        }
                        vector::<i32, allocator<i32>>::push_back_move(stk, ProgInst::out1(ip));
                        id = ProgInst::out(ip);
                        continue;
                    }
                    InstOp::InstByteRange | InstOp::InstCapture | InstOp::InstEmptyWidth => {
                        vector::<ProgInst, allocator<ProgInst>>::emplace_back_2(flat);
                        rt::memmove_inline(
                            vector::<ProgInst, allocator<ProgInst>>::back_mut(flat) as *mut rt::c_void,
                            ip as *const rt::c_void,
                            size_of::<ProgInst>(),
                        );
                        ProgInst::set_out(
                            vector::<ProgInst, allocator<ProgInst>>::back_mut(flat),
                            *SparseArray::<i32>::get_existing(rootmap, ProgInst::out(ip)),
                        );
                    }
                    InstOp::InstNop => {
                        id = ProgInst::out(ip);
                        continue;
                    }
                    InstOp::InstMatch | InstOp::InstFail => {
                        vector::<ProgInst, allocator<ProgInst>>::emplace_back_2(flat);
                        rt::memmove_inline(
                            vector::<ProgInst, allocator<ProgInst>>::back_mut(flat) as *mut rt::c_void,
                            ip as *const rt::c_void,
                            size_of::<ProgInst>(),
                        );
                    }
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            814,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_v_inst_op(
                            LogMessage::shl_i8::<19>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"unhandled opcode: \0"),
                            ),
                            &ProgInst::opcode(ip),
                        ));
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
    pub unsafe fn compute_hints(
        this: *mut Self,
        flat: *mut vector<ProgInst, allocator<ProgInst>>,
        begin: i32,
        end: i32,
    ) {
        let mut splits = Bitmap256::new();
        rt::local!(colors, [i32; 256]);
        let mut dirty = false;
        let mut id = end;
        while id >= begin {
            'next: {
                if id == end
                    || !matches!(
                        ProgInst::opcode(vector::<ProgInst, allocator<ProgInst>>::index_mut(flat, id as usize)),
                        InstOp::InstByteRange
                    )
                {
                    if dirty {
                        dirty = false;
                        Bitmap256::clear(&raw mut splits);
                    }
                    Bitmap256::set(&raw mut splits, 255);
                    (*colors)[255] = id;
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
                    let splits = &raw mut splits;
                    let first = &raw mut first;
                    let id = &raw const id;
                    move |mut lo: i32, hi: i32| {
                        // Like ByteMapBuilder, we split at lo-1 and at hi.
                        lo = lo.wrapping_sub(1);
                        if 0 <= lo && !Bitmap256::test(splits, lo) {
                            Bitmap256::set(splits, lo);
                            let next = Bitmap256::find_next_set_bit(splits, lo.wrapping_add(1));
                            *(colors as *mut i32).offset(lo as isize) = *(colors as *mut i32).offset(next as isize);
                        }
                        if !Bitmap256::test(splits, hi) {
                            Bitmap256::set(splits, hi);
                            let next = Bitmap256::find_next_set_bit(splits, hi.wrapping_add(1));
                            *(colors as *mut i32).offset(hi as isize) = *(colors as *mut i32).offset(next as isize);
                        }
                        let mut c = lo.wrapping_add(1);
                        while c < 256 {
                            let next = Bitmap256::find_next_set_bit(splits, c);
                            // Ratchet backwards...
                            *first = (*first).min(*(colors as *mut i32).offset(next as isize));
                            // Recolor with id - because it's the new nearest conflict!
                            *(colors as *mut i32).offset(next as isize) = *id;
                            if next == hi {
                                break;
                            }
                            c = next.wrapping_add(1);
                        }
                    }
                };
                let ip = vector::<ProgInst, allocator<ProgInst>>::index_mut(flat, id as usize);
                let mut lo = ProgInst::lo(ip);
                let hi = ProgInst::hi(ip);
                recolor(lo, hi);
                if ProgInst::foldcase(ip) != 0 && lo <= b'z' as i32 && hi >= b'a' as i32 {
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
                    *(*ip).hint_foldcase() |= hint << 1;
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
pub unsafe fn build_shift_dfa(prefix: *mut string) -> *mut usize {
    // This constant is for convenience now and also for correctness later when
    // we clobber the prefix, but still need to know how long it was initially.
    let size = string::size(prefix);
    // Construct the NFA.
    // The table is indexed by input byte; each element is a bitfield of states
    // reachable by the input byte. Given a bitfield of the current states, the
    // bitfield of states reachable from those is - for this specific purpose -
    // always ((ncurr << 1) | 1). Intersecting the reachability bitfields gives
    // the bitfield of the next states reached by stepping over the input byte.
    // Credits for this technique: the Hyperscan paper by Geoff Langdale et al.
    let mut nfa: [u16; 256] = [0; 256];
    for i in 0..size {
        let mut b = *string::index_mut(prefix, i) as u8;
        *(&raw mut nfa as *mut u16).offset(b as isize) |= 1i32.wrapping_shl((i + 1) as u32) as u16;
    }
    // This is the `\C*?` for unanchored search.
    for b in 0..256i32 {
        *(&raw mut nfa as *mut u16).offset(b as isize) |= 1;
    }
    // This maps from DFA state to NFA states; the reverse mapping is used when
    // recording transitions and gets implemented with plain old linear search.
    // The "Shift DFA" technique limits this to ten states when using uint64_t;
    // to allow for the initial state, we use at most nine bytes of the prefix.
    // That same limit is also why uint16_t is sufficient for the NFA bitfield.
    let mut states: [u16; SHIFT_DFA_FINAL + 1] = [0; SHIFT_DFA_FINAL + 1];
    states[0] = 1;
    for dcurr in 0..size {
        let mut b = *string::index_mut(prefix, dcurr) as u8;
        let ncurr = *(&raw mut states as *mut u16).add(dcurr);
        let nnext = *(&raw mut nfa as *mut u16).offset(b as isize) & ((ncurr << 1) | 1);
        let mut dnext = dcurr + 1;
        if dnext == size {
            dnext = SHIFT_DFA_FINAL;
        }
        *(&raw mut states as *mut u16).add(dnext) = nnext;
    }
    // Sort and unique the bytes of the prefix to avoid repeating work while we
    // record transitions. This clobbers the prefix, but it's no longer needed.
    sort_wrap_iter::<i8>(string::begin_mut(prefix), string::end_mut(prefix));
    string::erase_with_last(
        prefix,
        __wrap_iter::<*const i8>::from_ptr(unique::<__wrap_iter<*mut i8>>(
            string::begin_mut(prefix),
            string::end_mut(prefix),
        )),
        __wrap_iter::<*const i8>::from_ptr(string::end_mut(prefix)),
    );
    // Construct the DFA.
    // The table is indexed by input byte; each element is effectively a packed
    // array of uint6_t; each array value will be multiplied by six in order to
    // avoid having to do so later in the hot loop as well as masking/shifting.
    // Credits for this technique: "Shift-based DFAs" on GitHub by Per Vognsen.
    let dfa = rt::operator_new_array(size_of::<[usize; 256]>()) as *mut usize;
    rt::construct_array(dfa, 256usize, |e_2| *e_2 = 0);
    // Record a transition from each state for each of the bytes of the prefix.
    // Note that all other input bytes go back to the initial state by default.
    for dcurr in 0..size {
        let mut begin = string::begin_mut(prefix);
        let end = string::end_mut(prefix);
        while !eq_wrap_iter::<i8>(begin, end) {
            let mut b = *begin.deref() as u8;
            let ncurr = *(&raw mut states as *mut u16).add(dcurr);
            let nnext = *(&raw mut nfa as *mut u16).offset(b as isize) & ((ncurr << 1) | 1);
            let mut dnext: usize = 0;
            while *(&raw mut states as *mut u16).add(dnext) != nnext {
                dnext = dnext.wrapping_add(1);
            }
            *dfa.offset(b as isize) |= dnext.wrapping_mul(6).wrapping_shl(dcurr.wrapping_mul(6) as u32);
            // Convert ASCII letters to uppercase and record the extra transitions.
            // Note that ASCII letters are guaranteed to be lowercase at this point
            // because that's how the parser normalises them. #FunFact: 'k' and 's'
            // match U+212A and U+017F, respectively, so they won't occur here when
            // using UTF-8 encoding because the parser will emit character classes.
            if b'a' <= b && b <= b'z' {
                b -= (b'a' as i32 - b'A' as i32) as u8;
                *dfa.offset(b as isize) |= dnext.wrapping_mul(6).wrapping_shl(dcurr.wrapping_mul(6) as u32);
            }
            __wrap_iter::<*mut i8>::inc(&raw mut begin);
        }
    }
    // This lets the final state "saturate", which will matter for performance:
    // in the hot loop, we check for a match only at the end of each iteration,
    // so we must keep signalling the match until we get around to checking it.
    for b in 0..256i32 {
        *dfa.offset(b as isize) |= (SHIFT_DFA_FINAL * 6) << (SHIFT_DFA_FINAL * 6);
    }
    dfa
}

impl Prog {
    /// Configures prefix accel using the analysis performed during compilation.
    pub unsafe fn configure_prefix_accel(this: *mut Self, prefix: *const string, prefix_foldcase: bool) {
        (*this).prefix_foldcase = prefix_foldcase;
        (*this).prefix_size = string::size(prefix);
        if (*this).prefix_foldcase {
            // Use prefix_accel_shift_dfa().
            // ... and no more than nine bytes of the prefix. (See above for details.)
            (*this).prefix_size = (*this).prefix_size.min(SHIFT_DFA_FINAL);
            {
                rt::temp!(t, string);
                string::substr(t.p(), prefix, 0, (*this).prefix_size);
                (*this).prefix_dfa = build_shift_dfa(t.live());
            }
        } else if (*this).prefix_size != 1 {
            // Use prefix_accel_front_and_back().
            *(*this).prefix_front() = *string::front(prefix) as i32;
            *(*this).prefix_back() = *string::back(prefix) as i32;
        } else {
            // Use memchr(3).
            *(*this).prefix_front() = *string::front(prefix) as i32;
        }
    }

    /// An implementation of prefix accel that uses prefix_dfa to perform
    /// case-insensitive search.
    pub unsafe fn prefix_accel_shift_dfa(
        this: *mut Self,
        mut data: *const rt::c_void,
        mut size: usize,
    ) -> *const rt::c_void {
        if size < (*this).prefix_size {
            return std::ptr::null::<rt::c_void>();
        }
        let mut curr: usize = 0;
        // At the time of writing, rough benchmarks on a Broadwell machine showed
        // that this unroll factor (i.e. eight) achieves a speedup factor of two.
        if size >= 8 {
            let mut p = data as *const u8;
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
                let next0 = *(*this).prefix_dfa.offset(b0 as isize);
                let next1 = *(*this).prefix_dfa.offset(b1 as isize);
                let next2 = *(*this).prefix_dfa.offset(b2 as isize);
                let next3 = *(*this).prefix_dfa.offset(b3 as isize);
                let next4 = *(*this).prefix_dfa.offset(b4 as isize);
                let next5 = *(*this).prefix_dfa.offset(b5 as isize);
                let next6 = *(*this).prefix_dfa.offset(b6 as isize);
                let next7 = *(*this).prefix_dfa.offset(b7 as isize);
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
                        return p.add(1).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr1) & 63) == 0 {
                        return p.add(2).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr2) & 63) == 0 {
                        return p.add(3).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr3) & 63) == 0 {
                        return p.add(4).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr4) & 63) == 0 {
                        return p.add(5).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr5) & 63) == 0 {
                        return p.add(6).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr6) & 63) == 0 {
                        return p.add(7).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr7) & 63) == 0 {
                        return p.add(8).offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
                    }
                }
                curr = curr7;
                p = p.add(8);
                if p == endp {
                    break;
                }
            }
            data = p as *const rt::c_void;
            size = size & 7;
        }
        let mut p = data as *const u8;
        let endp = p.add(size);
        while p != endp {
            let b = *p;
            p = p.add(1);
            let next = *(*this).prefix_dfa.offset(b as isize);
            curr = next >> (curr & 63);
            if (curr & 63) == SHIFT_DFA_FINAL * 6 {
                return p.offset(((*this).prefix_size as isize).wrapping_neg()) as *const rt::c_void;
            }
        }
        std::ptr::null::<rt::c_void>()
    }
}

/// Finds the least significant non-zero bit in n.
pub unsafe fn find_lsb_set(n: u32) -> i32 { rt::ctz(n) }

impl Prog {
    /// An implementation of prefix accel that looks for prefix_front and
    /// prefix_back to return fewer false positives than memchr(3) alone.
    pub unsafe fn prefix_accel_front_and_back(
        this: *mut Self,
        mut data: *const rt::c_void,
        mut size: usize,
    ) -> *const rt::c_void {
        if size < (*this).prefix_size {
            return std::ptr::null::<rt::c_void>();
        }
        // Don't bother searching the last prefix_size-1 bytes for prefix_front.
        // This also means that probing for prefix_back doesn't go out of bounds.
        size = size.wrapping_sub((*this).prefix_size.wrapping_sub(1));
        // Use AVX2 to look for prefix_front and prefix_back 32 bytes at a time.
        if size >= size_of::<rt::x86::__m256i>() {
            let mut fp = data as *const rt::x86::__m256i;
            let mut bp = (data as *const i8).add((*this).prefix_size).sub(1) as *const rt::x86::__m256i;
            let endfp = fp.add(size / size_of::<rt::x86::__m256i>());
            let f_set1: rt::x86::__m256i = rt::x86::_mm256_set1_epi8(*(*this).prefix_front() as i8);
            let b_set1: rt::x86::__m256i = rt::x86::_mm256_set1_epi8(*(*this).prefix_back() as i8);
            loop {
                {
                    let f_loadu: rt::x86::__m256i = rt::x86::_mm256_loadu_si256(fp);
                    fp = fp.add(1);
                    let b_loadu: rt::x86::__m256i = rt::x86::_mm256_loadu_si256(bp);
                    bp = bp.add(1);
                    let f_cmpeq: rt::x86::__m256i = rt::x86::_mm256_cmpeq_epi8(f_set1, f_loadu);
                    let b_cmpeq: rt::x86::__m256i = rt::x86::_mm256_cmpeq_epi8(b_set1, b_loadu);
                    let fb_testz: i32 = rt::x86::_mm256_testz_si256(f_cmpeq, b_cmpeq);
                    if fb_testz == 0 {
                        // ZF: 1 means zero, 0 means non-zero.
                        let fb_and: rt::x86::__m256i = rt::x86::_mm256_and_si256(f_cmpeq, b_cmpeq);
                        let fb_movemask: i32 = rt::x86::_mm256_movemask_epi8(fb_and);
                        let fb_ctz = find_lsb_set(fb_movemask as u32);
                        return (fp.sub(1) as *const i8).offset(fb_ctz as isize) as *const rt::c_void;
                    }
                }
                if fp == endfp {
                    break;
                }
            }
            data = fp as *const rt::c_void;
            size = size % size_of::<rt::x86::__m256i>();
        }
        let p0 = data as *const i8;
        let mut p = p0;
        loop {
            p = memchr(p as *const rt::c_void, *(*this).prefix_front(), size.wrapping_sub(rt::ptr_diff(p, p0) as usize))
                as *const i8;
            if p.is_null() || *p.add((*this).prefix_size.wrapping_sub(1)) as i32 == *(*this).prefix_back() {
                return p as *const rt::c_void;
            }
            p = p.add(1);
        }
    }
}
