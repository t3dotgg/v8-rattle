// Copyright 2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/compile.cc

use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapI32Usize, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorUsizeFlatHashMapPolicyI32, ne, ne_const_iterator, raw_hash_set_2, raw_hash_set_const_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    EMPTY_BEGIN_LINE, EMPTY_BEGIN_TEXT, EMPTY_END_LINE, EMPTY_END_TEXT, EMPTY_NON_WORD_BOUNDARY, EMPTY_WORD_BOUNDARY,
    EmptyOp, InstOp, Prog, ProgAnchor, ProgInst, ProgMatchKind,
};
use crate::third_party::re2::src::re2::re2::RE2Anchor;
use crate::third_party::re2::src::re2::regexp::{
    CharClass, ParseFlags, REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT,
    REGEXP_CAPTURE, REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE, REGEXP_END_TEXT,
    REGEXP_HAVE_MATCH, REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS,
    REGEXP_QUEST, REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, bitand,
};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{RUNEMAX, RUNESELF, UT_FMAX};

// Compile regular expression to Prog.
//
// Prog and Inst are defined in prog.h.
// This file's external interface is just Regexp::compile_to_prog.
// The Compiler class defined in this file is private.

/// List of pointers to Inst* that need to be filled in (patched).
/// Because the Inst* haven't been filled in yet,
/// we can use the Inst* word to hold the list's "next" pointer.
/// It's kind of sleazy, but it works well in practice.
/// See http://swtch.com/~rsc/regexp/regexp1.html for inspiration.
///
/// Because the out and out1 fields in Inst are no longer pointers,
/// we can't use pointers directly here either.  Instead, head refers
/// to inst[head>>1].out (head&1 == 0) or inst[head>>1].out1 (head&1 == 1).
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
    pub unsafe fn mk(p: u32) -> Self { Self { head: p, tail: p } }

    /// Patches all the entries on l to have value p.
    /// Caller must not ever use patch list again.
    #[inline]
    pub unsafe fn patch(inst0: *mut ProgInst, mut l: Self, p: u32) {
        while l.head != 0 {
            let ip = inst0.offset((l.head >> 1) as isize);
            if (l.head & 1) != 0 {
                l.head = ProgInst::out1(ip) as u32;
                (*ip).out1 = p;
            } else {
                l.head = ProgInst::out(ip) as u32;
                ProgInst::set_out(ip, p as i32);
            }
        }
    }

    /// Appends two patch lists and returns result.
    #[inline]
    pub unsafe fn append(inst0: *mut ProgInst, l1: Self, l2: Self) -> Self {
        if l1.head == 0 {
            return l2;
        }
        if l2.head == 0 {
            return l1;
        }
        let ip = inst0.offset((l1.tail >> 1) as isize);
        if (l1.tail & 1) != 0 {
            (*ip).out1 = l2.head;
        } else {
            ProgInst::set_out(ip, l2.head as i32);
        }
        Self { head: l1.head, tail: l2.tail }
    }
}

pub const NULL_PATCH_LIST: PatchList = PatchList { head: 0, tail: 0 };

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
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).begin = (*other).begin;
        (*this).end = (*other).end;
        (*this).nullable = (*other).nullable;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).begin = (*other).begin;
        (*this).end = (*other).end;
        (*this).nullable = (*other).nullable;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { begin: 0, end: NULL_PATCH_LIST, nullable: false } }

    #[inline]
    pub unsafe fn with_begin(begin: u32, end: PatchList, nullable: bool) -> Self { Self { begin, end, nullable } }
}

/// Input encodings.
pub type Encoding = u32;
/// UTF-8 (0-10FFFF)
pub const ENCODING_UTF8: Encoding = 1;
/// Latin-1 (0-FF)
pub const ENCODING_LATIN1: Encoding = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compiler {
    pub base: RegexpWalker<Frag>,
    /// Program being built.
    pub prog: *mut Prog,
    /// Did we give up compiling?
    pub failed: bool,
    /// Input encoding
    pub encoding: Encoding,
    /// Should program run backward over text?
    pub reversed: bool,
    pub inst: PODArray<ProgInst>,
    /// Number of instructions used.
    pub ninst: i32,
    /// Maximum number of instructions.
    pub max_ninst: i32,
    /// Total memory budget.
    pub max_mem: isize,
    pub rune_cache: FlatHashMapI32Usize,
    pub rune_range: Frag,
    /// anchor mode for RE2::Set
    pub anchor: RE2Anchor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerVtable {
    pub destroy: unsafe fn(*mut Compiler),
    pub delete: unsafe fn(*mut Compiler),
    pub pre_visit: unsafe fn(*mut Compiler, *mut Regexp, Frag, *mut bool) -> Frag,
    pub post_visit: unsafe fn(*mut Compiler, *mut Regexp, Frag, Frag, *mut Frag, i32) -> Frag,
    pub copy: unsafe fn(*mut Compiler, Frag) -> Frag,
    pub short_visit: unsafe fn(*mut Compiler, *mut Regexp, Frag) -> Frag,
}

impl rt::Destroy for Compiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Compiler) { Compiler::destroy(this) }
}

pub static COMPILER_VTABLE: rt::Const<(rt::VTable<CompilerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerVtable {
        destroy: Compiler::destroy,
        delete: |p0| unsafe {
            Compiler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        pre_visit: Compiler::pre_visit,
        post_visit: Compiler::post_visit,
        copy: Compiler::copy,
        short_visit: Compiler::short_visit,
    },
},));

impl Compiler {
    pub unsafe fn construct(this: *mut Self) {
        RegexpWalker::<Frag>::construct(this as *mut RegexpWalker<Frag>);
        (*this).base.vptr = rt::table!(COMPILER_VTABLE);
        (*this).inst = PODArray::<ProgInst>::new();
        (*this).rune_cache = FlatHashMapI32Usize::new();
        (*this).rune_range = Frag::new();
        let p = rt::operator_new(size_of::<Prog>()) as *mut Prog;
        Prog::construct(p);
        (*this).prog = p;
        (*this).failed = false;
        (*this).encoding = ENCODING_UTF8;
        (*this).reversed = false;
        (*this).ninst = 0;
        (*this).max_ninst = 1; // make alloc_inst for fail instruction okay
        (*this).max_mem = 0;
        let fail = Self::alloc_inst(this, 1);
        ProgInst::init_fail((*this).inst.index(fail));
        (*this).max_ninst = 0; // Caller must change
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(COMPILER_VTABLE);
        if !(*this).prog.is_null() {
            Prog::destroy((*this).prog);
            rt::operator_delete((*this).prog as *mut rt::c_void);
        }
        FlatHashMapI32Usize::destroy::<16>(&raw mut (*this).rune_cache);
        PODArray::<ProgInst>::destroy(&raw mut (*this).inst);
        RegexpWalker::<Frag>::destroy(this as *mut RegexpWalker<Frag>);
    }

