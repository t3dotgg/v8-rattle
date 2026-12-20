// Copyright 2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/compile.cc

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map_usize_i32_dfb1};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_FlatHashMapPolicy_usize_i32;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f,
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, raw_hash_set_FlatHashMapPolicy_usize_i32,
    raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator,
};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    EmptyOp, Prog, Prog_Inst, kEmptyBeginLine, kEmptyBeginText, kEmptyEndLine, kEmptyEndText, kEmptyNonWordBoundary,
    kEmptyWordBoundary, kInstAlt, kInstByteRange, kInstNop,
};
use crate::third_party::re2::src::re2::re2::{RE2, RE2_Anchor};
use crate::third_party::re2::src::re2::regexp::{
    CharClass, Regexp, Regexp_ParseFlags, kRegexpAlternate, kRegexpAnyByte, kRegexpAnyChar, kRegexpBeginLine,
    kRegexpBeginText, kRegexpCapture, kRegexpCharClass, kRegexpConcat, kRegexpEmptyMatch, kRegexpEndLine,
    kRegexpEndText, kRegexpHaveMatch, kRegexpLiteral, kRegexpLiteralString, kRegexpNoMatch, kRegexpNoWordBoundary,
    kRegexpPlus, kRegexpQuest, kRegexpRepeat, kRegexpStar, kRegexpWordBoundary, op_and,
};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use crate::third_party::re2::src::re2::walker::Regexp_Walker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{Runemax, Runeself, UTFmax};

// Compile regular expression to Prog.
//
// Prog and Inst are defined in prog.h.
// This file's external interface is just Regexp::CompileToProg.
// The Compiler class defined in this file is private.

/// List of pointers to Inst* that need to be filled in (patched).
/// Because the Inst* haven't been filled in yet,
/// we can use the Inst* word to hold the list's "next" pointer.
/// It's kind of sleazy, but it works well in practice.
/// See http://swtch.com/~rsc/regexp/regexp1.html for inspiration.
///
/// Because the out and out1 fields in Inst are no longer pointers,
/// we can't use pointers directly here either.  Instead, head refers
/// to inst_[head>>1].out (head&1 == 0) or inst_[head>>1].out1 (head&1 == 1).
/// head == 0 represents the NULL list.  This is okay because instruction #0
/// is always the fail instruction, which never appears on a list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatchList {
    pub head: u32,
    /// for constant-time append
    pub tail: u32,
}

impl PatchList {
    /// Returns patch list containing just p.
    #[inline]
    pub unsafe fn Mk(p: u32) -> Self { Self { head: p, tail: p } }

    /// Patches all the entries on l to have value p.
    /// Caller must not ever use patch list again.
    #[inline]
    pub unsafe fn Patch(inst0: *mut Prog_Inst, mut l: Self, p: u32) {
        while l.head != 0 {
            let ip = inst0.offset((l.head >> 1) as isize);
            if (l.head & 1) != 0 {
                l.head = Prog_Inst::out1(ip) as u32;
                (*ip).out1_ = p;
            } else {
                l.head = Prog_Inst::out(ip) as u32;
                Prog_Inst::set_out(ip, p as i32);
            }
        }
    }

    /// Appends two patch lists and returns result.
    #[inline]
    pub unsafe fn Append(inst0: *mut Prog_Inst, l1: Self, l2: Self) -> Self {
        if l1.head == 0 {
            return l2;
        }
        if l2.head == 0 {
            return l1;
        }
        let ip = inst0.offset((l1.tail >> 1) as isize);
        if (l1.tail & 1) != 0 {
            (*ip).out1_ = l2.head;
        } else {
            Prog_Inst::set_out(ip, l2.head as i32);
        }
        Self { head: l1.head, tail: l2.tail }
    }
}

pub const kNullPatchList: PatchList = PatchList { head: 0, tail: 0 };

/// Compiled program fragment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frag {
    pub begin: u32,
    pub end: PatchList,
    pub nullable: bool,
}

impl Frag {
    #[inline]
    pub unsafe fn re2_op_assign_Frag_ref_af5d4(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).begin = (*p1).begin;
        (*this).end = (*p1).end;
        (*this).nullable = (*p1).nullable;
        this
    }

    #[inline]
    pub unsafe fn re2_op_assign_Frag_ref_9403a(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).begin = (*p1).begin;
        (*this).end = (*p1).end;
        (*this).nullable = (*p1).nullable;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { begin: 0, end: kNullPatchList, nullable: false } }

    #[inline]
    pub unsafe fn new_u32(begin: u32, end: PatchList, nullable: bool) -> Self { Self { begin, end, nullable } }
}

/// Input encodings.
pub type Encoding = u32;
/// UTF-8 (0-10FFFF)
pub const kEncodingUTF8: Encoding = 1;
/// Latin-1 (0-FF)
pub const kEncodingLatin1: Encoding = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compiler {
    pub base: Regexp_Walker<Frag>,
    /// Program being built.
    pub prog_: *mut Prog,
    /// Did we give up compiling?
    pub failed_: bool,
    /// Input encoding
    pub encoding_: Encoding,
    /// Should program run backward over text?
    pub reversed_: bool,
    pub inst_: PODArray<Prog_Inst>,
    /// Number of instructions used.
    pub ninst_: i32,
    /// Maximum number of instructions.
    pub max_ninst_: i32,
    /// Total memory budget.
    pub max_mem_: isize,
    pub rune_cache_: flat_hash_map_usize_i32_dfb1,
    pub rune_range_: Frag,
    /// anchor mode for RE2::Set
    pub anchor_: RE2_Anchor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compiler_vtable {
    pub destroy: unsafe fn(*mut Compiler),
    pub delete: unsafe fn(*mut Compiler),
    pub PreVisit: unsafe fn(*mut Compiler, *mut Regexp, Frag, *mut bool) -> Frag,
    pub PostVisit: unsafe fn(*mut Compiler, *mut Regexp, Frag, Frag, *mut Frag, i32) -> Frag,
    pub Copy_: unsafe fn(*mut Compiler, Frag) -> Frag,
    pub ShortVisit: unsafe fn(*mut Compiler, *mut Regexp, Frag) -> Frag,
}

impl rt::Destroy for Compiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Compiler) { Compiler::dtor(this) }
}

pub static Compiler_VTABLE: rt::Const<(rt::VTable<Compiler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Compiler_vtable {
        destroy: Compiler::dtor,
        delete: |p0| unsafe {
            Compiler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PreVisit: Compiler::PreVisit,
        PostVisit: Compiler::PostVisit,
        Copy_: Compiler::Copy_,
        ShortVisit: Compiler::ShortVisit,
    },
},));

