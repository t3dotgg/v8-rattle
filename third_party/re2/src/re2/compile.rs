// Copyright 2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/compile.cc

use std::ptr;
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
    RawHashSetConstIteratorUsize, RawHashSetIteratorUsizeFlatHashMapPolicyI32, ne_2, ne_const_iterator_2,
    raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    EMPTY_BEGIN_LINE, EMPTY_BEGIN_TEXT, EMPTY_END_LINE, EMPTY_END_TEXT, EMPTY_NON_WORD_BOUNDARY, EMPTY_WORD_BOUNDARY,
    EmptyOp, InstOp, Prog, ProgAnchor, ProgInst, ProgMatchKind,
};
use crate::third_party::re2::src::re2::re2::RE2Anchor;
use crate::third_party::re2::src::re2::regexp::{
    ParseFlags, REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT,
    REGEXP_CAPTURE, REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE, REGEXP_END_TEXT,
    REGEXP_HAVE_MATCH, REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS,
    REGEXP_QUEST, REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, bitand,
};
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{RUNEMAX, RUNESELF, UT_FMAX};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn patch(inst0: Ptr<ProgInst>, mut l: Self, p: u32) {
        while l.head != 0 {
            let ip = inst0.offset((l.head >> 1) as isize);
            if (l.head & 1) != 0 {
                l.head = ip.out1() as u32;
                ip.m().out1 = p;
            } else {
                l.head = ip.out() as u32;
                ip.set_out(p as i32);
            }
        }
    }

    /// Appends two patch lists and returns result.
    #[inline]
    pub unsafe fn append(inst0: Ptr<ProgInst>, l1: Self, l2: Self) -> Self {
        if l1.head == 0 {
            return l2;
        }
        if l2.head == 0 {
            return l1;
        }
        let ip = inst0.offset((l1.tail >> 1) as isize);
        if (l1.tail & 1) != 0 {
            ip.m().out1 = l2.head;
        } else {
            ip.set_out(l2.head as i32);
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
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().begin = other.begin;
        self.m().end = other.end;
        self.m().nullable = other.nullable;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().begin = other.begin;
        self.m().end = other.end;
        self.m().nullable = other.nullable;
        self.p()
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
    pub prog: Ptr<Prog>,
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

rt::derives!(Compiler, base: RegexpWalker<Frag>);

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
    unsafe fn destroy(this: *mut Compiler) { Compiler::destroy(&*this) }
}

pub static COMPILER_VTABLE: rt::Const<(rt::VTable<CompilerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5) },
        copy: |p0, p1| unsafe { (*p0).copy(p1) },
        short_visit: |p0, p1, p2| unsafe { (*p0).short_visit(Ptr::new(p1), p2) },
    },
},));

impl Compiler {
    pub unsafe fn construct(&self) {
        RegexpWalker::<Frag>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(COMPILER_VTABLE));
        self.m().inst = PODArray::<ProgInst>::new();
        self.m().rune_cache = FlatHashMapI32Usize::new();
        self.m().rune_range = Frag::new();
        let p = rt::operator_new(size_of::<Prog>()).cast::<Prog>();
        p.construct();
        self.m().prog = p;
        self.m().failed = false;
        self.m().encoding = ENCODING_UTF8;
        self.m().reversed = false;
        self.m().ninst = 0;
        self.m().max_ninst = 1; // make alloc_inst for fail instruction okay
        self.m().max_mem = 0;
        let fail = self.alloc_inst(1);
        self.inst.index(fail).init_fail();
        self.m().max_ninst = 0; // Caller must change
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COMPILER_VTABLE));
        if !self.prog.is_null() {
            self.prog.destroy();
            rt::operator_delete(self.prog.cast::<rt::c_void>());
        }
        self.rune_cache.destroy::<16>();
        self.inst.destroy();
        RegexpWalker::<Frag>::destroy(self);
    }

    /// Adds n instructions to the program.
    /// Returns the index of the first one.
    /// Returns -1 if no more instructions are available.
    pub unsafe fn alloc_inst(&self, n: i32) -> i32 {
        if self.failed || self.ninst.wrapping_add(n) > self.max_ninst {
            self.m().failed = true;
            return -1;
        }
        if self.ninst.wrapping_add(n) > self.inst.size() {
            let mut cap = self.inst.size();
            if cap == 0 {
                cap = 8;
            }
            while self.ninst.wrapping_add(n) > cap {
                cap = cap.wrapping_mul(2);
            }
            rt::scoped!(PODArray<ProgInst>, inst = PODArray::<ProgInst>::with_len(cap));
            if !self.inst.data().is_null() {
                rt::memmove(
                    inst.data().cast::<rt::c_void>(),
                    self.inst.data().cast::<rt::c_void>(),
                    (self.ninst as usize).wrapping_mul(size_of::<ProgInst>()),
                );
            }
            rt::memset(
                inst.data().offset(self.ninst as isize).cast::<rt::c_void>(),
                0i32,
                (cap.wrapping_sub(self.ninst) as usize).wrapping_mul(size_of::<ProgInst>()),
            );
            self.inst.assign_move(inst.p());
        }
        let id = self.ninst;
        self.m().ninst = self.ninst.wrapping_add(n);
        id
    }

    // These routines are somewhat hard to visualize in text --
    // see http://swtch.com/~rsc/regexp/regexp1.html for
    // pictures explaining what is going on here.

    /// Returns a fragment that can't match anything.
    /// Returns an unmatchable fragment.
    pub unsafe fn no_match(&self) -> Frag { Frag::new() }
}