    /// Adds n instructions to the program.
    /// Returns the index of the first one.
    /// Returns -1 if no more instructions are available.
    pub unsafe fn alloc_inst(this: *mut Self, n: i32) -> i32 {
        if (*this).failed || (*this).ninst.wrapping_add(n) > (*this).max_ninst {
            (*this).failed = true;
            return -1;
        }
        if (*this).ninst.wrapping_add(n) > PODArray::<ProgInst>::size(&raw const (*this).inst) {
            let mut cap = PODArray::<ProgInst>::size(&raw const (*this).inst);
            if cap == 0 {
                cap = 8;
            }
            while (*this).ninst.wrapping_add(n) > cap {
                cap = cap.wrapping_mul(2);
            }
            rt::scoped!(PODArray<ProgInst>, inst = PODArray::<ProgInst>::with_len(cap));
            if !(*this).inst.data().is_null() {
                rt::memmove(
                    inst.data() as *mut rt::c_void,
                    (*this).inst.data() as *const rt::c_void,
                    ((*this).ninst as usize).wrapping_mul(size_of::<ProgInst>()),
                );
            }
            rt::memset(
                inst.data().offset((*this).ninst as isize) as *mut rt::c_void,
                0i32,
                (cap.wrapping_sub((*this).ninst) as usize).wrapping_mul(size_of::<ProgInst>()),
            );
            PODArray::<ProgInst>::assign_move(&raw mut (*this).inst, &raw mut inst);
        }
        let id = (*this).ninst;
        (*this).ninst = (*this).ninst.wrapping_add(n);
        id
    }

    // These routines are somewhat hard to visualize in text --
    // see http://swtch.com/~rsc/regexp/regexp1.html for
    // pictures explaining what is going on here.

    /// Returns a fragment that can't match anything.
    /// Returns an unmatchable fragment.
    pub unsafe fn no_match(this: *mut Self) -> Frag { Frag::new() }
}

/// Is a an unmatchable fragment?
pub unsafe fn is_no_match(a: Frag) -> bool { a.begin == 0 }

impl Compiler {
    /// Given fragments a and b, returns ab; a|b
    /// Given fragments a and b, returns fragment for ab.
    pub unsafe fn cat(this: *mut Self, a: Frag, b: Frag) -> Frag {
        if is_no_match(a) || is_no_match(b) {
            return Self::no_match(this);
        }
        // Elide no-op.
        let begin = (*this).inst.index(a.begin as i32);
        if matches!(ProgInst::opcode(begin), InstOp::InstNop) && a.end.head == a.begin << 1 && ProgInst::out(begin) == 0
        {
            // in case refs to a somewhere
            PatchList::patch((*this).inst.data(), a.end, b.begin);
            return b;
        }
        // To run backward over string, reverse all concatenations.
        if (*this).reversed {
            PatchList::patch((*this).inst.data(), b.end, a.begin);
            return Frag::with_begin(b.begin, a.end, b.nullable && a.nullable);
        }
        PatchList::patch((*this).inst.data(), a.end, b.begin);
        Frag::with_begin(a.begin, b.end, a.nullable && b.nullable)
    }

    /// Given fragments for a and b, returns fragment for a|b.
    pub unsafe fn alt(this: *mut Self, a: Frag, b: Frag) -> Frag {
        // Special case for convenience in loops.
        if is_no_match(a) {
            return b;
        }
        if is_no_match(b) {
            return a;
        }
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        ProgInst::init_alt((*this).inst.index(id), a.begin, b.begin);
        Frag::with_begin(id as u32, PatchList::append((*this).inst.data(), a.end, b.end), a.nullable || b.nullable)
    }

    // When capturing submatches in like-Perl mode, a kOpAlt Inst
    // treats out as the first choice, out1 as the second.
    //
    // For *, +, and ?, if out causes another repetition,
    // then the operator is greedy.  If out1 is the repetition
    // (and out moves forward), then the operator is non-greedy.

    /// Given fragment a, returns a+ or a+?; a* or a*?; a? or a??
    /// Given a fragment for a, returns a fragment for a+ or a+? (if nongreedy)
    pub unsafe fn plus(this: *mut Self, a: Frag, nongreedy: bool) -> Frag {
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        let pl: PatchList = if nongreedy {
            ProgInst::init_alt((*this).inst.index(id), 0, a.begin);
            PatchList::mk((id << 1) as u32)
        } else {
            ProgInst::init_alt((*this).inst.index(id), a.begin, 0);
            PatchList::mk(((id << 1) | 1) as u32)
        };
        PatchList::patch((*this).inst.data(), a.end, id as u32);
        Frag::with_begin(a.begin, pl, a.nullable)
    }

    /// Given a fragment for a, returns a fragment for a* or a*? (if nongreedy)
    pub unsafe fn star(this: *mut Self, a: Frag, nongreedy: bool) -> Frag {
        // When the subexpression is nullable, one Alt isn't enough to guarantee
        // correct priority ordering within the transitive closure. The simplest
        // solution is to handle it as (a+)? instead, which adds the second Alt.
        if a.nullable {
            return Self::quest(this, Self::plus(this, a, nongreedy), nongreedy);
        }
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        let pl: PatchList = if nongreedy {
            ProgInst::init_alt((*this).inst.index(id), 0, a.begin);
            PatchList::mk((id << 1) as u32)
        } else {
            ProgInst::init_alt((*this).inst.index(id), a.begin, 0);
            PatchList::mk(((id << 1) | 1) as u32)
        };
        PatchList::patch((*this).inst.data(), a.end, id as u32);
        Frag::with_begin(id as u32, pl, true)
    }

    /// Given a fragment for a, returns a fragment for a? or a?? (if nongreedy)
    pub unsafe fn quest(this: *mut Self, a: Frag, nongreedy: bool) -> Frag {
        if is_no_match(a) {
            return Self::nop(this);
        }
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        let pl: PatchList = if nongreedy {
            ProgInst::init_alt((*this).inst.index(id), 0, a.begin);
            PatchList::mk((id << 1) as u32)
        } else {
            ProgInst::init_alt((*this).inst.index(id), a.begin, 0);
            PatchList::mk(((id << 1) | 1) as u32)
        };
        Frag::with_begin(id as u32, PatchList::append((*this).inst.data(), pl, a.end), true)
    }