impl Compiler {
    pub unsafe fn ctor(this: *mut Self) {
        Regexp_Walker::<Frag>::re2_ctor_240c1(this as *mut Regexp_Walker<Frag>);
        (*this).base.vptr = &raw const Compiler_VTABLE.0.0.slots as *const rt::Table;
        (*this).inst_ = PODArray::<Prog_Inst>::new();
        (*this).rune_cache_ = flat_hash_map_usize_i32_dfb1::absl_new_62f29();
        (*this).rune_range_ = Frag::new();
        let p_1 = rt::operator_new(size_of::<Prog>()) as *mut Prog;
        Prog::ctor(p_1);
        (*this).prog_ = p_1;
        (*this).failed_ = false;
        (*this).encoding_ = kEncodingUTF8;
        (*this).reversed_ = false;
        (*this).ninst_ = 0;
        (*this).max_ninst_ = 1; // make AllocInst for fail instruction okay
        (*this).max_mem_ = 0;
        let fail = Self::AllocInst(this, 1);
        Prog_Inst::InitFail((*this).inst_.op_index(fail));
        (*this).max_ninst_ = 0; // Caller must change
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Compiler_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).prog_.is_null() {
            Prog::dtor((*this).prog_);
            rt::operator_delete((*this).prog_ as *mut rt::c_void);
        }
        flat_hash_map_usize_i32_dfb1::absl_dtor_7a24f(&raw mut (*this).rune_cache_);
        PODArray::<Prog_Inst>::dtor(&raw mut (*this).inst_);
        Regexp_Walker::<Frag>::re2_dtor_304ca(this as *mut Regexp_Walker<Frag>);
    }

    /// Adds n instructions to the program.
    /// Returns the index of the first one.
    /// Returns -1 if no more instructions are available.
    pub unsafe fn AllocInst(this: *mut Self, n: i32) -> i32 {
        if (*this).failed_ || (*this).ninst_.wrapping_add(n) > (*this).max_ninst_ {
            (*this).failed_ = true;
            return -1;
        }
        if (*this).ninst_.wrapping_add(n) > PODArray::<Prog_Inst>::size(&raw const (*this).inst_) {
            let mut cap = PODArray::<Prog_Inst>::size(&raw const (*this).inst_);
            if cap == 0 {
                cap = 8;
            }
            while (*this).ninst_.wrapping_add(n) > cap {
                cap = cap.wrapping_mul(2);
            }
            let mut inst = PODArray::<Prog_Inst>::new_i32(cap);
            let _inst = rt::guard(&raw mut inst);
            if !(*this).inst_.data().is_null() {
                rt::memmove(
                    inst.data() as *mut rt::c_void,
                    (*this).inst_.data() as *const rt::c_void,
                    ((*this).ninst_ as usize).wrapping_mul(size_of::<Prog_Inst>()),
                );
            }
            rt::memset(
                inst.data().offset((*this).ninst_ as isize) as *mut rt::c_void,
                0i32,
                (cap.wrapping_sub((*this).ninst_) as usize).wrapping_mul(size_of::<Prog_Inst>()),
            );
            PODArray::<Prog_Inst>::op_assign(&raw mut (*this).inst_, &raw mut inst);
        }
        let id = (*this).ninst_;
        (*this).ninst_ = (*this).ninst_.wrapping_add(n);
        id
    }

    // These routines are somewhat hard to visualize in text --
    // see http://swtch.com/~rsc/regexp/regexp1.html for
    // pictures explaining what is going on here.

    /// Returns a fragment that can't match anything.
    /// Returns an unmatchable fragment.
    pub unsafe fn NoMatch(this: *mut Self) -> Frag { Frag::new() }
}

/// Is a an unmatchable fragment?
pub unsafe fn IsNoMatch(a: Frag) -> bool { a.begin == 0 }

impl Compiler {
    /// Given fragments a and b, returns ab; a|b
    /// Given fragments a and b, returns fragment for ab.
    pub unsafe fn Cat(this: *mut Self, a: Frag, b: Frag) -> Frag {
        if IsNoMatch(a) || IsNoMatch(b) {
            return Self::NoMatch(this);
        }
        // Elide no-op.
        let begin = (*this).inst_.op_index(a.begin as i32);
        if Prog_Inst::opcode(begin) == kInstNop && a.end.head == a.begin << 1 && Prog_Inst::out(begin) == 0 {
            // in case refs to a somewhere
            PatchList::Patch((*this).inst_.data(), a.end, b.begin);
            return b;
        }
        // To run backward over string, reverse all concatenations.
        if (*this).reversed_ {
            PatchList::Patch((*this).inst_.data(), b.end, a.begin);
            return Frag::new_u32(b.begin, a.end, b.nullable && a.nullable);
        }
        PatchList::Patch((*this).inst_.data(), a.end, b.begin);
        Frag::new_u32(a.begin, b.end, a.nullable && b.nullable)
    }

    /// Given fragments for a and b, returns fragment for a|b.
    pub unsafe fn Alt(this: *mut Self, a: Frag, b: Frag) -> Frag {
        // Special case for convenience in loops.
        if IsNoMatch(a) {
            return b;
        }
        if IsNoMatch(b) {
            return a;
        }
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        Prog_Inst::InitAlt((*this).inst_.op_index(id), a.begin, b.begin);
        Frag::new_u32(id as u32, PatchList::Append((*this).inst_.data(), a.end, b.end), a.nullable || b.nullable)
    }

    // When capturing submatches in like-Perl mode, a kOpAlt Inst
    // treats out_ as the first choice, out1_ as the second.
    //
    // For *, +, and ?, if out_ causes another repetition,
    // then the operator is greedy.  If out1_ is the repetition
    // (and out_ moves forward), then the operator is non-greedy.

    /// Given fragment a, returns a+ or a+?; a* or a*?; a? or a??
    /// Given a fragment for a, returns a fragment for a+ or a+? (if nongreedy)
    pub unsafe fn Plus(this: *mut Self, a: Frag, nongreedy: bool) -> Frag {
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        let pl: PatchList = if nongreedy {
            Prog_Inst::InitAlt((*this).inst_.op_index(id), 0, a.begin);
            PatchList::Mk((id << 1) as u32)
        } else {
            Prog_Inst::InitAlt((*this).inst_.op_index(id), a.begin, 0);
            PatchList::Mk(((id << 1) | 1) as u32)
        };
        PatchList::Patch((*this).inst_.data(), a.end, id as u32);
        Frag::new_u32(a.begin, pl, a.nullable)
    }

    /// Given a fragment for a, returns a fragment for a* or a*? (if nongreedy)
    pub unsafe fn Star(this: *mut Self, a: Frag, nongreedy: bool) -> Frag {
        // When the subexpression is nullable, one Alt isn't enough to guarantee
        // correct priority ordering within the transitive closure. The simplest
        // solution is to handle it as (a+)? instead, which adds the second Alt.
        if a.nullable {
            return Self::Quest(this, Self::Plus(this, a, nongreedy), nongreedy);
        }
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        let pl: PatchList = if nongreedy {
            Prog_Inst::InitAlt((*this).inst_.op_index(id), 0, a.begin);
            PatchList::Mk((id << 1) as u32)
        } else {
            Prog_Inst::InitAlt((*this).inst_.op_index(id), a.begin, 0);
            PatchList::Mk(((id << 1) | 1) as u32)
        };
        PatchList::Patch((*this).inst_.data(), a.end, id as u32);
        Frag::new_u32(id as u32, pl, true)
    }

    /// Given a fragment for a, returns a fragment for a? or a?? (if nongreedy)
    pub unsafe fn Quest(this: *mut Self, a: Frag, nongreedy: bool) -> Frag {
        if IsNoMatch(a) {
            return Self::Nop(this);
        }
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        let pl: PatchList = if nongreedy {
            Prog_Inst::InitAlt((*this).inst_.op_index(id), 0, a.begin);
            PatchList::Mk((id << 1) as u32)
        } else {
            Prog_Inst::InitAlt((*this).inst_.op_index(id), a.begin, 0);
            PatchList::Mk(((id << 1) | 1) as u32)
        };
        Frag::new_u32(id as u32, PatchList::Append((*this).inst_.data(), pl, a.end), true)
    }