/// Is a an unmatchable fragment?
pub unsafe fn is_no_match(a: Frag) -> bool { a.begin == 0 }

impl Compiler {
    /// Given fragments a and b, returns ab; a|b
    /// Given fragments a and b, returns fragment for ab.
    pub unsafe fn cat(&self, a: Frag, b: Frag) -> Frag {
        if is_no_match(a) || is_no_match(b) {
            return self.no_match();
        }
        // Elide no-op.
        let begin = self.inst.index(a.begin as i32);
        if matches!(begin.opcode(), InstOp::InstNop) && a.end.head == a.begin << 1 && begin.out() == 0 {
            // in case refs to a somewhere
            PatchList::patch(self.inst.data(), a.end, b.begin);
            return b;
        }
        // To run backward over string, reverse all concatenations.
        if self.reversed {
            PatchList::patch(self.inst.data(), b.end, a.begin);
            return Frag::with_begin(b.begin, a.end, b.nullable && a.nullable);
        }
        PatchList::patch(self.inst.data(), a.end, b.begin);
        Frag::with_begin(a.begin, b.end, a.nullable && b.nullable)
    }

    /// Given fragments for a and b, returns fragment for a|b.
    pub unsafe fn alt(&self, a: Frag, b: Frag) -> Frag {
        // Special case for convenience in loops.
        if is_no_match(a) {
            return b;
        }
        if is_no_match(b) {
            return a;
        }
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        self.inst.index(id).init_alt(a.begin, b.begin);
        Frag::with_begin(id as u32, PatchList::append(self.inst.data(), a.end, b.end), a.nullable || b.nullable)
    }

    // When capturing submatches in like-Perl mode, a kOpAlt Inst
    // treats out as the first choice, out1 as the second.
    //
    // For *, +, and ?, if out causes another repetition,
    // then the operator is greedy.  If out1 is the repetition
    // (and out moves forward), then the operator is non-greedy.

    /// Given fragment a, returns a+ or a+?; a* or a*?; a? or a??
    /// Given a fragment for a, returns a fragment for a+ or a+? (if nongreedy)
    pub unsafe fn plus(&self, a: Frag, nongreedy: bool) -> Frag {
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        let pl: PatchList = if nongreedy {
            self.inst.index(id).init_alt(0, a.begin);
            PatchList::mk((id << 1) as u32)
        } else {
            self.inst.index(id).init_alt(a.begin, 0);
            PatchList::mk(((id << 1) | 1) as u32)
        };
        PatchList::patch(self.inst.data(), a.end, id as u32);
        Frag::with_begin(a.begin, pl, a.nullable)
    }

    /// Given a fragment for a, returns a fragment for a* or a*? (if nongreedy)
    pub unsafe fn star(&self, a: Frag, nongreedy: bool) -> Frag {
        // When the subexpression is nullable, one Alt isn't enough to guarantee
        // correct priority ordering within the transitive closure. The simplest
        // solution is to handle it as (a+)? instead, which adds the second Alt.
        if a.nullable {
            return self.quest(self.plus(a, nongreedy), nongreedy);
        }
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        let pl: PatchList = if nongreedy {
            self.inst.index(id).init_alt(0, a.begin);
            PatchList::mk((id << 1) as u32)
        } else {
            self.inst.index(id).init_alt(a.begin, 0);
            PatchList::mk(((id << 1) | 1) as u32)
        };
        PatchList::patch(self.inst.data(), a.end, id as u32);
        Frag::with_begin(id as u32, pl, true)
    }

    /// Given a fragment for a, returns a fragment for a? or a?? (if nongreedy)
    pub unsafe fn quest(&self, a: Frag, nongreedy: bool) -> Frag {
        if is_no_match(a) {
            return self.nop();
        }
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        let pl: PatchList = if nongreedy {
            self.inst.index(id).init_alt(0, a.begin);
            PatchList::mk((id << 1) as u32)
        } else {
            self.inst.index(id).init_alt(a.begin, 0);
            PatchList::mk(((id << 1) | 1) as u32)
        };
        Frag::with_begin(id as u32, PatchList::append(self.inst.data(), pl, a.end), true)
    }

    /// Returns a fragment matching the byte range lo-hi.
    /// Returns a fragment for the byte range lo-hi.
    pub unsafe fn byte_range(&self, lo: i32, hi: i32, foldcase: bool) -> Frag {
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        self.inst.index(id).init_byte_range(lo, hi, foldcase as i32, 0);
        Frag::with_begin(id as u32, PatchList::mk((id << 1) as u32), false)
    }

    /// Returns a no-op fragment.
    /// Returns a no-op fragment.  Sometimes unavoidable.
    pub unsafe fn nop(&self) -> Frag {
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        self.inst.index(id).init_nop(0);
        Frag::with_begin(id as u32, PatchList::mk((id << 1) as u32), true)
    }

    /// Returns a fragment that matches the empty string.
    /// Returns a fragment that signals a match.
    pub unsafe fn match_(&self, match_id: i32) -> Frag {
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        self.inst.index(id).init_match(match_id);
        Frag::with_begin(id as u32, NULL_PATCH_LIST, false)
    }

    /// Returns a fragment matching an empty-width special op.
    /// Returns a fragment matching a particular empty-width op (like ^ or $)
    pub unsafe fn empty_width(&self, empty: EmptyOp) -> Frag {
        let id = self.alloc_inst(1);
        if id < 0 {
            return self.no_match();
        }
        self.inst.index(id).init_empty_width(empty, 0);
        Frag::with_begin(id as u32, PatchList::mk((id << 1) as u32), true)
    }