    /// Returns a fragment matching the byte range lo-hi.
    /// Returns a fragment for the byte range lo-hi.
    pub unsafe fn byte_range(this: *mut Self, lo: i32, hi: i32, foldcase: bool) -> Frag {
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        ProgInst::init_byte_range((*this).inst.index(id), lo, hi, foldcase as i32, 0);
        Frag::with_begin(id as u32, PatchList::mk((id << 1) as u32), false)
    }

    /// Returns a no-op fragment.
    /// Returns a no-op fragment.  Sometimes unavoidable.
    pub unsafe fn nop(this: *mut Self) -> Frag {
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        ProgInst::init_nop((*this).inst.index(id), 0);
        Frag::with_begin(id as u32, PatchList::mk((id << 1) as u32), true)
    }

    /// Returns a fragment that matches the empty string.
    /// Returns a fragment that signals a match.
    pub unsafe fn match_(this: *mut Self, match_id: i32) -> Frag {
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        ProgInst::init_match((*this).inst.index(id), match_id);
        Frag::with_begin(id as u32, NULL_PATCH_LIST, false)
    }

    /// Returns a fragment matching an empty-width special op.
    /// Returns a fragment matching a particular empty-width op (like ^ or $)
    pub unsafe fn empty_width(this: *mut Self, empty: EmptyOp) -> Frag {
        let id = Self::alloc_inst(this, 1);
        if id < 0 {
            return Self::no_match(this);
        }
        ProgInst::init_empty_width((*this).inst.index(id), empty, 0);
        Frag::with_begin(id as u32, PatchList::mk((id << 1) as u32), true)
    }

    /// Given fragment a, returns (a) capturing as \n.
    /// Given a fragment a, returns a fragment with capturing parens around a.
    pub unsafe fn capture(this: *mut Self, a: Frag, n: i32) -> Frag {
        if is_no_match(a) {
            return Self::no_match(this);
        }
        let id = Self::alloc_inst(this, 2);
        if id < 0 {
            return Self::no_match(this);
        }
        ProgInst::init_capture((*this).inst.index(id), 2i32.wrapping_mul(n), a.begin);
        ProgInst::init_capture((*this).inst.index(id.wrapping_add(1)), 2i32.wrapping_mul(n).wrapping_add(1), 0);
        PatchList::patch((*this).inst.data(), a.end, id.wrapping_add(1) as u32);
        Frag::with_begin(id as u32, PatchList::mk((id.wrapping_add(1) << 1) as u32), a.nullable)
    }
}

/// A Rune is a name for a Unicode code point.
/// Returns maximum rune encoded by UTF-8 sequence of length len.
pub unsafe fn max_rune(len: i32) -> i32 {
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
    // The Frag accumulates in rune_range.  Caching common
    // suffixes reduces the UTF-8 "." from 32 to 24 instructions,
    // and it reduces the corresponding one-pass NFA from 16 nodes to 8.

    /// Begins a new alternation.
    pub unsafe fn begin_range(this: *mut Self) {
        raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::clear::<false, 16>(&raw mut (*this).rune_cache.base.base);
        (*this).rune_range.begin = 0;
        (*this).rune_range.end = NULL_PATCH_LIST;
    }

    /// New suffix that matches the byte range lo-hi, then goes to next.
    pub unsafe fn uncached_rune_byte_suffix(this: *mut Self, lo: u8, hi: u8, foldcase: bool, next: i32) -> i32 {
        let f = Self::byte_range(this, lo as i32, hi as i32, foldcase);
        if next != 0 {
            PatchList::patch((*this).inst.data(), f.end, next as u32);
        } else {
            (*this).rune_range.end = PatchList::append((*this).inst.data(), (*this).rune_range.end, f.end);
        }
        f.begin as i32
    }
}

pub unsafe fn make_rune_cache_key(lo: u8, hi: u8, foldcase: bool, next: i32) -> usize {
    ((next as usize) << 17) | ((lo as usize) << 9) | ((hi as usize) << 1) | foldcase as usize
}

impl Compiler {
    pub unsafe fn cached_rune_byte_suffix(this: *mut Self, lo: u8, hi: u8, foldcase: bool, next: i32) -> i32 {
        let key = make_rune_cache_key(lo, hi, foldcase, next);
        let it = raw_hash_set_const_iterator::<RawHashSetIteratorUsizeFlatHashMapPolicyI32>::new(raw_hash_set_2::<
            FlatHashMapPolicy<usize, i32>,
        >::find_mut::<
            usize,
            map_slot_type<usize, i32>,
            (),
            (),
            Hash<usize>,
        >(
            &raw mut (*this).rune_cache.base.base,
            &raw const key,
        ));
        if ne_const_iterator::<RawHashSetIteratorUsizeFlatHashMapPolicyI32>(
            &raw const it,
            &raw_hash_set_const_iterator::<RawHashSetIteratorUsizeFlatHashMapPolicyI32>::new(raw_hash_set_2::<
                FlatHashMapPolicy<usize, i32>,
            >::end_mut::<
                map_slot_type<usize, i32>,
            >(
                &raw mut (*this).rune_cache.base.base,
            )),
        ) {
            return (*raw_hash_set_const_iterator::<RawHashSetIteratorUsizeFlatHashMapPolicyI32>::arrow::<usize, i32>(
                &raw const it,
            ))
            .second;
        }
        let id = Self::uncached_rune_byte_suffix(this, lo, hi, foldcase, next);
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<usize, i32>>>::index_flat_hash_map_policy_2(
            &raw mut (*this).rune_cache.base,
            &raw const key,
        ) = id;
        id
    }

    /// Returns true iff the suffix is cached.
    pub unsafe fn is_cached_rune_byte_suffix(this: *mut Self, id: i32) -> bool {
        let lo = *(*(*this).inst.index(id)).lo_value();
        let hi = *(*(*this).inst.index(id)).hi_value();
        let foldcase = ProgInst::foldcase((*this).inst.index(id)) != 0;
        let next = ProgInst::out((*this).inst.index(id));
        let key = make_rune_cache_key(lo, hi, foldcase, next);
        ne::<FlatHashMapPolicy<usize, i32>, map_slot_type<usize, i32>>(
            &raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::find_mut::<
                usize,
                map_slot_type<usize, i32>,
                (),
                (),
                Hash<usize>,
            >(&raw mut (*this).rune_cache.base.base, &raw const key),
            &raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::end_mut::<map_slot_type<usize, i32>>(
                &raw mut (*this).rune_cache.base.base,
            ),
        )
    }