    /// Returns a fragment matching the byte range lo-hi.
    /// Returns a fragment for the byte range lo-hi.
    pub unsafe fn ByteRange(this: *mut Self, lo: i32, hi: i32, foldcase: bool) -> Frag {
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        Prog_Inst::InitByteRange((*this).inst_.op_index(id), lo, hi, foldcase as i32, 0);
        Frag::new_u32(id as u32, PatchList::Mk((id << 1) as u32), false)
    }

    /// Returns a no-op fragment.
    /// Returns a no-op fragment.  Sometimes unavoidable.
    pub unsafe fn Nop(this: *mut Self) -> Frag {
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        Prog_Inst::InitNop((*this).inst_.op_index(id), 0);
        Frag::new_u32(id as u32, PatchList::Mk((id << 1) as u32), true)
    }

    /// Returns a fragment that matches the empty string.
    /// Returns a fragment that signals a match.
    pub unsafe fn Match(this: *mut Self, match_id: i32) -> Frag {
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        Prog_Inst::InitMatch((*this).inst_.op_index(id), match_id);
        Frag::new_u32(id as u32, kNullPatchList, false)
    }

    /// Returns a fragment matching an empty-width special op.
    /// Returns a fragment matching a particular empty-width op (like ^ or $)
    pub unsafe fn EmptyWidth(this: *mut Self, empty: EmptyOp) -> Frag {
        let id = Self::AllocInst(this, 1);
        if id < 0 {
            return Self::NoMatch(this);
        }
        Prog_Inst::InitEmptyWidth((*this).inst_.op_index(id), empty, 0);
        Frag::new_u32(id as u32, PatchList::Mk((id << 1) as u32), true)
    }

    /// Given fragment a, returns (a) capturing as \n.
    /// Given a fragment a, returns a fragment with capturing parens around a.
    pub unsafe fn Capture(this: *mut Self, a: Frag, n: i32) -> Frag {
        if IsNoMatch(a) {
            return Self::NoMatch(this);
        }
        let id = Self::AllocInst(this, 2);
        if id < 0 {
            return Self::NoMatch(this);
        }
        Prog_Inst::InitCapture((*this).inst_.op_index(id), 2i32.wrapping_mul(n), a.begin);
        Prog_Inst::InitCapture((*this).inst_.op_index(id.wrapping_add(1)), 2i32.wrapping_mul(n).wrapping_add(1), 0);
        PatchList::Patch((*this).inst_.data(), a.end, id.wrapping_add(1) as u32);
        Frag::new_u32(id as u32, PatchList::Mk((id.wrapping_add(1) << 1) as u32), a.nullable)
    }
}

/// A Rune is a name for a Unicode code point.
/// Returns maximum rune encoded by UTF-8 sequence of length len.
pub unsafe fn MaxRune(len: i32) -> i32 {
    let b: i32 = if len == 1 {
        7
    } else {
        8i32.wrapping_sub(len.wrapping_add(1)).wrapping_add(6i32.wrapping_mul(len.wrapping_sub(1)))
    }; // number of Rune bits in len-byte UTF-8 sequence (len < UTFmax)
    // maximum Rune for b bits.
    1i32.wrapping_shl(b as u32).wrapping_sub(1)
}

impl Compiler {
    // Rune range compiler.

    // The rune range compiler caches common suffix fragments,
    // which are very common in UTF-8 (e.g., [80-bf]).
    // The fragment suffixes are identified by their start
    // instructions.  NULL denotes the eventual end match.
    // The Frag accumulates in rune_range_.  Caching common
    // suffixes reduces the UTF-8 "." from 32 to 24 instructions,
    // and it reduces the corresponding one-pass NFA from 16 nodes to 8.

    /// Begins a new alternation.
    pub unsafe fn BeginRange(this: *mut Self) {
        raw_hash_set_FlatHashMapPolicy_usize_i32::container_internal_clear_b8cdc(
            &raw mut (*this).rune_cache_.base.base,
        );
        (*this).rune_range_.begin = 0;
        (*this).rune_range_.end = kNullPatchList;
    }

    /// New suffix that matches the byte range lo-hi, then goes to next.
    pub unsafe fn UncachedRuneByteSuffix(this: *mut Self, lo: u8, hi: u8, foldcase: bool, next: i32) -> i32 {
        let f = Self::ByteRange(this, lo as i32, hi as i32, foldcase);
        if next != 0 {
            PatchList::Patch((*this).inst_.data(), f.end, next as u32);
        } else {
            (*this).rune_range_.end = PatchList::Append((*this).inst_.data(), (*this).rune_range_.end, f.end);
        }
        f.begin as i32
    }
}

pub unsafe fn MakeRuneCacheKey(lo: u8, hi: u8, foldcase: bool, next: i32) -> usize {
    ((next as usize) << 17) | ((lo as usize) << 9) | ((hi as usize) << 1) | foldcase as usize
}

impl Compiler {
    pub unsafe fn CachedRuneByteSuffix(this: *mut Self, lo: u8, hi: u8, foldcase: bool, next: i32) -> i32 {
        let key = MakeRuneCacheKey(lo, hi, foldcase, next);
        let it = raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator::new(
            raw_hash_set_FlatHashMapPolicy_usize_i32::find_usize_ref(
                &raw mut (*this).rune_cache_.base.base,
                &raw const key,
            ),
        );
        if container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
            FlatHashMapPolicy<usize, i32>,
            map_slot_type<usize, i32>,
        >(
            &raw const it,
            &raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator::new(
                raw_hash_set_FlatHashMapPolicy_usize_i32::end::<map_slot_type<usize, i32>>(
                    &raw mut (*this).rune_cache_.base.base,
                ),
            ),
        ) {
            return (*raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator::op_arrow(&raw const it)).second;
        }
        let id = Self::UncachedRuneByteSuffix(this, lo, hi, foldcase, next);
        *raw_hash_map_FlatHashMapPolicy_usize_i32::op_index_usize_4f4c(
            &raw mut (*this).rune_cache_.base,
            &raw const key,
        ) = id;
        id
    }

    /// Returns true iff the suffix is cached.
    pub unsafe fn IsCachedRuneByteSuffix(this: *mut Self, id: i32) -> bool {
        let lo = *(*(*this).inst_.op_index(id)).lo_();
        let hi = *(*(*this).inst_.op_index(id)).hi_();
        let foldcase = Prog_Inst::foldcase((*this).inst_.op_index(id)) != 0;
        let next = Prog_Inst::out((*this).inst_.op_index(id));
        let key = MakeRuneCacheKey(lo, hi, foldcase, next);
        container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<usize, i32>,
            map_slot_type<usize, i32>,
        >(
            &raw_hash_set_FlatHashMapPolicy_usize_i32::find_usize_ref(
                &raw mut (*this).rune_cache_.base.base,
                &raw const key,
            ),
            &raw_hash_set_FlatHashMapPolicy_usize_i32::end::<map_slot_type<usize, i32>>(
                &raw mut (*this).rune_cache_.base.base,
            ),
        )
    }

    /// Adds a suffix to alternation.
    pub unsafe fn AddSuffix(this: *mut Self, id: i32) {
        if (*this).failed_ {
            return;
        }
        if (*this).rune_range_.begin == 0 {
            (*this).rune_range_.begin = id as u32;
            return;
        }
        if (*this).encoding_ == kEncodingUTF8 {
            // Build a trie in order to reduce fanout.
            (*this).rune_range_.begin = Self::AddSuffixRecursive(this, (*this).rune_range_.begin as i32, id) as u32;
            return;
        }
        let alt = Self::AllocInst(this, 1);
        if alt < 0 {
            (*this).rune_range_.begin = 0;
            return;
        }
        Prog_Inst::InitAlt((*this).inst_.op_index(alt), (*this).rune_range_.begin, id as u32);
        (*this).rune_range_.begin = alt as u32;
    }