    /// Given fragment a, returns (a) capturing as \n.
    /// Given a fragment a, returns a fragment with capturing parens around a.
    pub unsafe fn capture(&self, a: Frag, n: i32) -> Frag {
        if is_no_match(a) {
            return self.no_match();
        }
        let id = self.alloc_inst(2);
        if id < 0 {
            return self.no_match();
        }
        self.inst.index(id).init_capture(2i32.wrapping_mul(n), a.begin);
        self.inst.index(id.wrapping_add(1)).init_capture(2i32.wrapping_mul(n).wrapping_add(1), 0);
        PatchList::patch(self.inst.data(), a.end, id.wrapping_add(1) as u32);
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
    pub unsafe fn begin_range(&self) {
        raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::clear::<false, 16, 8>(&self.rune_cache);
        self.m().rune_range.begin = 0;
        self.m().rune_range.end = NULL_PATCH_LIST;
    }

    /// New suffix that matches the byte range lo-hi, then goes to next.
    pub unsafe fn uncached_rune_byte_suffix(&self, lo: u8, hi: u8, foldcase: bool, next: i32) -> i32 {
        let f = self.byte_range(lo as i32, hi as i32, foldcase);
        if next != 0 {
            PatchList::patch(self.inst.data(), f.end, next as u32);
        } else {
            self.m().rune_range.end = PatchList::append(self.inst.data(), self.rune_range.end, f.end);
        }
        f.begin as i32
    }
}

pub unsafe fn make_rune_cache_key(lo: u8, hi: u8, foldcase: bool, next: i32) -> usize {
    ((next as usize) << 17) | ((lo as usize) << 9) | ((hi as usize) << 1) | foldcase as usize
}

impl Compiler {
    pub unsafe fn cached_rune_byte_suffix(&self, lo: u8, hi: u8, foldcase: bool, next: i32) -> i32 {
        let key = make_rune_cache_key(lo, hi, foldcase, next);
        let it = RawHashSetConstIteratorUsize::new(raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::find_mut::<
            usize,
            map_slot_type<usize, i32>,
            Hash<usize>,
        >(&self.rune_cache, key.p()));
        if ne_const_iterator_2(
            it.p(),
            Ptr::to(&mut RawHashSetConstIteratorUsize::new(
                raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::end_mut::<map_slot_type<usize, i32>>(&self.rune_cache),
            )),
        ) {
            return it.arrow().second;
        }
        let id = self.uncached_rune_byte_suffix(lo, hi, foldcase, next);
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<usize, i32>>>::index_flat_hash_map_policy::<
            usize,
            i32,
            usize,
            RawHashSetIteratorUsizeFlatHashMapPolicyI32,
        >(&self.rune_cache, key.p())
        .m() = id;
        id
    }