    /// Adds a suffix to alternation.
    pub unsafe fn add_suffix(this: *mut Self, id: i32) {
        if (*this).failed {
            return;
        }
        if (*this).rune_range.begin == 0 {
            (*this).rune_range.begin = id as u32;
            return;
        }
        if (*this).encoding == ENCODING_UTF8 {
            // Build a trie in order to reduce fanout.
            (*this).rune_range.begin = Self::add_suffix_recursive(this, (*this).rune_range.begin as i32, id) as u32;
            return;
        }
        let alt = Self::alloc_inst(this, 1);
        if alt < 0 {
            (*this).rune_range.begin = 0;
            return;
        }
        ProgInst::init_alt((*this).inst.index(alt), (*this).rune_range.begin, id as u32);
        (*this).rune_range.begin = alt as u32;
    }

    /// Adds a suffix to the trie starting from the given root node.
    /// Returns zero iff allocating an instruction fails. Otherwise, returns
    /// the current root node, which might be different from what was given.
    pub unsafe fn add_suffix_recursive(this: *mut Self, mut root: i32, id: i32) -> i32 {
        let f = Self::find_byte_range(this, root, id);
        if is_no_match(f) {
            let alt = Self::alloc_inst(this, 1);
            if alt < 0 {
                return 0;
            }
            ProgInst::init_alt((*this).inst.index(alt), root as u32, id as u32);
            return alt;
        }
        let mut br: i32 = if f.end.head == 0 {
            root
        } else if (f.end.head & 1) != 0 {
            ProgInst::out1((*this).inst.index(f.begin as i32))
        } else {
            ProgInst::out((*this).inst.index(f.begin as i32))
        };
        if Self::is_cached_rune_byte_suffix(this, br) {
            // We can't fiddle with cached suffixes, so make a clone of the head.
            let byterange = Self::alloc_inst(this, 1);
            if byterange < 0 {
                return 0;
            }
            ProgInst::init_byte_range(
                (*this).inst.index(byterange),
                ProgInst::lo((*this).inst.index(br)),
                ProgInst::hi((*this).inst.index(br)),
                ProgInst::foldcase((*this).inst.index(br)),
                ProgInst::out((*this).inst.index(br)) as u32,
            );
            // Ensure that the parent points to the clone, not to the original.
            // Note that this could leave the head unreachable except via the cache.
            br = byterange;
            if f.end.head == 0 {
                root = br;
            } else if (f.end.head & 1) != 0 {
                (*(*this).inst.index(f.begin as i32)).out1 = br as u32;
            } else {
                ProgInst::set_out((*this).inst.index(f.begin as i32), br);
            }
        }
        let mut out = ProgInst::out((*this).inst.index(id));
        if !Self::is_cached_rune_byte_suffix(this, id) {
            // The head should be the instruction most recently allocated, so free it
            // instead of leaving it unreachable.
            (*(*this).inst.index(id)).out_opcode = 0;
            (*(*this).inst.index(id)).out1 = 0;
            (*this).ninst = (*this).ninst.wrapping_sub(1);
        }
        out = Self::add_suffix_recursive(this, ProgInst::out((*this).inst.index(br)), out);
        if out == 0 {
            return 0;
        }
        ProgInst::set_out((*this).inst.index(br), out);
        root
    }

    /// Compares two ByteRanges and returns true iff they are equal.
    pub unsafe fn byte_range_equal(this: *mut Self, id1: i32, id2: i32) -> bool {
        ProgInst::lo((*this).inst.index(id1)) == ProgInst::lo((*this).inst.index(id2))
            && ProgInst::hi((*this).inst.index(id1)) == ProgInst::hi((*this).inst.index(id2))
            && ProgInst::foldcase((*this).inst.index(id1)) == ProgInst::foldcase((*this).inst.index(id2))
    }