    /// Adds a suffix to the trie starting from the given root node.
    /// Returns zero iff allocating an instruction fails. Otherwise, returns
    /// the current root node, which might be different from what was given.
    pub unsafe fn AddSuffixRecursive(this: *mut Self, mut root: i32, id: i32) -> i32 {
        let f = Self::FindByteRange(this, root, id);
        if IsNoMatch(f) {
            let alt = Self::AllocInst(this, 1);
            if alt < 0 {
                return 0;
            }
            Prog_Inst::InitAlt((*this).inst_.op_index(alt), root as u32, id as u32);
            return alt;
        }
        let mut br: i32 = if f.end.head == 0 {
            root
        } else if (f.end.head & 1) != 0 {
            Prog_Inst::out1((*this).inst_.op_index(f.begin as i32))
        } else {
            Prog_Inst::out((*this).inst_.op_index(f.begin as i32))
        };
        if Self::IsCachedRuneByteSuffix(this, br) {
            // We can't fiddle with cached suffixes, so make a clone of the head.
            let byterange = Self::AllocInst(this, 1);
            if byterange < 0 {
                return 0;
            }
            Prog_Inst::InitByteRange(
                (*this).inst_.op_index(byterange),
                Prog_Inst::lo((*this).inst_.op_index(br)),
                Prog_Inst::hi((*this).inst_.op_index(br)),
                Prog_Inst::foldcase((*this).inst_.op_index(br)),
                Prog_Inst::out((*this).inst_.op_index(br)) as u32,
            );
            // Ensure that the parent points to the clone, not to the original.
            // Note that this could leave the head unreachable except via the cache.
            br = byterange;
            if f.end.head == 0 {
                root = br;
            } else if (f.end.head & 1) != 0 {
                (*(*this).inst_.op_index(f.begin as i32)).out1_ = br as u32;
            } else {
                Prog_Inst::set_out((*this).inst_.op_index(f.begin as i32), br);
            }
        }
        let mut out = Prog_Inst::out((*this).inst_.op_index(id));
        if !Self::IsCachedRuneByteSuffix(this, id) {
            // The head should be the instruction most recently allocated, so free it
            // instead of leaving it unreachable.
            (*(*this).inst_.op_index(id)).out_opcode_ = 0;
            (*(*this).inst_.op_index(id)).out1_ = 0;
            (*this).ninst_ = (*this).ninst_.wrapping_sub(1);
        }
        out = Self::AddSuffixRecursive(this, Prog_Inst::out((*this).inst_.op_index(br)), out);
        if out == 0 {
            return 0;
        }
        Prog_Inst::set_out((*this).inst_.op_index(br), out);
        root
    }

    /// Compares two ByteRanges and returns true iff they are equal.
    pub unsafe fn ByteRangeEqual(this: *mut Self, id1: i32, id2: i32) -> bool {
        Prog_Inst::lo((*this).inst_.op_index(id1)) == Prog_Inst::lo((*this).inst_.op_index(id2))
            && Prog_Inst::hi((*this).inst_.op_index(id1)) == Prog_Inst::hi((*this).inst_.op_index(id2))
            && Prog_Inst::foldcase((*this).inst_.op_index(id1)) == Prog_Inst::foldcase((*this).inst_.op_index(id2))
    }