    /// Returns true iff the suffix is cached.
    pub unsafe fn is_cached_rune_byte_suffix(&self, id: i32) -> bool {
        let lo = *self.inst.index(id).lo_value();
        let hi = *self.inst.index(id).hi_value();
        let foldcase = self.inst.index(id).foldcase() != 0;
        let next = self.inst.index(id).out();
        let key = make_rune_cache_key(lo, hi, foldcase, next);
        ne_2(
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::find_mut::<
                usize,
                map_slot_type<usize, i32>,
                Hash<usize>,
            >(&self.rune_cache, key.p())),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::end_mut::<map_slot_type<usize, i32>>(
                &self.rune_cache,
            )),
        )
    }

    /// Adds a suffix to alternation.
    pub unsafe fn add_suffix(&self, id: i32) {
        if self.failed {
            return;
        }
        if self.rune_range.begin == 0 {
            self.m().rune_range.begin = id as u32;
            return;
        }
        if self.encoding == ENCODING_UTF8 {
            // Build a trie in order to reduce fanout.
            self.m().rune_range.begin = self.add_suffix_recursive(self.rune_range.begin as i32, id) as u32;
            return;
        }
        let alt = self.alloc_inst(1);
        if alt < 0 {
            self.m().rune_range.begin = 0;
            return;
        }
        self.inst.index(alt).init_alt(self.rune_range.begin, id as u32);
        self.m().rune_range.begin = alt as u32;
    }

    /// Adds a suffix to the trie starting from the given root node.
    /// Returns zero iff allocating an instruction fails. Otherwise, returns
    /// the current root node, which might be different from what was given.
    pub unsafe fn add_suffix_recursive(&self, mut root: i32, id: i32) -> i32 {
        let f = self.find_byte_range(root, id);
        if is_no_match(f) {
            let alt = self.alloc_inst(1);
            if alt < 0 {
                return 0;
            }
            self.inst.index(alt).init_alt(root as u32, id as u32);
            return alt;
        }
        let mut br: i32 = if f.end.head == 0 {
            root
        } else if (f.end.head & 1) != 0 {
            self.inst.index(f.begin as i32).out1()
        } else {
            self.inst.index(f.begin as i32).out()
        };
        if self.is_cached_rune_byte_suffix(br) {
            // We can't fiddle with cached suffixes, so make a clone of the head.
            let byterange = self.alloc_inst(1);
            if byterange < 0 {
                return 0;
            }
            self.inst.index(byterange).init_byte_range(
                self.inst.index(br).lo(),
                self.inst.index(br).hi(),
                self.inst.index(br).foldcase(),
                self.inst.index(br).out() as u32,
            );
            // Ensure that the parent points to the clone, not to the original.
            // Note that this could leave the head unreachable except via the cache.
            br = byterange;
            if f.end.head == 0 {
                root = br;
            } else if (f.end.head & 1) != 0 {
                self.inst.index(f.begin as i32).m().out1 = br as u32;
            } else {
                self.inst.index(f.begin as i32).set_out(br);
            }
        }
        let mut out = self.inst.index(id).out();
        if !self.is_cached_rune_byte_suffix(id) {
            // The head should be the instruction most recently allocated, so free it
            // instead of leaving it unreachable.
            self.inst.index(id).m().out_opcode = 0;
            self.inst.index(id).m().out1 = 0;
            self.m().ninst = self.ninst.wrapping_sub(1);
        }
        out = self.add_suffix_recursive(self.inst.index(br).out(), out);
        if out == 0 {
            return 0;
        }
        self.inst.index(br).set_out(out);
        root
    }

    /// Compares two ByteRanges and returns true iff they are equal.
    pub unsafe fn byte_range_equal(&self, id1: i32, id2: i32) -> bool {
        self.inst.index(id1).lo() == self.inst.index(id2).lo()
            && self.inst.index(id1).hi() == self.inst.index(id2).hi()
            && self.inst.index(id1).foldcase() == self.inst.index(id2).foldcase()
    }

    /// Finds the trie node for the given suffix. Returns a Frag in order to
    /// distinguish between pointing at the root node directly (end.head == 0)
    /// and pointing at an Alt's out1 or out (end.head&1 == 1 or 0, respectively).
    pub unsafe fn find_byte_range(&self, mut root: i32, id: i32) -> Frag {
        if matches!(self.inst.index(root).opcode(), InstOp::InstByteRange) {
            if self.byte_range_equal(root, id) {
                return Frag::with_begin(root as u32, NULL_PATCH_LIST, false);
            } else {
                return self.no_match();
            }
        }
        while matches!(self.inst.index(root).opcode(), InstOp::InstAlt) {
            let out1 = self.inst.index(root).out1();
            if self.byte_range_equal(out1, id) {
                return Frag::with_begin(root as u32, PatchList::mk(((root << 1) | 1) as u32), false);
            }
            // CharClass is a sorted list of ranges, so if out1 of the root Alt wasn't
            // what we're looking for, then we can stop immediately. Unfortunately, we
            // can't short-circuit the search in reverse mode.
            if !self.reversed {
                return self.no_match();
            }
            let out = self.inst.index(root).out();
            if matches!(self.inst.index(out).opcode(), InstOp::InstAlt) {
                root = out;
            } else if self.byte_range_equal(out, id) {
                return Frag::with_begin(root as u32, PatchList::mk((root << 1) as u32), false);
            } else {
                return self.no_match();
            }
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                619,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<20>(Ptr::new(rt::literal(b"should never happen\0"))));
        }
        self.no_match()
    }

    /// Returns the alternation of all the added suffixes.
    pub unsafe fn end_range(&self) -> Frag { self.rune_range }

    // Converts rune range lo-hi into a fragment that recognizes
    // the bytes that would make up those runes in the current
    // encoding (Latin 1 or UTF-8).
    // This lets the machine work byte-by-byte even when
    // using multibyte encodings.

    /// Adds a fragment matching the rune range lo-hi.
    pub unsafe fn add_rune_range(&self, lo: i32, hi: i32, foldcase: bool) {
        match self.encoding {
            ENCODING_LATIN1 => {
                self.add_rune_range_latin1(lo, hi, foldcase);
            }
            _ => {
                self.add_rune_range_utf8(lo, hi, foldcase);
            }
        }
    }

    pub unsafe fn add_rune_range_latin1(&self, lo: i32, mut hi: i32, foldcase: bool) {
        // Latin-1 is easy: runes *are* bytes.
        if lo > hi || lo > 0xFF {
            return;
        }
        if hi > 0xFF {
            hi = 0xFF;
        }
        self.add_suffix(self.uncached_rune_byte_suffix(lo as u8, hi as u8, foldcase, 0));
    }

    pub unsafe fn add_80_10ffff(&self) {
        // The 80-10FFFF (Runeself-Runemax) rune range occurs frequently enough
        // (for example, for /./ and /[^a-z]/) that it is worth simplifying: by
        // permitting overlong encodings in E0 and F0 sequences and code points
        // over 10FFFF in F4 sequences, the size of the bytecode and the number
        // of equivalence classes are reduced significantly.
        let mut id: i32;
        if self.reversed {
            // Prefix factoring matters, but we don't have to handle it here
            // because the rune range trie logic takes care of that already.
            id = self.uncached_rune_byte_suffix(0xC2, 0xDF, false, 0);
            id = self.uncached_rune_byte_suffix(0x80, 0xBF, false, id);
            self.add_suffix(id);
            id = self.uncached_rune_byte_suffix(0xE0, 0xEF, false, 0);
            id = self.uncached_rune_byte_suffix(0x80, 0xBF, false, id);
            id = self.uncached_rune_byte_suffix(0x80, 0xBF, false, id);
            self.add_suffix(id);
            id = self.uncached_rune_byte_suffix(0xF0, 0xF4, false, 0);
            id = self.uncached_rune_byte_suffix(0x80, 0xBF, false, id);
            id = self.uncached_rune_byte_suffix(0x80, 0xBF, false, id);
            id = self.uncached_rune_byte_suffix(0x80, 0xBF, false, id);
            self.add_suffix(id);
        } else {
            // Suffix factoring matters - and we do have to handle it here.
            let cont1 = self.uncached_rune_byte_suffix(0x80, 0xBF, false, 0);
            id = self.uncached_rune_byte_suffix(0xC2, 0xDF, false, cont1);
            self.add_suffix(id);
            let cont2 = self.uncached_rune_byte_suffix(0x80, 0xBF, false, cont1);
            id = self.uncached_rune_byte_suffix(0xE0, 0xEF, false, cont2);
            self.add_suffix(id);
            let cont3 = self.uncached_rune_byte_suffix(0x80, 0xBF, false, cont2);
            id = self.uncached_rune_byte_suffix(0xF0, 0xF4, false, cont3);
            self.add_suffix(id);
        }
    }

    pub unsafe fn add_rune_range_utf8(&self, mut lo: i32, mut hi: i32, foldcase: bool) {
        if lo > hi {
            return;
        }
        // Pick off 80-10FFFF as a common special case.
        if lo == 0x80 && hi == 0x10ffff {
            self.add_80_10ffff();
            return;
        }
        // Split range into same-length sized ranges.
        for i in 1..UT_FMAX as i32 {
            let max = max_rune(i);
            if lo <= max && max < hi {
                self.add_rune_range_utf8(lo, max, foldcase);
                self.add_rune_range_utf8(max + 1, hi, foldcase);
                return;
            }
        }
        // ASCII range is always a special case.
        if hi < RUNESELF as i32 {
            self.add_suffix(self.uncached_rune_byte_suffix(lo as u8, hi as u8, foldcase, 0));
            return;
        }
        // Split range into sections that agree on leading bytes.
        for i in 1..UT_FMAX as i32 {
            let m = (1i32.wrapping_shl((6 * i) as u32) - 1) as u32; // last i bytes of a UTF-8 sequence
            if (lo as u32 & !m) != (hi as u32 & !m) {
                if (lo as u32 & m) != 0 {
                    self.add_rune_range_utf8(lo, lo | m as i32, foldcase);
                    self.add_rune_range_utf8((lo | m as i32).wrapping_add(1), hi, foldcase);
                    return;
                }
                if (hi as u32 & m) != m {
                    self.add_rune_range_utf8(lo, (hi & !(m as i32)).wrapping_sub(1), foldcase);
                    self.add_rune_range_utf8(hi & !(m as i32), hi, foldcase);
                    return;
                }
            }
        }
        // Finally.  Generate byte matching equivalent for lo-hi.
        let mut ulo = rt::room!([u8; UT_FMAX as usize]);
        let mut uhi = rt::room!([u8; UT_FMAX as usize]);
        let n = runetochar(ulo.p().cast(), lo.p());
        runetochar(uhi.p().cast(), hi.p());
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
        if self.reversed {
            for i in 0..n {
                // In reverse UTF-8 mode: cache the leading byte; don't cache the last
                // continuation byte; cache anything else iff it's a single byte (XX-XX).
                if i == 0
                    || (*ulo.p().cast::<u8>().offset(i as isize) == *uhi.p().cast::<u8>().offset(i as isize)
                        && i != n - 1)
                {
                    id = self.cached_rune_byte_suffix(
                        *ulo.p().cast::<u8>().offset(i as isize),
                        *uhi.p().cast::<u8>().offset(i as isize),
                        false,
                        id,
                    );
                } else {
                    id = self.uncached_rune_byte_suffix(
                        *ulo.p().cast::<u8>().offset(i as isize),
                        *uhi.p().cast::<u8>().offset(i as isize),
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
                    || (*ulo.p().cast::<u8>().offset(i as isize) < *uhi.p().cast::<u8>().offset(i as isize) && i != 0)
                {
                    id = self.cached_rune_byte_suffix(
                        *ulo.p().cast::<u8>().offset(i as isize),
                        *uhi.p().cast::<u8>().offset(i as isize),
                        false,
                        id,
                    );
                } else {
                    id = self.uncached_rune_byte_suffix(
                        *ulo.p().cast::<u8>().offset(i as isize),
                        *uhi.p().cast::<u8>().offset(i as isize),
                        false,
                        id,
                    );
                }
                i -= 1;
            }
        }
        self.add_suffix(id);
    }

    /// Should not be called.
    pub unsafe fn copy(&self, arg: Frag) -> Frag {
        // We're using walk_exponential; there should be no copying.
        self.m().failed = true;
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                797,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<23>(Ptr::new(rt::literal(b"Compiler::Copy called!\0"))));
        }
        self.no_match()
    }

    /// Visits a node quickly; called once walk_exponential has
    /// decided to cut this walk short.
    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, p2: Frag) -> Frag {
        self.m().failed = true;
        self.no_match()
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
    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, p2: Frag, stop: Ptr<bool>) -> Frag {
        // Cut off walk if we've already failed.
        if self.failed {
            *stop.m() = true;
        }
        // not used by caller
        Frag::new()
    }

    /// Single rune.
    pub unsafe fn literal(&self, mut r: i32, foldcase: bool) -> Frag {
        match self.encoding {
            ENCODING_LATIN1 => self.byte_range(r, r, foldcase),
            ENCODING_UTF8 => {
                // Make common case fast.
                if r < RUNESELF as i32 {
                    return self.byte_range(r, r, foldcase);
                }
                let mut buf = rt::room!([u8; UT_FMAX as usize]);
                let n = runetochar(buf.p().cast(), r.p());
                let mut f = self.byte_range(buf[0] as i32, buf[0] as i32, false);
                for i in 1..n {
                    f = self.cat(
                        f,
                        self.byte_range(
                            *buf.p().cast::<u8>().offset(i as isize) as i32,
                            *buf.p().cast::<u8>().offset(i as isize) as i32,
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
        &self,
        re: Ptr<Regexp>,
        p2: Frag,
        p3: Frag,
        child_frags: Ptr<Frag>,
        nchild_frags: i32,
    ) -> Frag {
        // If a child failed, don't bother going forward, especially
        // since the child_frags might contain Frags with NULLs in them.
        if self.failed {
            return self.no_match();
        }
        // Given the child fragments, return the fragment for this node.
        match re.op() {
            REGEXP_REPEAT => {
                // Should not see; code at bottom of function will print error
            }
            REGEXP_NO_MATCH => return self.no_match(),
            REGEXP_EMPTY_MATCH => return self.nop(),
            REGEXP_HAVE_MATCH => {
                let mut f = self.match_(re.match_id());
                if matches!(self.anchor, RE2Anchor::ANCHOR_BOTH) {
                    // Append \z or else the subexpression will effectively be unanchored.
                    // Complemented by the UNANCHORED case in compile_set().
                    f = self.cat(self.empty_width(EMPTY_END_TEXT), f);
                }
                return f;
            }
            REGEXP_CONCAT => {
                let mut f = *child_frags.add(0);
                for i in 1..nchild_frags {
                    f = self.cat(f, *child_frags.offset(i as isize));
                }
                return f;
            }
            REGEXP_ALTERNATE => {
                let mut f = *child_frags.add(0);
                for i in 1..nchild_frags {
                    f = self.alt(f, *child_frags.offset(i as isize));
                }
                return f;
            }
            REGEXP_STAR => return self.star(*child_frags.add(0), bitand(re.parse_flags(), Regexp::NON_GREEDY) != 0),
            REGEXP_PLUS => return self.plus(*child_frags.add(0), bitand(re.parse_flags(), Regexp::NON_GREEDY) != 0),
            REGEXP_QUEST => return self.quest(*child_frags.add(0), bitand(re.parse_flags(), Regexp::NON_GREEDY) != 0),
            REGEXP_LITERAL => return self.literal(re.rune(), bitand(re.parse_flags(), Regexp::FOLD_CASE) != 0),
            REGEXP_LITERAL_STRING => {
                // Concatenation of literals.
                if re.nrunes() == 0 {
                    return self.nop();
                }
                let mut f = Frag::new();
                let mut i: i32 = 0;
                while i < re.nrunes() {
                    let f1 =
                        self.literal(*re.runes().offset(i as isize), bitand(re.parse_flags(), Regexp::FOLD_CASE) != 0);
                    if i == 0 {
                        f = f1;
                    } else {
                        f = self.cat(f, f1);
                    }
                    i += 1;
                }
                return f;
            }
            REGEXP_ANY_CHAR => {
                self.begin_range();
                self.add_rune_range(0, RUNEMAX as i32, false);
                return self.end_range();
            }
            REGEXP_ANY_BYTE => return self.byte_range(0, 0xFF, false),
            REGEXP_CHAR_CLASS => {
                let cc = re.cc();
                if cc.empty() {
                    // This can't happen.
                    self.m().failed = true;
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                            924,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<24>(Ptr::new(rt::literal(b"No ranges in char class\0"))),
                        );
                    }
                    return self.no_match();
                }
                // ASCII case-folding optimization: if the char class
                // behaves the same on A-Z as it does on a-z,
                // discard any ranges wholly contained in A-Z
                // and mark the other ranges as foldascii.
                // This reduces the size of a program for
                // (?i)abc from 3 insts per letter to 1 per letter.
                let foldascii = cc.folds_ascii();
                // Character class is just a big OR of the different
                // character ranges in the class.
                self.begin_range();
                let mut i = cc.begin();
                while i != cc.end() {
                    'next: {
                        // ASCII case-folding optimization (see above).
                        if foldascii && b'A' as i32 <= i.lo && i.hi <= b'Z' as i32 {
                            break 'next;
                        }
                        // If this range contains all of A-Za-z or none of it,
                        // the fold flag is unnecessary; don't bother.
                        let mut fold = foldascii;
                        if (i.lo <= b'A' as i32 && b'z' as i32 <= i.hi)
                            || i.hi < b'A' as i32
                            || (b'z' as i32) < i.lo
                            || ((b'Z' as i32) < i.lo && i.hi < b'a' as i32)
                        {
                            fold = false;
                        }
                        self.add_rune_range(i.lo, i.hi, fold);
                    }
                    i = i.add(1);
                }
                return self.end_range();
            }
            REGEXP_CAPTURE => {
                // If this is a non-capturing parenthesis -- (?:foo) --
                // just use the inner expression.
                if re.cap() < 0 {
                    return *child_frags.add(0);
                }
                return self.capture(*child_frags.add(0), re.cap());
            }
            REGEXP_BEGIN_LINE => {
                return self.empty_width(if self.reversed { EMPTY_END_LINE } else { EMPTY_BEGIN_LINE });
            }
            REGEXP_END_LINE => return self.empty_width(if self.reversed { EMPTY_BEGIN_LINE } else { EMPTY_END_LINE }),
            REGEXP_BEGIN_TEXT => {
                return self.empty_width(if self.reversed { EMPTY_END_TEXT } else { EMPTY_BEGIN_TEXT });
            }
            REGEXP_END_TEXT => return self.empty_width(if self.reversed { EMPTY_BEGIN_TEXT } else { EMPTY_END_TEXT }),
            REGEXP_WORD_BOUNDARY => return self.empty_width(EMPTY_WORD_BOUNDARY),
            REGEXP_NO_WORD_BOUNDARY => return self.empty_width(EMPTY_NON_WORD_BOUNDARY),
            _ => {}
        }
        self.m().failed = true;
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/compile.cc".as_ptr(),
                982,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<27>(Ptr::new(rt::literal(b"Missing case in Compiler: \0")))
                    .shl_value_2(Ptr::to(&mut re.op())),
            );
        }
        self.no_match()
    }
}