    /// Finds the trie node for the given suffix. Returns a Frag in order to
    /// distinguish between pointing at the root node directly (end.head == 0)
    /// and pointing at an Alt's out1 or out (end.head&1 == 1 or 0, respectively).
    pub unsafe fn find_byte_range(this: *mut Self, mut root: i32, id: i32) -> Frag {
        if matches!(ProgInst::opcode((*this).inst.index(root)), InstOp::InstByteRange) {
            if Self::byte_range_equal(this, root, id) {
                return Frag::with_begin(root as u32, NULL_PATCH_LIST, false);
            } else {
                return Self::no_match(this);
            }
        }
        while matches!(ProgInst::opcode((*this).inst.index(root)), InstOp::InstAlt) {
            let out1 = ProgInst::out1((*this).inst.index(root));
            if Self::byte_range_equal(this, out1, id) {
                return Frag::with_begin(root as u32, PatchList::mk(((root << 1) | 1) as u32), false);
            }
            // CharClass is a sorted list of ranges, so if out1 of the root Alt wasn't
            // what we're looking for, then we can stop immediately. Unfortunately, we
            // can't short-circuit the search in reverse mode.
            if !(*this).reversed {
                return Self::no_match(this);
            }
            let out = ProgInst::out((*this).inst.index(root));
            if matches!(ProgInst::opcode((*this).inst.index(out)), InstOp::InstAlt) {
                root = out;
            } else if Self::byte_range_equal(this, out, id) {
                return Frag::with_begin(root as u32, PatchList::mk((root << 1) as u32), false);
            } else {
                return Self::no_match(this);
            }
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                619,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<20>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"should never happen\0"),
            ));
        }
        Self::no_match(this)
    }

    /// Returns the alternation of all the added suffixes.
    pub unsafe fn end_range(this: *mut Self) -> Frag { (*this).rune_range }

    // Converts rune range lo-hi into a fragment that recognizes
    // the bytes that would make up those runes in the current
    // encoding (Latin 1 or UTF-8).
    // This lets the machine work byte-by-byte even when
    // using multibyte encodings.

    /// Adds a fragment matching the rune range lo-hi.
    pub unsafe fn add_rune_range(this: *mut Self, lo: i32, hi: i32, foldcase: bool) {
        match (*this).encoding {
            ENCODING_LATIN1 => {
                Self::add_rune_range_latin1(this, lo, hi, foldcase);
            }
            _ => {
                Self::add_rune_range_utf8(this, lo, hi, foldcase);
            }
        }
    }

    pub unsafe fn add_rune_range_latin1(this: *mut Self, lo: i32, mut hi: i32, foldcase: bool) {
        // Latin-1 is easy: runes *are* bytes.
        if lo > hi || lo > 0xFF {
            return;
        }
        if hi > 0xFF {
            hi = 0xFF;
        }
        Self::add_suffix(this, Self::uncached_rune_byte_suffix(this, lo as u8, hi as u8, foldcase, 0));
    }

    pub unsafe fn add_80_10ffff(this: *mut Self) {
        // The 80-10FFFF (Runeself-Runemax) rune range occurs frequently enough
        // (for example, for /./ and /[^a-z]/) that it is worth simplifying: by
        // permitting overlong encodings in E0 and F0 sequences and code points
        // over 10FFFF in F4 sequences, the size of the bytecode and the number
        // of equivalence classes are reduced significantly.
        let mut id: i32;
        if (*this).reversed {
            // Prefix factoring matters, but we don't have to handle it here
            // because the rune range trie logic takes care of that already.
            id = Self::uncached_rune_byte_suffix(this, 0xC2, 0xDF, false, 0);
            id = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, id);
            Self::add_suffix(this, id);
            id = Self::uncached_rune_byte_suffix(this, 0xE0, 0xEF, false, 0);
            id = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, id);
            id = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, id);
            Self::add_suffix(this, id);
            id = Self::uncached_rune_byte_suffix(this, 0xF0, 0xF4, false, 0);
            id = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, id);
            id = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, id);
            id = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, id);
            Self::add_suffix(this, id);
        } else {
            // Suffix factoring matters - and we do have to handle it here.
            let cont1 = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, 0);
            id = Self::uncached_rune_byte_suffix(this, 0xC2, 0xDF, false, cont1);
            Self::add_suffix(this, id);
            let cont2 = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, cont1);
            id = Self::uncached_rune_byte_suffix(this, 0xE0, 0xEF, false, cont2);
            Self::add_suffix(this, id);
            let cont3 = Self::uncached_rune_byte_suffix(this, 0x80, 0xBF, false, cont2);
            id = Self::uncached_rune_byte_suffix(this, 0xF0, 0xF4, false, cont3);
            Self::add_suffix(this, id);
        }
    }

    pub unsafe fn add_rune_range_utf8(this: *mut Self, lo: i32, hi: i32, foldcase: bool) {
        if lo > hi {
            return;
        }
        // Pick off 80-10FFFF as a common special case.
        if lo == 0x80 && hi == 0x10ffff {
            Self::add_80_10ffff(this);
            return;
        }
        // Split range into same-length sized ranges.
        for i in 1..UT_FMAX as i32 {
            let max = max_rune(i);
            if lo <= max && max < hi {
                Self::add_rune_range_utf8(this, lo, max, foldcase);
                Self::add_rune_range_utf8(this, max + 1, hi, foldcase);
                return;
            }
        }
        // ASCII range is always a special case.
        if hi < RUNESELF as i32 {
            Self::add_suffix(this, Self::uncached_rune_byte_suffix(this, lo as u8, hi as u8, foldcase, 0));
            return;
        }
        // Split range into sections that agree on leading bytes.
        for i in 1..UT_FMAX as i32 {
            let m = (1i32.wrapping_shl((6 * i) as u32) - 1) as u32; // last i bytes of a UTF-8 sequence
            if (lo as u32 & !m) != (hi as u32 & !m) {
                if (lo as u32 & m) != 0 {
                    Self::add_rune_range_utf8(this, lo, lo | m as i32, foldcase);
                    Self::add_rune_range_utf8(this, (lo | m as i32).wrapping_add(1), hi, foldcase);
                    return;
                }
                if (hi as u32 & m) != m {
                    Self::add_rune_range_utf8(this, lo, (hi & !(m as i32)).wrapping_sub(1), foldcase);
                    Self::add_rune_range_utf8(this, hi & !(m as i32), hi, foldcase);
                    return;
                }
            }
        }
        // Finally.  Generate byte matching equivalent for lo-hi.
        let mut ulo = rt::room!([u8; UT_FMAX as usize]);
        let mut uhi = rt::room!([u8; UT_FMAX as usize]);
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
        if (*this).reversed {
            for i in 0..n {
                // In reverse UTF-8 mode: cache the leading byte; don't cache the last
                // continuation byte; cache anything else iff it's a single byte (XX-XX).
                if i == 0
                    || (*(&raw mut ulo as *mut u8).offset(i as isize) == *(&raw mut uhi as *mut u8).offset(i as isize)
                        && i != n - 1)
                {
                    id = Self::cached_rune_byte_suffix(
                        this,
                        *(&raw mut ulo as *mut u8).offset(i as isize),
                        *(&raw mut uhi as *mut u8).offset(i as isize),
                        false,
                        id,
                    );
                } else {
                    id = Self::uncached_rune_byte_suffix(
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
                    id = Self::cached_rune_byte_suffix(
                        this,
                        *(&raw mut ulo as *mut u8).offset(i as isize),
                        *(&raw mut uhi as *mut u8).offset(i as isize),
                        false,
                        id,
                    );
                } else {
                    id = Self::uncached_rune_byte_suffix(
                        this,
                        *(&raw mut ulo as *mut u8).offset(i as isize),
                        *(&raw mut uhi as *mut u8).offset(i as isize),
                        false,
                        id,
                    );
                }
                i -= 1;
            }
        }
        Self::add_suffix(this, id);
    }

    /// Should not be called.
    pub unsafe fn copy(this: *mut Self, arg: Frag) -> Frag {
        // We're using walk_exponential; there should be no copying.
        (*this).failed = true;
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                797,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<23>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"Compiler::Copy called!\0"),
            ));
        }
        Self::no_match(this)
    }

    /// Visits a node quickly; called once walk_exponential has
    /// decided to cut this walk short.
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, p2: Frag) -> Frag {
        (*this).failed = true;
        Self::no_match(this)
    }

    /// Interface for Regexp::Walker, which helps traverse the Regexp.
    /// The walk is purely post-recursive: given the machines for the
    /// children, post_visit combines them to create the machine for
    /// the current node.  The child_args are Frags.
    /// The Compiler traverses the Regexp parse tree, visiting
    /// each node in depth-first order.  It invokes pre_visit before
    /// visiting the node's children and post_visit after visiting
    /// the children.
    /// Called before traversing a node's children during the walk.
    pub unsafe fn pre_visit(this: *mut Self, re: *mut Regexp, p2: Frag, stop: *mut bool) -> Frag {
        // Cut off walk if we've already failed.
        if (*this).failed {
            *stop = true;
        }
        // not used by caller
        Frag::new()
    }

    /// Single rune.
    pub unsafe fn literal(this: *mut Self, r: i32, foldcase: bool) -> Frag {
        match (*this).encoding {
            ENCODING_LATIN1 => Self::byte_range(this, r, r, foldcase),
            ENCODING_UTF8 => {
                // Make common case fast.
                if r < RUNESELF as i32 {
                    return Self::byte_range(this, r, r, foldcase);
                }
                let mut buf = rt::room!([u8; UT_FMAX as usize]);
                let n = runetochar(&raw mut buf as *mut i8, &raw const r);
                let mut f = Self::byte_range(this, buf[0] as i32, buf[0] as i32, false);
                for i in 1..n {
                    f = Self::cat(
                        this,
                        f,
                        Self::byte_range(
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
    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        p2: Frag,
        p3: Frag,
        child_frags: *mut Frag,
        nchild_frags: i32,
    ) -> Frag {
        // If a child failed, don't bother going forward, especially
        // since the child_frags might contain Frags with NULLs in them.
        if (*this).failed {
            return Self::no_match(this);
        }
        // Given the child fragments, return the fragment for this node.
        match Regexp::op(re) {
            REGEXP_REPEAT => {
                // Should not see; code at bottom of function will print error
            }
            REGEXP_NO_MATCH => return Self::no_match(this),
            REGEXP_EMPTY_MATCH => return Self::nop(this),
            REGEXP_HAVE_MATCH => {
                let mut f = Self::match_(this, Regexp::match_id(re));
                if matches!((*this).anchor, RE2Anchor::ANCHOR_BOTH) {
                    // Append \z or else the subexpression will effectively be unanchored.
                    // Complemented by the UNANCHORED case in compile_set().
                    f = Self::cat(this, Self::empty_width(this, EMPTY_END_TEXT), f);
                }
                return f;
            }
            REGEXP_CONCAT => {
                let mut f = *child_frags.add(0);
                for i in 1..nchild_frags {
                    f = Self::cat(this, f, *child_frags.offset(i as isize));
                }
                return f;
            }
            REGEXP_ALTERNATE => {
                let mut f = *child_frags.add(0);
                for i in 1..nchild_frags {
                    f = Self::alt(this, f, *child_frags.offset(i as isize));
                }
                return f;
            }
            REGEXP_STAR => {
                return Self::star(this, *child_frags.add(0), bitand(Regexp::parse_flags(re), Regexp::NON_GREEDY) != 0);
            }
            REGEXP_PLUS => {
                return Self::plus(this, *child_frags.add(0), bitand(Regexp::parse_flags(re), Regexp::NON_GREEDY) != 0);
            }
            REGEXP_QUEST => {
                return Self::quest(this, *child_frags.add(0), bitand(Regexp::parse_flags(re), Regexp::NON_GREEDY) != 0);
            }
            REGEXP_LITERAL => {
                return Self::literal(this, Regexp::rune(re), bitand(Regexp::parse_flags(re), Regexp::FOLD_CASE) != 0);
            }
            REGEXP_LITERAL_STRING => {
                // Concatenation of literals.
                if Regexp::nrunes(re) == 0 {
                    return Self::nop(this);
                }
                let mut f = Frag::new();
                let mut i: i32 = 0;
                while i < Regexp::nrunes(re) {
                    let f1 = Self::literal(
                        this,
                        *Regexp::runes(re).offset(i as isize),
                        bitand(Regexp::parse_flags(re), Regexp::FOLD_CASE) != 0,
                    );
                    if i == 0 {
                        f = f1;
                    } else {
                        f = Self::cat(this, f, f1);
                    }
                    i += 1;
                }
                return f;
            }
            REGEXP_ANY_CHAR => {
                Self::begin_range(this);
                Self::add_rune_range(this, 0, RUNEMAX as i32, false);
                return Self::end_range(this);
            }
            REGEXP_ANY_BYTE => return Self::byte_range(this, 0, 0xFF, false),
            REGEXP_CHAR_CLASS => {
                let cc = Regexp::cc(re);
                if CharClass::empty(cc) {
                    // This can't happen.
                    (*this).failed = true;
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p(),
                            c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                            924,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"No ranges in char class\0"),
                        ));
                    }
                    return Self::no_match(this);
                }
                // ASCII case-folding optimization: if the char class
                // behaves the same on A-Z as it does on a-z,
                // discard any ranges wholly contained in A-Z
                // and mark the other ranges as foldascii.
                // This reduces the size of a program for
                // (?i)abc from 3 insts per letter to 1 per letter.
                let foldascii = CharClass::folds_ascii(cc);
                // Character class is just a big OR of the different
                // character ranges in the class.
                Self::begin_range(this);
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
                        Self::add_rune_range(this, (*i).lo, (*i).hi, fold);
                    }
                    i = i.add(1);
                }
                return Self::end_range(this);
            }
            REGEXP_CAPTURE => {
                // If this is a non-capturing parenthesis -- (?:foo) --
                // just use the inner expression.
                if Regexp::cap(re) < 0 {
                    return *child_frags.add(0);
                }
                return Self::capture(this, *child_frags.add(0), Regexp::cap(re));
            }
            REGEXP_BEGIN_LINE => {
                return Self::empty_width(this, if (*this).reversed { EMPTY_END_LINE } else { EMPTY_BEGIN_LINE });
            }
            REGEXP_END_LINE => {
                return Self::empty_width(this, if (*this).reversed { EMPTY_BEGIN_LINE } else { EMPTY_END_LINE });
            }
            REGEXP_BEGIN_TEXT => {
                return Self::empty_width(this, if (*this).reversed { EMPTY_END_TEXT } else { EMPTY_BEGIN_TEXT });
            }
            REGEXP_END_TEXT => {
                return Self::empty_width(this, if (*this).reversed { EMPTY_BEGIN_TEXT } else { EMPTY_END_TEXT });
            }
            REGEXP_WORD_BOUNDARY => return Self::empty_width(this, EMPTY_WORD_BOUNDARY),
            REGEXP_NO_WORD_BOUNDARY => return Self::empty_width(this, EMPTY_NON_WORD_BOUNDARY),
            _ => {}
        }
        (*this).failed = true;
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                982,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_v(
                LogMessage::shl_i8::<27>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Missing case in Compiler: \0"),
                ),
                &Regexp::op(re),
            ));
        }
        Self::no_match(this)
    }
}