    /// Finds the trie node for the given suffix. Returns a Frag in order to
    /// distinguish between pointing at the root node directly (end.head == 0)
    /// and pointing at an Alt's out1 or out (end.head&1 == 1 or 0, respectively).
    pub unsafe fn FindByteRange(this: *mut Self, mut root: i32, id: i32) -> Frag {
        if Prog_Inst::opcode((*this).inst_.op_index(root)) == kInstByteRange {
            if Self::ByteRangeEqual(this, root, id) {
                return Frag::new_u32(root as u32, kNullPatchList, false);
            } else {
                return Self::NoMatch(this);
            }
        }
        while Prog_Inst::opcode((*this).inst_.op_index(root)) == kInstAlt {
            let out1 = Prog_Inst::out1((*this).inst_.op_index(root));
            if Self::ByteRangeEqual(this, out1, id) {
                return Frag::new_u32(root as u32, PatchList::Mk(((root << 1) | 1) as u32), false);
            }
            // CharClass is a sorted list of ranges, so if out1 of the root Alt wasn't
            // what we're looking for, then we can stop immediately. Unfortunately, we
            // can't short-circuit the search in reverse mode.
            if !(*this).reversed_ {
                return Self::NoMatch(this);
            }
            let out = Prog_Inst::out((*this).inst_.op_index(root));
            if Prog_Inst::opcode((*this).inst_.op_index(out)) == kInstAlt {
                root = out;
            } else if Self::ByteRangeEqual(this, out, id) {
                return Frag::new_u32(root as u32, PatchList::Mk((root << 1) as u32), false);
            } else {
                return Self::NoMatch(this);
            }
        }
        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                619,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<20>(
                LogMessage::InternalStream(t_1.live()),
                c"should never happen".as_ptr() as *const [i8; 20],
            ));
        }
        Self::NoMatch(this)
    }

    /// Returns the alternation of all the added suffixes.
    pub unsafe fn EndRange(this: *mut Self) -> Frag { (*this).rune_range_ }

    // Converts rune range lo-hi into a fragment that recognizes
    // the bytes that would make up those runes in the current
    // encoding (Latin 1 or UTF-8).
    // This lets the machine work byte-by-byte even when
    // using multibyte encodings.

    /// Adds a fragment matching the rune range lo-hi.
    pub unsafe fn AddRuneRange(this: *mut Self, lo: i32, hi: i32, foldcase: bool) {
        match (*this).encoding_ {
            kEncodingLatin1 => {
                Self::AddRuneRangeLatin1(this, lo, hi, foldcase);
            }
            _ => {
                Self::AddRuneRangeUTF8(this, lo, hi, foldcase);
            }
        }
    }

    pub unsafe fn AddRuneRangeLatin1(this: *mut Self, lo: i32, mut hi: i32, foldcase: bool) {
        // Latin-1 is easy: runes *are* bytes.
        if lo > hi || lo > 0xFF {
            return;
        }
        if hi > 0xFF {
            hi = 0xFF;
        }
        Self::AddSuffix(this, Self::UncachedRuneByteSuffix(this, lo as u8, hi as u8, foldcase, 0));
    }

    pub unsafe fn Add_80_10ffff(this: *mut Self) {
        // The 80-10FFFF (Runeself-Runemax) rune range occurs frequently enough
        // (for example, for /./ and /[^a-z]/) that it is worth simplifying: by
        // permitting overlong encodings in E0 and F0 sequences and code points
        // over 10FFFF in F4 sequences, the size of the bytecode and the number
        // of equivalence classes are reduced significantly.
        let mut id: i32;
        if (*this).reversed_ {
            // Prefix factoring matters, but we don't have to handle it here
            // because the rune range trie logic takes care of that already.
            id = Self::UncachedRuneByteSuffix(this, 0xC2, 0xDF, false, 0);
            id = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, id);
            Self::AddSuffix(this, id);
            id = Self::UncachedRuneByteSuffix(this, 0xE0, 0xEF, false, 0);
            id = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, id);
            id = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, id);
            Self::AddSuffix(this, id);
            id = Self::UncachedRuneByteSuffix(this, 0xF0, 0xF4, false, 0);
            id = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, id);
            id = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, id);
            id = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, id);
            Self::AddSuffix(this, id);
        } else {
            // Suffix factoring matters - and we do have to handle it here.
            let cont1 = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, 0);
            id = Self::UncachedRuneByteSuffix(this, 0xC2, 0xDF, false, cont1);
            Self::AddSuffix(this, id);
            let cont2 = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, cont1);
            id = Self::UncachedRuneByteSuffix(this, 0xE0, 0xEF, false, cont2);
            Self::AddSuffix(this, id);
            let cont3 = Self::UncachedRuneByteSuffix(this, 0x80, 0xBF, false, cont2);
            id = Self::UncachedRuneByteSuffix(this, 0xF0, 0xF4, false, cont3);
            Self::AddSuffix(this, id);
        }
    }

    pub unsafe fn AddRuneRangeUTF8(this: *mut Self, lo: i32, hi: i32, foldcase: bool) {
        if lo > hi {
            return;
        }
        // Pick off 80-10FFFF as a common special case.
        if lo == 0x80 && hi == 0x10ffff {
            Self::Add_80_10ffff(this);
            return;
        }
        // Split range into same-length sized ranges.
        for i in 1..UTFmax as i32 {
            let max = MaxRune(i);
            if lo <= max && max < hi {
                Self::AddRuneRangeUTF8(this, lo, max, foldcase);
                Self::AddRuneRangeUTF8(this, max.wrapping_add(1), hi, foldcase);
                return;
            }
        }
        // ASCII range is always a special case.
        if hi < Runeself as i32 {
            Self::AddSuffix(this, Self::UncachedRuneByteSuffix(this, lo as u8, hi as u8, foldcase, 0));
            return;
        }
        // Split range into sections that agree on leading bytes.
        for i in 1..UTFmax as i32 {
            let m = 1i32.wrapping_shl(6i32.wrapping_mul(i) as u32).wrapping_sub(1) as u32; // last i bytes of a UTF-8 sequence
            if (lo as u32 & !m) != (hi as u32 & !m) {
                if (lo as u32 & m) != 0 {
                    Self::AddRuneRangeUTF8(this, lo, lo | m as i32, foldcase);
                    Self::AddRuneRangeUTF8(this, (lo | m as i32).wrapping_add(1), hi, foldcase);
                    return;
                }
                if (hi as u32 & m) != m {
                    Self::AddRuneRangeUTF8(this, lo, (hi & !(m as i32)).wrapping_sub(1), foldcase);
                    Self::AddRuneRangeUTF8(this, hi & !(m as i32), hi, foldcase);
                    return;
                }
            }
        }
        // Finally.  Generate byte matching equivalent for lo-hi.
        let mut ulo = rt::room!([u8; UTFmax as usize]);
        let mut uhi = rt::room!([u8; UTFmax as usize]);
        let n = runetochar(&raw mut ulo as *mut i8, &raw const lo);
        runetochar(&raw mut uhi as *mut i8, &raw const hi);
        // The logic below encodes this thinking:
        //
        // 1. When we have built the whole suffix, we know that it cannot
        // possibly be a suffix of anything longer: in forward mode, nothing
        // else can occur before the leading byte; in reverse mode, nothing
        // else can occur after the last continuation byte or else the leading
        // byte would have to change. Thus, there is no benefit to caching
        // the first byte of the suffix whereas there is a cost involved in
        // cloning it if it begins a common prefix, which is fairly likely.
        //
        // 2. Conversely, the last byte of the suffix cannot possibly be a
        // prefix of anything because next == 0, so we will never want to
        // clone it, but it is fairly likely to be a common suffix. Perhaps
        // more so in reverse mode than in forward mode because the former is
        // "converging" towards lower entropy, but caching is still worthwhile
        // for the latter in cases such as 80-BF.
        //
        // 3. Handling the bytes between the first and the last is less
        // straightforward and, again, the approach depends on whether we are
        // "converging" towards lower entropy: in forward mode, a single byte
        // is unlikely to be part of a common suffix whereas a byte range
        // is more likely so; in reverse mode, a byte range is unlikely to
        // be part of a common suffix whereas a single byte is more likely
        // so. The same benefit versus cost argument applies here.
        let mut id: i32 = 0;
        if (*this).reversed_ {
            for i in 0..n {
                // In reverse UTF-8 mode: cache the leading byte; don't cache the last
                // continuation byte; cache anything else iff it's a single byte (XX-XX).
                if i == 0
                    || (*(&raw mut ulo as *mut u8).offset(i as isize) == *(&raw mut uhi as *mut u8).offset(i as isize)
                        && i != n.wrapping_sub(1))
                {
                    id = Self::CachedRuneByteSuffix(
                        this,
                        *(&raw mut ulo as *mut u8).offset(i as isize),
                        *(&raw mut uhi as *mut u8).offset(i as isize),
                        false,
                        id,
                    );
                } else {
                    id = Self::UncachedRuneByteSuffix(
                        this,
                        *(&raw mut ulo as *mut u8).offset(i as isize),
                        *(&raw mut uhi as *mut u8).offset(i as isize),
                        false,
                        id,
                    );
                }
            }
        } else {
            let mut i = n.wrapping_sub(1);
            while i >= 0 {
                // In forward UTF-8 mode: don't cache the leading byte; cache the last
                // continuation byte; cache anything else iff it's a byte range (XX-YY).
                if i == n.wrapping_sub(1)
                    || (*(&raw mut ulo as *mut u8).offset(i as isize) < *(&raw mut uhi as *mut u8).offset(i as isize)
                        && i != 0)
                {
                    id = Self::CachedRuneByteSuffix(
                        this,
                        *(&raw mut ulo as *mut u8).offset(i as isize),
                        *(&raw mut uhi as *mut u8).offset(i as isize),
                        false,
                        id,
                    );
                } else {
                    id = Self::UncachedRuneByteSuffix(
                        this,
                        *(&raw mut ulo as *mut u8).offset(i as isize),
                        *(&raw mut uhi as *mut u8).offset(i as isize),
                        false,
                        id,
                    );
                }
                i = i.wrapping_sub(1);
            }
        }
        Self::AddSuffix(this, id);
    }

    /// Should not be called.
    pub unsafe fn Copy_(this: *mut Self, arg: Frag) -> Frag {
        // We're using WalkExponential; there should be no copying.
        (*this).failed_ = true;
        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                797,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<23>(
                LogMessage::InternalStream(t_1.live()),
                c"Compiler::Copy called!".as_ptr() as *const [i8; 23],
            ));
        }
        Self::NoMatch(this)
    }

    /// Visits a node quickly; called once WalkExponential has
    /// decided to cut this walk short.
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, p2: Frag) -> Frag {
        (*this).failed_ = true;
        Self::NoMatch(this)
    }

    /// Interface for Regexp::Walker, which helps traverse the Regexp.
    /// The walk is purely post-recursive: given the machines for the
    /// children, PostVisit combines them to create the machine for
    /// the current node.  The child_args are Frags.
    /// The Compiler traverses the Regexp parse tree, visiting
    /// each node in depth-first order.  It invokes PreVisit before
    /// visiting the node's children and PostVisit after visiting
    /// the children.
    /// Called before traversing a node's children during the walk.
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, p2: Frag, stop: *mut bool) -> Frag {
        // Cut off walk if we've already failed.
        if (*this).failed_ {
            *stop = true;
        }
        // not used by caller
        Frag::new()
    }

    /// Single rune.
    pub unsafe fn Literal(this: *mut Self, r: i32, foldcase: bool) -> Frag {
        match (*this).encoding_ {
            kEncodingLatin1 => Self::ByteRange(this, r, r, foldcase),
            kEncodingUTF8 => {
                // Make common case fast.
                if r < Runeself as i32 {
                    return Self::ByteRange(this, r, r, foldcase);
                }
                let mut buf = rt::room!([u8; UTFmax as usize]);
                let n = runetochar(&raw mut buf as *mut i8, &raw const r);
                let mut f = Self::ByteRange(this, buf[0] as i32, buf[0] as i32, false);
                for i in 1..n {
                    f = Self::Cat(
                        this,
                        f,
                        Self::ByteRange(
                            this,
                            *(&raw mut buf as *mut u8).offset(i as isize) as i32,
                            *(&raw mut buf as *mut u8).offset(i as isize) as i32,
                            false,
                        ),
                    );
                }
                f
            }
            _ => Frag::new(),
        }
    }

    /// Called after traversing the node's children during the walk.
    /// Given their frags, build and return the frag for this re.
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        p2: Frag,
        p3: Frag,
        child_frags: *mut Frag,
        nchild_frags: i32,
    ) -> Frag {
        // If a child failed, don't bother going forward, especially
        // since the child_frags might contain Frags with NULLs in them.
        if (*this).failed_ {
            return Self::NoMatch(this);
        }
        // Given the child fragments, return the fragment for this node.
        match Regexp::op(re) {
            kRegexpRepeat => {
                // Should not see; code at bottom of function will print error
            }
            kRegexpNoMatch => return Self::NoMatch(this),
            kRegexpEmptyMatch => return Self::Nop(this),
            kRegexpHaveMatch => {
                let mut f = Self::Match(this, Regexp::match_id(re));
                if (*this).anchor_ == RE2::ANCHOR_BOTH {
                    // Append \z or else the subexpression will effectively be unanchored.
                    // Complemented by the UNANCHORED case in CompileSet().
                    f = Self::Cat(this, Self::EmptyWidth(this, kEmptyEndText), f);
                }
                return f;
            }
            kRegexpConcat => {
                let mut f = *child_frags.add(0);
                for i in 1..nchild_frags {
                    f = Self::Cat(this, f, *child_frags.offset(i as isize));
                }
                return f;
            }
            kRegexpAlternate => {
                let mut f = *child_frags.add(0);
                for i in 1..nchild_frags {
                    f = Self::Alt(this, f, *child_frags.offset(i as isize));
                }
                return f;
            }
            kRegexpStar => {
                return Self::Star(this, *child_frags.add(0), op_and(Regexp::parse_flags(re), Regexp::NonGreedy) != 0);
            }
            kRegexpPlus => {
                return Self::Plus(this, *child_frags.add(0), op_and(Regexp::parse_flags(re), Regexp::NonGreedy) != 0);
            }
            kRegexpQuest => {
                return Self::Quest(this, *child_frags.add(0), op_and(Regexp::parse_flags(re), Regexp::NonGreedy) != 0);
            }
            kRegexpLiteral => {
                return Self::Literal(this, Regexp::rune(re), op_and(Regexp::parse_flags(re), Regexp::FoldCase) != 0);
            }
            kRegexpLiteralString => {
                // Concatenation of literals.
                if Regexp::nrunes(re) == 0 {
                    return Self::Nop(this);
                }
                let mut f = Frag::new();
                let mut i: i32 = 0;
                while i < Regexp::nrunes(re) {
                    let f1 = Self::Literal(
                        this,
                        *Regexp::runes(re).offset(i as isize),
                        op_and(Regexp::parse_flags(re), Regexp::FoldCase) != 0,
                    );
                    if i == 0 {
                        f = f1;
                    } else {
                        f = Self::Cat(this, f, f1);
                    }
                    i = i.wrapping_add(1);
                }
                return f;
            }
            kRegexpAnyChar => {
                Self::BeginRange(this);
                Self::AddRuneRange(this, 0, Runemax as i32, false);
                return Self::EndRange(this);
            }
            kRegexpAnyByte => return Self::ByteRange(this, 0, 0xFF, false),
            kRegexpCharClass => {
                let cc = Regexp::cc(re);
                if CharClass::empty(cc) {
                    // This can't happen.
                    (*this).failed_ = true;
                    {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                            924,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                            LogMessage::InternalStream(t_1.live()),
                            c"No ranges in char class".as_ptr() as *const [i8; 24],
                        ));
                    }
                    return Self::NoMatch(this);
                }
                // ASCII case-folding optimization: if the char class
                // behaves the same on A-Z as it does on a-z,
                // discard any ranges wholly contained in A-Z
                // and mark the other ranges as foldascii.
                // This reduces the size of a program for
                // (?i)abc from 3 insts per letter to 1 per letter.
                let foldascii = CharClass::FoldsASCII(cc);
                // Character class is just a big OR of the different
                // character ranges in the class.
                Self::BeginRange(this);
                let mut i = CharClass::begin(cc);
                while i != CharClass::end(cc) {
                    'next: {
                        // ASCII case-folding optimization (see above).
                        if foldascii && b'A' as i32 <= (*i).lo && (*i).hi <= b'Z' as i32 {
                            break 'next;
                        }
                        // If this range contains all of A-Za-z or none of it,
                        // the fold flag is unnecessary; don't bother.
                        let mut fold = foldascii;
                        if ((*i).lo <= b'A' as i32 && b'z' as i32 <= (*i).hi)
                            || (*i).hi < b'A' as i32
                            || (b'z' as i32) < (*i).lo
                            || ((b'Z' as i32) < (*i).lo && (*i).hi < b'a' as i32)
                        {
                            fold = false;
                        }
                        Self::AddRuneRange(this, (*i).lo, (*i).hi, fold);
                    }
                    i = i.add(1);
                }
                return Self::EndRange(this);
            }
            kRegexpCapture => {
                // If this is a non-capturing parenthesis -- (?:foo) --
                // just use the inner expression.
                if Regexp::cap(re) < 0 {
                    return *child_frags.add(0);
                }
                return Self::Capture(this, *child_frags.add(0), Regexp::cap(re));
            }
            kRegexpBeginLine => {
                return Self::EmptyWidth(this, if (*this).reversed_ { kEmptyEndLine } else { kEmptyBeginLine });
            }
            kRegexpEndLine => {
                return Self::EmptyWidth(this, if (*this).reversed_ { kEmptyBeginLine } else { kEmptyEndLine });
            }
            kRegexpBeginText => {
                return Self::EmptyWidth(this, if (*this).reversed_ { kEmptyEndText } else { kEmptyBeginText });
            }
            kRegexpEndText => {
                return Self::EmptyWidth(this, if (*this).reversed_ { kEmptyBeginText } else { kEmptyEndText });
            }
            kRegexpWordBoundary => return Self::EmptyWidth(this, kEmptyWordBoundary),
            kRegexpNoWordBoundary => return Self::EmptyWidth(this, kEmptyNonWordBoundary),
            _ => {}
        }
        (*this).failed_ = true;
        {
            rt::temp!(t_2, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_2.p(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                982,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                LogMessage::op_shl_i8_array_ref::<27>(
                    LogMessage::InternalStream(t_2.live()),
                    c"Missing case in Compiler: ".as_ptr() as *const [i8; 27],
                ),
                &Regexp::op(re),
            ));
        }
        Self::NoMatch(this)
    }
}