/// Is this regexp required to start at the beginning of the text?
/// Only approximate; can return false for complicated regexps like (\Aa|\Ab),
/// but handles (\A(a|b)).  Could use the Walker to write a more exact one.
pub unsafe fn is_anchor_start(pre: Ptr<Ptr<Regexp>>, depth: i32) -> bool {
    let re = *pre;
    let mut sub = Ptr::<Regexp>::null();
    // The depth limit makes sure that we don't overflow
    // the stack on a deeply nested regexp.  As the comment
    // above says, is_anchor_start is conservative, so returning
    // a false negative is okay.  The exact limit is somewhat arbitrary.
    if re.is_null() || depth >= 4 {
        return false;
    }
    match re.op() {
        REGEXP_CONCAT => {
            if re.nsub() > 0 {
                sub = (*(*re).sub().add(0)).incref();
                if is_anchor_start(sub.p(), depth + 1) {
                    rt::scoped!(PODArray<Ptr<Regexp>>, subcopy = PODArray::<Ptr<Regexp>>::with_len(re.nsub()));
                    *subcopy.index(0).m() = sub; // already have reference
                    let mut i: i32 = 1;
                    while i < re.nsub() {
                        *subcopy.index(i).m() = (*(*re).sub().offset(i as isize)).incref();
                        i += 1;
                    }
                    *pre.m() = Regexp::concat(subcopy.data(), re.nsub(), re.parse_flags());
                    re.decref();
                    return true;
                }
                sub.decref();
            }
        }
        REGEXP_CAPTURE => {
            sub = (*(*re).sub().add(0)).incref();
            if is_anchor_start(sub.p(), depth + 1) {
                *pre.m() = Regexp::capture(sub, re.parse_flags(), re.cap());
                re.decref();
                return true;
            }
            sub.decref();
        }
        REGEXP_BEGIN_TEXT => {
            *pre.m() = Regexp::literal_string(Ptr::null(), 0, re.parse_flags());
            re.decref();
            return true;
        }
        _ => {}
    }
    false
}