/// Is this regexp required to start at the beginning of the text?
/// Only approximate; can return false for complicated regexps like (\Aa|\Ab),
/// but handles (\A(a|b)).  Could use the Walker to write a more exact one.
pub unsafe fn is_anchor_start(pre: *mut *mut Regexp, depth: i32) -> bool {
    let re = *pre;
    let mut sub = std::ptr::null_mut::<Regexp>();
    // The depth limit makes sure that we don't overflow
    // the stack on a deeply nested regexp.  As the comment
    // above says, is_anchor_start is conservative, so returning
    // a false negative is okay.  The exact limit is somewhat arbitrary.
    if re.is_null() || depth >= 4 {
        return false;
    }
    match Regexp::op(re) {
        REGEXP_CONCAT => {
            if Regexp::nsub(re) > 0 {
                sub = Regexp::incref(*Regexp::sub(re).add(0));
                if is_anchor_start(&raw mut sub, depth + 1) {
                    rt::scoped!(PODArray<*mut Regexp>, subcopy = PODArray::<*mut Regexp>::with_len(Regexp::nsub(re)));
                    *subcopy.index(0) = sub; // already have reference
                    let mut i: i32 = 1;
                    while i < Regexp::nsub(re) {
                        *subcopy.index(i) = Regexp::incref(*Regexp::sub(re).offset(i as isize));
                        i += 1;
                    }
                    *pre = Regexp::concat(subcopy.data(), Regexp::nsub(re), Regexp::parse_flags(re));
                    Regexp::decref(re);
                    return true;
                }
                Regexp::decref(sub);
            }
        }
        REGEXP_CAPTURE => {
            sub = Regexp::incref(*Regexp::sub(re).add(0));
            if is_anchor_start(&raw mut sub, depth + 1) {
                *pre = Regexp::capture(sub, Regexp::parse_flags(re), Regexp::cap(re));
                Regexp::decref(re);
                return true;
            }
            Regexp::decref(sub);
        }
        REGEXP_BEGIN_TEXT => {
            *pre = Regexp::literal_string(std::ptr::null_mut::<i32>(), 0, Regexp::parse_flags(re));
            Regexp::decref(re);
            return true;
        }
        _ => {}
    }
    false
}