/// Is this regexp required to start at the beginning of the text?
/// Only approximate; can return false for complicated regexps like (\Aa|\Ab),
/// but handles (\A(a|b)).  Could use the Walker to write a more exact one.
pub unsafe fn IsAnchorStart(pre: *mut *mut Regexp, depth: i32) -> bool {
    let re = *pre;
    let mut sub = std::ptr::null_mut::<Regexp>();
    // The depth limit makes sure that we don't overflow
    // the stack on a deeply nested regexp.  As the comment
    // above says, IsAnchorStart is conservative, so returning
    // a false negative is okay.  The exact limit is somewhat arbitrary.
    if re.is_null() || depth >= 4 {
        return false;
    }
    match Regexp::op(re) {
        kRegexpConcat => {
            if Regexp::nsub(re) > 0 {
                sub = Regexp::Incref(*Regexp::sub(re).add(0));
                if IsAnchorStart(&raw mut sub, depth.wrapping_add(1)) {
                    let mut subcopy = PODArray::<*mut Regexp>::new_i32(Regexp::nsub(re));
                    let _subcopy = rt::guard(&raw mut subcopy);
                    *subcopy.op_index(0) = sub; // already have reference
                    let mut i: i32 = 1;
                    while i < Regexp::nsub(re) {
                        *subcopy.op_index(i) = Regexp::Incref(*Regexp::sub(re).offset(i as isize));
                        i = i.wrapping_add(1);
                    }
                    *pre = Regexp::Concat(subcopy.data(), Regexp::nsub(re), Regexp::parse_flags(re));
                    Regexp::Decref(re);
                    return true;
                }
                Regexp::Decref(sub);
            }
        }
        kRegexpCapture => {
            sub = Regexp::Incref(*Regexp::sub(re).add(0));
            if IsAnchorStart(&raw mut sub, depth.wrapping_add(1)) {
                *pre = Regexp::Capture(sub, Regexp::parse_flags(re), Regexp::cap(re));
                Regexp::Decref(re);
                return true;
            }
            Regexp::Decref(sub);
        }
        kRegexpBeginText => {
            *pre = Regexp::LiteralString(std::ptr::null_mut::<i32>(), 0, Regexp::parse_flags(re));
            Regexp::Decref(re);
            return true;
        }
        _ => {}
    }
    false
}