/// Is this regexp required to start at the end of the text?
/// Only approximate; can return false for complicated regexps like (a\z|b\z),
/// but handles ((a|b)\z).  Could use the Walker to write a more exact one.
pub unsafe fn is_anchor_end(pre: Ptr<Ptr<Regexp>>, depth: i32) -> bool {
    let re = *pre;
    let mut sub = Ptr::<Regexp>::null();
    // The depth limit makes sure that we don't overflow
    // the stack on a deeply nested regexp.  As the comment
    // above says, is_anchor_end is conservative, so returning
    // a false negative is okay.  The exact limit is somewhat arbitrary.
    if re.is_null() || depth >= 4 {
        return false;
    }
    match re.op() {
        REGEXP_CONCAT => {
            if re.nsub() > 0 {
                sub = (*(*re).sub().offset(re.nsub().wrapping_sub(1) as isize)).incref();
                if is_anchor_end(sub.p(), depth + 1) {
                    rt::scoped!(PODArray<Ptr<Regexp>>, subcopy = PODArray::<Ptr<Regexp>>::with_len(re.nsub()));
                    *subcopy.index(re.nsub().wrapping_sub(1)).m() = sub; // already have reference
                    let mut i: i32 = 0;
                    while i < re.nsub().wrapping_sub(1) {
                        *subcopy.index(i).m() = (*(*re).sub().offset(i as isize)).incref();
                        i += 1;
                    }
                    *pre.m() = Regexp::concat(subcopy.data(), re.nsub(), re.parse_flags());
                    re.decref();
                    return true;
                }
                sub.decref();
            }
        }
        REGEXP_CAPTURE => {
            sub = (*(*re).sub().add(0)).incref();
            if is_anchor_end(sub.p(), depth + 1) {
                *pre.m() = Regexp::capture(sub, re.parse_flags(), re.cap());
                re.decref();
                return true;
            }
            sub.decref();
        }
        REGEXP_END_TEXT => {
            *pre.m() = Regexp::literal_string(Ptr::null(), 0, re.parse_flags());
            re.decref();
            return true;
        }
        _ => {}
    }
    false
}