/// Is this regexp required to start at the end of the text?
/// Only approximate; can return false for complicated regexps like (a\z|b\z),
/// but handles ((a|b)\z).  Could use the Walker to write a more exact one.
pub unsafe fn is_anchor_end(pre: *mut *mut Regexp, depth: i32) -> bool {
    let re = *pre;
    let mut sub = std::ptr::null_mut::<Regexp>();
    // The depth limit makes sure that we don't overflow
    // the stack on a deeply nested regexp.  As the comment
    // above says, is_anchor_end is conservative, so returning
    // a false negative is okay.  The exact limit is somewhat arbitrary.
    if re.is_null() || depth >= 4 {
        return false;
    }
    match Regexp::op(re) {
        REGEXP_CONCAT => {
            if Regexp::nsub(re) > 0 {
                sub = Regexp::incref(*Regexp::sub(re).offset(Regexp::nsub(re).wrapping_sub(1) as isize));
                if is_anchor_end(&raw mut sub, depth + 1) {
                    rt::scoped!(PODArray<*mut Regexp>, subcopy = PODArray::<*mut Regexp>::with_len(Regexp::nsub(re)));
                    *subcopy.index(Regexp::nsub(re).wrapping_sub(1)) = sub; // already have reference
                    let mut i: i32 = 0;
                    while i < Regexp::nsub(re).wrapping_sub(1) {
                        *subcopy.index(i) = Regexp::incref(*Regexp::sub(re).offset(i as isize));
                        i += 1;
                    }
                    *pre = Regexp::concat(subcopy.data(), Regexp::nsub(re), Regexp::parse_flags(re));
                    Regexp::decref(re);
                    return true;
                }
                Regexp::decref(sub);
            }
        }
        REGEXP_CAPTURE => {
            sub = Regexp::incref(*Regexp::sub(re).add(0));
            if is_anchor_end(&raw mut sub, depth + 1) {
                *pre = Regexp::capture(sub, Regexp::parse_flags(re), Regexp::cap(re));
                Regexp::decref(re);
                return true;
            }
            Regexp::decref(sub);
        }
        REGEXP_END_TEXT => {
            *pre = Regexp::literal_string(std::ptr::null_mut::<i32>(), 0, Regexp::parse_flags(re));
            Regexp::decref(re);
            return true;
        }
        _ => {}
    }
    false
}

impl Compiler {
    pub unsafe fn setup(this: *mut Self, flags: ParseFlags, max_mem: isize, anchor: RE2Anchor) {
        if bitand(flags, Regexp::LATIN1) != 0 {
            (*this).encoding = ENCODING_LATIN1;
        }
        (*this).max_mem = max_mem;
        if max_mem <= 0 {
            (*this).max_ninst = 100000; // more than enough
        } else if max_mem as usize <= size_of::<Prog>() {
            // No room for anything.
            (*this).max_ninst = 0;
        } else {
            let mut m = ((max_mem as usize).wrapping_sub(size_of::<Prog>()) / size_of::<ProgInst>()) as isize;
            // Limit instruction count so that inst->id() fits nicely in an int.
            // SparseArray also assumes that the indices (inst->id()) are ints.
            // The call to walk_exponential uses 2*max_ninst below,
            // and other places in the code use 2 or 3 * prog->size().
            // Limiting to 2^24 should avoid overflow in those places.
            // (The point of allowing more than 32 bits of memory is to
            // have plenty of room for the DFA states, not to use it up
            // on the program.)
            if m >= (1i32 << 24) as isize {
                m = (1i32 << 24) as isize;
            }
            // Inst imposes its own limit (currently bigger than 2^24 but be safe).
            if m > ProgInst::MAX_INST as isize {
                m = ProgInst::MAX_INST as isize;
            }
            (*this).max_ninst = m as i32;
        }
        (*this).anchor = anchor;
    }