/// Is this regexp required to start at the end of the text?
/// Only approximate; can return false for complicated regexps like (a\z|b\z),
/// but handles ((a|b)\z).  Could use the Walker to write a more exact one.
pub unsafe fn IsAnchorEnd(pre: *mut *mut Regexp, depth: i32) -> bool {
    let re = *pre;
    let mut sub = std::ptr::null_mut::<Regexp>();
    // The depth limit makes sure that we don't overflow
    // the stack on a deeply nested regexp.  As the comment
    // above says, IsAnchorEnd is conservative, so returning
    // a false negative is okay.  The exact limit is somewhat arbitrary.
    if re.is_null() || depth >= 4 {
        return false;
    }
    match Regexp::op(re) {
        kRegexpConcat => {
            if Regexp::nsub(re) > 0 {
                sub = Regexp::Incref(*Regexp::sub(re).offset(Regexp::nsub(re).wrapping_sub(1) as isize));
                if IsAnchorEnd(&raw mut sub, depth.wrapping_add(1)) {
                    let mut subcopy = PODArray::<*mut Regexp>::new_i32(Regexp::nsub(re));
                    let _subcopy = rt::guard(&raw mut subcopy);
                    *subcopy.op_index(Regexp::nsub(re).wrapping_sub(1)) = sub; // already have reference
                    let mut i: i32 = 0;
                    while i < Regexp::nsub(re).wrapping_sub(1) {
                        *subcopy.op_index(i) = Regexp::Incref(*Regexp::sub(re).offset(i as isize));
                        i = i.wrapping_add(1);
                    }
                    *pre = Regexp::Concat(subcopy.data(), Regexp::nsub(re), Regexp::parse_flags(re));
                    Regexp::Decref(re);
                    return true;
                }
                Regexp::Decref(sub);
            }
        }
        kRegexpCapture => {
            sub = Regexp::Incref(*Regexp::sub(re).add(0));
            if IsAnchorEnd(&raw mut sub, depth.wrapping_add(1)) {
                *pre = Regexp::Capture(sub, Regexp::parse_flags(re), Regexp::cap(re));
                Regexp::Decref(re);
                return true;
            }
            Regexp::Decref(sub);
        }
        kRegexpEndText => {
            *pre = Regexp::LiteralString(std::ptr::null_mut::<i32>(), 0, Regexp::parse_flags(re));
            Regexp::Decref(re);
            return true;
        }
        _ => {}
    }
    false
}

impl Compiler {
    pub unsafe fn Setup(this: *mut Self, flags: Regexp_ParseFlags, max_mem: isize, anchor: RE2_Anchor) {
        if op_and(flags, Regexp::Latin1) != 0 {
            (*this).encoding_ = kEncodingLatin1;
        }
        (*this).max_mem_ = max_mem;
        if max_mem <= 0 {
            (*this).max_ninst_ = 100000; // more than enough
        } else if max_mem as usize <= size_of::<Prog>() {
            // No room for anything.
            (*this).max_ninst_ = 0;
        } else {
            let mut m = ((max_mem as usize).wrapping_sub(size_of::<Prog>()) / size_of::<Prog_Inst>()) as isize;
            // Limit instruction count so that inst->id() fits nicely in an int.
            // SparseArray also assumes that the indices (inst->id()) are ints.
            // The call to WalkExponential uses 2*max_ninst_ below,
            // and other places in the code use 2 or 3 * prog->size().
            // Limiting to 2^24 should avoid overflow in those places.
            // (The point of allowing more than 32 bits of memory is to
            // have plenty of room for the DFA states, not to use it up
            // on the program.)
            if m >= (1i32 << 24) as isize {
                m = (1i32 << 24) as isize;
            }
            // Inst imposes its own limit (currently bigger than 2^24 but be safe).
            if m > Prog_Inst::kMaxInst as isize {
                m = Prog_Inst::kMaxInst as isize;
            }
            (*this).max_ninst_ = m as i32;
        }
        (*this).anchor_ = anchor;
    }