impl Compiler {
    pub unsafe fn setup(&self, flags: ParseFlags, max_mem: isize, anchor: RE2Anchor) {
        if bitand(flags, Regexp::LATIN1) != 0 {
            self.m().encoding = ENCODING_LATIN1;
        }
        self.m().max_mem = max_mem;
        if max_mem <= 0 {
            self.m().max_ninst = 100000; // more than enough
        } else if max_mem as usize <= size_of::<Prog>() {
            // No room for anything.
            self.m().max_ninst = 0;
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
            self.m().max_ninst = m as i32;
        }
        self.m().anchor = anchor;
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
    pub unsafe fn compile(re: Ptr<Regexp>, reversed: bool, max_mem: isize) -> Ptr<Prog> {
        rt::object!(c = Self::construct());
        // unused
        c.setup(re.parse_flags(), max_mem, RE2Anchor::UNANCHORED);
        c.m().reversed = reversed;
        // Simplify to remove things like counted repetitions
        // and character classes like \d.
        let mut sre = re.simplify();
        if sre.is_null() {
            return Ptr::null();
        }
        // Record whether prog is anchored, removing the anchors.
        // (They get in the way of other optimizations.)
        let is_anchor_start = self::is_anchor_start(sre.p(), 0);
        let is_anchor_end = self::is_anchor_end(sre.p(), 0);
        // Generate fragment for entire regexp.
        let mut all = c.walk_exponential(sre, Frag::new(), 2i32.wrapping_mul(c.max_ninst));
        sre.decref();
        if c.failed {
            return Ptr::null();
        }
        // Success!  Finish by putting Match node at end, and record start.
        // Turn off c.reversed (if it is set) to force the remaining concatenations
        // to behave normally.
        c.m().reversed = false;
        all = c.cat(all, c.match_(0));
        c.prog.set_reversed(reversed);
        if c.prog.reversed() {
            c.prog.set_anchor_start(is_anchor_end);
            c.prog.set_anchor_end(is_anchor_start);
        } else {
            c.prog.set_anchor_start(is_anchor_start);
            c.prog.set_anchor_end(is_anchor_end);
        }
        c.prog.set_start(all.begin as i32);
        if !c.prog.anchor_start() {
            // Also create unanchored version, which starts with a .*? loop.
            all = c.cat(c.dot_star(), all);
        }
        c.prog.set_start_unanchored(all.begin as i32);
        // Hand ownership of prog to caller.
        c.finish(re)
    }

    pub unsafe fn finish(&self, re: Ptr<Regexp>) -> Ptr<Prog> {
        if self.failed {
            return Ptr::null();
        }
        if self.prog.start() == 0 && self.prog.start_unanchored() == 0 {
            // No possible matches; keep Fail instruction only.
            self.m().ninst = 1;
        }
        // Hand off the array to Prog.
        self.prog.inst.assign_move(self.inst.p());
        self.prog.m().size = self.ninst;
        self.prog.optimize();
        self.prog.flatten();
        self.prog.compute_byte_map();
        if !self.prog.reversed() {
            rt::scoped!(string, prefix = string::new());
            let mut prefix_foldcase = false;
            if re.required_prefix_for_accel(prefix.p(), prefix_foldcase.p()) {
                self.prog.configure_prefix_accel(prefix.p(), prefix_foldcase);
            }
        }
        // Record remaining memory for DFA.
        if self.max_mem <= 0 {
            self.prog.set_dfa_mem((1i32 << 20) as isize);
        } else {
            let mut m = self.max_mem.wrapping_sub(size_of::<Prog>() as isize);
            m = m.wrapping_sub((self.prog.size as isize).wrapping_mul(size_of::<ProgInst>() as isize)); // account for inst
            if self.prog.can_bit_state() {
                m = m.wrapping_sub((self.prog.size as isize).wrapping_mul(size_of::<u16>() as isize)); // account for list_heads
            }
            if m < 0 {
                m = 0;
            }
            self.prog.set_dfa_mem(m);
        }
        let p = self.prog;
        self.m().prog = Ptr::null();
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
    pub unsafe fn compile_to_prog(&self, max_mem: isize) -> Ptr<Prog> { Compiler::compile(self.p(), false, max_mem) }

    pub unsafe fn compile_to_reverse_prog(&self, max_mem: isize) -> Ptr<Prog> {
        Compiler::compile(self.p(), true, max_mem)
    }
}

impl Compiler {
    /// Returns .* where dot = any byte
    pub unsafe fn dot_star(&self) -> Frag { self.star(self.byte_range(0, 0xff, false), true) }

    /// Compiles alternation of all the re to a new Prog.
    /// Each re has a match with an id equal to its index in the vector.
    /// Compiles RE set to Prog.
    pub unsafe fn compile_set(re: Ptr<Regexp>, anchor: RE2Anchor, max_mem: isize) -> Ptr<Prog> {
        rt::object!(c = Self::construct());
        c.setup(re.parse_flags(), max_mem, anchor);
        let sre = re.simplify();
        if sre.is_null() {
            return Ptr::null();
        }
        let mut all = c.walk_exponential(sre, Frag::new(), 2i32.wrapping_mul(c.max_ninst));
        sre.decref();
        if c.failed {
            return Ptr::null();
        }
        c.prog.set_anchor_start(true);
        c.prog.set_anchor_end(true);
        if matches!(anchor, RE2Anchor::UNANCHORED) {
            // Prepend .* or else the expression will effectively be anchored.
            // Complemented by the ANCHOR_BOTH case in post_visit().
            all = c.cat(c.dot_star(), all);
        }
        c.prog.set_start(all.begin as i32);
        c.prog.set_start_unanchored(all.begin as i32);
        let prog = c.finish(re);
        if prog.is_null() {
            return Ptr::null();
        }
        // Make sure DFA has enough memory to operate,
        // since we're not going to fall back to the NFA.
        let mut dfa_failed = false;
        let sp = string_view::of(c"hello, world");
        prog.search_dfa(
            sp,
            sp,
            ProgAnchor::Anchored,
            ProgMatchKind::ManyMatch,
            Ptr::null(),
            dfa_failed.p(),
            Ptr::null(),
        );
        if dfa_failed {
            if !prog.is_null() {
                prog.destroy();
                rt::operator_delete(prog.cast::<rt::c_void>());
            }
            return Ptr::null();
        }
        prog
    }
}

impl Prog {
    /// Compiles a collection of regexps to Prog.  Each regexp will have
    /// its own Match instruction recording the index in the output vector.
    pub unsafe fn compile_set(re: Ptr<Regexp>, anchor: RE2Anchor, max_mem: isize) -> Ptr<Self> {
        Compiler::compile_set(re, anchor, max_mem)
    }
}