    /// Compiles Regexp to a new Prog.
    /// Caller is responsible for deleting Prog when finished with it.
    /// If reversed is true, compiles for walking over the input
    /// string backward (reverses all concatenations).
    /// Compiles re, returning program.
    /// Caller is responsible for deleting prog.
    /// If reversed is true, compiles a program that expects
    /// to run over the input string backward (reverses all concatenations).
    /// The reversed flag is also recorded in the returned program.
    pub unsafe fn compile(re: *mut Regexp, reversed: bool, max_mem: isize) -> *mut Prog {
        rt::object!(c = Self::construct());
        // unused
        Self::setup(c, Regexp::parse_flags(re), max_mem, RE2Anchor::UNANCHORED);
        (*c).reversed = reversed;
        // Simplify to remove things like counted repetitions
        // and character classes like \d.
        let mut sre = Regexp::simplify(re);
        if sre.is_null() {
            return std::ptr::null_mut::<Prog>();
        }
        // Record whether prog is anchored, removing the anchors.
        // (They get in the way of other optimizations.)
        let is_anchor_start = self::is_anchor_start(&raw mut sre, 0);
        let is_anchor_end = self::is_anchor_end(&raw mut sre, 0);
        // Generate fragment for entire regexp.
        let mut all = RegexpWalker::<Frag>::walk_exponential(
            c as *mut RegexpWalker<Frag>,
            sre,
            Frag::new(),
            2i32.wrapping_mul((*c).max_ninst),
        );
        Regexp::decref(sre);
        if (*c).failed {
            return std::ptr::null_mut::<Prog>();
        }
        // Success!  Finish by putting Match node at end, and record start.
        // Turn off c.reversed (if it is set) to force the remaining concatenations
        // to behave normally.
        (*c).reversed = false;
        all = Self::cat(c, all, Self::match_(c, 0));
        Prog::set_reversed((*c).prog, reversed);
        if Prog::reversed((*c).prog) {
            Prog::set_anchor_start((*c).prog, is_anchor_end);
            Prog::set_anchor_end((*c).prog, is_anchor_start);
        } else {
            Prog::set_anchor_start((*c).prog, is_anchor_start);
            Prog::set_anchor_end((*c).prog, is_anchor_end);
        }
        Prog::set_start((*c).prog, all.begin as i32);
        if !Prog::anchor_start((*c).prog) {
            // Also create unanchored version, which starts with a .*? loop.
            all = Self::cat(c, Self::dot_star(c), all);
        }
        Prog::set_start_unanchored((*c).prog, all.begin as i32);
        // Hand ownership of prog to caller.
        Self::finish(c, re)
    }

    pub unsafe fn finish(this: *mut Self, re: *mut Regexp) -> *mut Prog {
        if (*this).failed {
            return std::ptr::null_mut::<Prog>();
        }
        if Prog::start((*this).prog) == 0 && Prog::start_unanchored((*this).prog) == 0 {
            // No possible matches; keep Fail instruction only.
            (*this).ninst = 1;
        }
        // Hand off the array to Prog.
        PODArray::<ProgInst>::assign_move(&raw mut (*(*this).prog).inst, &raw mut (*this).inst);
        (*(*this).prog).size = (*this).ninst;
        Prog::optimize((*this).prog);
        Prog::flatten((*this).prog);
        Prog::compute_byte_map((*this).prog);
        if !Prog::reversed((*this).prog) {
            rt::scoped!(string, prefix = string::new());
            let mut prefix_foldcase = false;
            if Regexp::required_prefix_for_accel(re, &raw mut prefix, &raw mut prefix_foldcase) {
                Prog::configure_prefix_accel((*this).prog, &raw const prefix, prefix_foldcase);
            }
        }
        // Record remaining memory for DFA.
        if (*this).max_mem <= 0 {
            Prog::set_dfa_mem((*this).prog, (1i32 << 20) as isize);
        } else {
            let mut m = (*this).max_mem.wrapping_sub(size_of::<Prog>() as isize);
            m = m.wrapping_sub(((*(*this).prog).size as isize).wrapping_mul(size_of::<ProgInst>() as isize)); // account for inst
            if Prog::can_bit_state((*this).prog) {
                m = m.wrapping_sub(((*(*this).prog).size as isize).wrapping_mul(size_of::<u16>() as isize)); // account for list_heads
            }
            if m < 0 {
                m = 0;
            }
            Prog::set_dfa_mem((*this).prog, m);
        }
        let p = (*this).prog;
        (*this).prog = std::ptr::null_mut::<Prog>();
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
    pub unsafe fn compile_to_prog(this: *mut Self, max_mem: isize) -> *mut Prog {
        Compiler::compile(this, false, max_mem)
    }

    pub unsafe fn compile_to_reverse_prog(this: *mut Self, max_mem: isize) -> *mut Prog {
        Compiler::compile(this, true, max_mem)
    }
}

impl Compiler {
    /// Returns .* where dot = any byte
    pub unsafe fn dot_star(this: *mut Self) -> Frag { Self::star(this, Self::byte_range(this, 0, 0xff, false), true) }

    /// Compiles alternation of all the re to a new Prog.
    /// Each re has a match with an id equal to its index in the vector.
    /// Compiles RE set to Prog.
    pub unsafe fn compile_set(re: *mut Regexp, anchor: RE2Anchor, max_mem: isize) -> *mut Prog {
        rt::object!(c = Self::construct());
        Self::setup(c, Regexp::parse_flags(re), max_mem, anchor);
        let sre = Regexp::simplify(re);
        if sre.is_null() {
            return std::ptr::null_mut::<Prog>();
        }
        let mut all = RegexpWalker::<Frag>::walk_exponential(
            c as *mut RegexpWalker<Frag>,
            sre,
            Frag::new(),
            2i32.wrapping_mul((*c).max_ninst),
        );
        Regexp::decref(sre);
        if (*c).failed {
            return std::ptr::null_mut::<Prog>();
        }
        Prog::set_anchor_start((*c).prog, true);
        Prog::set_anchor_end((*c).prog, true);
        if matches!(anchor, RE2Anchor::UNANCHORED) {
            // Prepend .* or else the expression will effectively be anchored.
            // Complemented by the ANCHOR_BOTH case in post_visit().
            all = Self::cat(c, Self::dot_star(c), all);
        }
        Prog::set_start((*c).prog, all.begin as i32);
        Prog::set_start_unanchored((*c).prog, all.begin as i32);
        let prog = Self::finish(c, re);
        if prog.is_null() {
            return std::ptr::null_mut::<Prog>();
        }
        // Make sure DFA has enough memory to operate,
        // since we're not going to fall back to the NFA.
        let mut dfa_failed = false;
        let sp = string_view::of(c"hello, world");
        Prog::search_dfa(
            prog,
            sp,
            sp,
            ProgAnchor::Anchored,
            ProgMatchKind::ManyMatch,
            std::ptr::null_mut::<string_view>(),
            &raw mut dfa_failed,
            std::ptr::null_mut::<SparseSet>(),
        );
        if dfa_failed {
            if !prog.is_null() {
                Prog::destroy(prog);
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
    pub unsafe fn compile_set(re: *mut Regexp, anchor: RE2Anchor, max_mem: isize) -> *mut Self {
        Compiler::compile_set(re, anchor, max_mem)
    }
}