    /// Compiles Regexp to a new Prog.
    /// Caller is responsible for deleting Prog when finished with it.
    /// If reversed is true, compiles for walking over the input
    /// string backward (reverses all concatenations).
    /// Compiles re, returning program.
    /// Caller is responsible for deleting prog_.
    /// If reversed is true, compiles a program that expects
    /// to run over the input string backward (reverses all concatenations).
    /// The reversed flag is also recorded in the returned program.
    pub unsafe fn Compile(re: *mut Regexp, reversed: bool, max_mem: isize) -> *mut Prog {
        rt::local!(c, Self);
        Self::ctor(c);
        let _c = rt::guard(c);
        // unused
        Self::Setup(c, Regexp::parse_flags(re), max_mem, RE2::UNANCHORED);
        (*c).reversed_ = reversed;
        // Simplify to remove things like counted repetitions
        // and character classes like \d.
        let mut sre = Regexp::Simplify(re);
        if sre.is_null() {
            return std::ptr::null_mut::<Prog>();
        }
        // Record whether prog is anchored, removing the anchors.
        // (They get in the way of other optimizations.)
        let is_anchor_start = IsAnchorStart(&raw mut sre, 0);
        let is_anchor_end = IsAnchorEnd(&raw mut sre, 0);
        // Generate fragment for entire regexp.
        let mut all = Regexp_Walker::<Frag>::WalkExponential_Frag(
            c as *mut Regexp_Walker<Frag>,
            sre,
            Frag::new(),
            2i32.wrapping_mul((*c).max_ninst_),
        );
        Regexp::Decref(sre);
        if (*c).failed_ {
            return std::ptr::null_mut::<Prog>();
        }
        // Success!  Finish by putting Match node at end, and record start.
        // Turn off c.reversed_ (if it is set) to force the remaining concatenations
        // to behave normally.
        (*c).reversed_ = false;
        all = Self::Cat(c, all, Self::Match(c, 0));
        Prog::set_reversed((*c).prog_, reversed);
        if Prog::reversed((*c).prog_) {
            Prog::set_anchor_start((*c).prog_, is_anchor_end);
            Prog::set_anchor_end((*c).prog_, is_anchor_start);
        } else {
            Prog::set_anchor_start((*c).prog_, is_anchor_start);
            Prog::set_anchor_end((*c).prog_, is_anchor_end);
        }
        Prog::set_start((*c).prog_, all.begin as i32);
        if !Prog::anchor_start((*c).prog_) {
            // Also create unanchored version, which starts with a .*? loop.
            all = Self::Cat(c, Self::DotStar(c), all);
        }
        Prog::set_start_unanchored((*c).prog_, all.begin as i32);
        // Hand ownership of prog_ to caller.
        Self::Finish(c, re)
    }

    pub unsafe fn Finish(this: *mut Self, re: *mut Regexp) -> *mut Prog {
        if (*this).failed_ {
            return std::ptr::null_mut::<Prog>();
        }
        if Prog::start((*this).prog_) == 0 && Prog::start_unanchored((*this).prog_) == 0 {
            // No possible matches; keep Fail instruction only.
            (*this).ninst_ = 1;
        }
        // Hand off the array to Prog.
        PODArray::<Prog_Inst>::op_assign(&raw mut (*(*this).prog_).inst_, &raw mut (*this).inst_);
        (*(*this).prog_).size_ = (*this).ninst_;
        Prog::Optimize((*this).prog_);
        Prog::Flatten((*this).prog_);
        Prog::ComputeByteMap((*this).prog_);
        if !Prog::reversed((*this).prog_) {
            rt::local!(prefix, basic_string<i8>);
            <basic_string<i8>>::ctor(prefix);
            let _prefix = rt::guard(prefix);
            let mut prefix_foldcase = false;
            if Regexp::RequiredPrefixForAccel(re, prefix, &raw mut prefix_foldcase) {
                Prog::ConfigurePrefixAccel((*this).prog_, prefix, prefix_foldcase);
            }
        }
        // Record remaining memory for DFA.
        if (*this).max_mem_ <= 0 {
            Prog::set_dfa_mem((*this).prog_, (1i32 << 20) as isize);
        } else {
            let mut m = (*this).max_mem_.wrapping_sub(size_of::<Prog>() as isize);
            m = m.wrapping_sub(((*(*this).prog_).size_ as isize).wrapping_mul(size_of::<Prog_Inst>() as isize)); // account for inst_
            if Prog::CanBitState((*this).prog_) {
                m = m.wrapping_sub(((*(*this).prog_).size_ as isize).wrapping_mul(size_of::<u16>() as isize)); // account for list_heads_
            }
            if m < 0 {
                m = 0;
            }
            Prog::set_dfa_mem((*this).prog_, m);
        }
        let p = (*this).prog_;
        (*this).prog_ = std::ptr::null_mut::<Prog>();
        p
    }
}

impl Regexp {
    /// Compile to Prog.  See prog.h
    /// Reverse prog expects to be run over text backward.
    /// Construction and execution of prog will
    /// stay within approximately max_mem bytes of memory.
    /// If max_mem <= 0, a reasonable default is used.
    /// Converts Regexp to Prog.
    pub unsafe fn CompileToProg(this: *mut Self, max_mem: isize) -> *mut Prog {
        Compiler::Compile(this, false, max_mem)
    }

    pub unsafe fn CompileToReverseProg(this: *mut Self, max_mem: isize) -> *mut Prog {
        Compiler::Compile(this, true, max_mem)
    }
}

impl Compiler {
    /// Returns .* where dot = any byte
    pub unsafe fn DotStar(this: *mut Self) -> Frag { Self::Star(this, Self::ByteRange(this, 0, 0xff, false), true) }

    /// Compiles alternation of all the re to a new Prog.
    /// Each re has a match with an id equal to its index in the vector.
    /// Compiles RE set to Prog.
    pub unsafe fn CompileSet(re: *mut Regexp, anchor: RE2_Anchor, max_mem: isize) -> *mut Prog {
        rt::local!(c, Self);
        Self::ctor(c);
        let _c = rt::guard(c);
        Self::Setup(c, Regexp::parse_flags(re), max_mem, anchor);
        let sre = Regexp::Simplify(re);
        if sre.is_null() {
            return std::ptr::null_mut::<Prog>();
        }
        let mut all = Regexp_Walker::<Frag>::WalkExponential_Frag(
            c as *mut Regexp_Walker<Frag>,
            sre,
            Frag::new(),
            2i32.wrapping_mul((*c).max_ninst_),
        );
        Regexp::Decref(sre);
        if (*c).failed_ {
            return std::ptr::null_mut::<Prog>();
        }
        Prog::set_anchor_start((*c).prog_, true);
        Prog::set_anchor_end((*c).prog_, true);
        if anchor == RE2::UNANCHORED {
            // Prepend .* or else the expression will effectively be anchored.
            // Complemented by the ANCHOR_BOTH case in PostVisit().
            all = Self::Cat(c, Self::DotStar(c), all);
        }
        Prog::set_start((*c).prog_, all.begin as i32);
        Prog::set_start_unanchored((*c).prog_, all.begin as i32);
        let prog = Self::Finish(c, re);
        if prog.is_null() {
            return std::ptr::null_mut::<Prog>();
        }
        // Make sure DFA has enough memory to operate,
        // since we're not going to fall back to the NFA.
        let mut dfa_failed = false;
        let sp = basic_string_view::<i8, char_traits_i8> {
            __data_: c"hello, world".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        };
        Prog::SearchDFA(
            prog,
            sp,
            sp,
            Prog::kAnchored,
            Prog::kManyMatch,
            std::ptr::null_mut::<basic_string_view<i8, char_traits_i8>>(),
            &raw mut dfa_failed,
            std::ptr::null_mut::<SparseSet>(),
        );
        if dfa_failed {
            if !prog.is_null() {
                Prog::dtor(prog);
                rt::operator_delete(prog as *mut rt::c_void);
            }
            return std::ptr::null_mut::<Prog>();
        }
        prog
    }
}

impl Prog {
    /// Compiles a collection of regexps to Prog.  Each regexp will have
    /// its own Match instruction recording the index in the output vector.
    pub unsafe fn CompileSet(re: *mut Regexp, anchor: RE2_Anchor, max_mem: isize) -> *mut Self {
        Compiler::CompileSet(re, anchor, max_mem)
    }
}
