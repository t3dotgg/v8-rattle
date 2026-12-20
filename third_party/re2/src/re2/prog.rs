// Copyright 2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prog.cc, third_party/re2/src/re2/prog.h

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_const_pair_i32_i32_ptr, op_eq_194};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_Inst, vector_i32, vector_pair_i32_i32, vector_vector_i32};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, memchr_void_ptr_i32_usize_a01e3};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::once_flag;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_262148_655355_a093, FormatSpecTemplate_655355_655355_655355,
    str_format_internal_FormatSpecTemplate_19611, str_format_internal_FormatSpecTemplate_9b98b,
};
use crate::test_::unittests::copies::lib::__algorithm::find_if::find_if_b51f;
use crate::test_::unittests::copies::lib::__algorithm::sort::{sort_IndexValue_ptr_fn, sort___wrap_iter_i8_ptr};
use crate::test_::unittests::copies::lib::__algorithm::unique::unique___wrap_iter_i8_ptr;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    StrFormat, StrFormat_const_i8_ptr_u8_u8_i32_i32, StrFormat_i32, StrFormat_i32_i32, StrFormat_i32_i32_i32,
    StrFormat_i32_string, StrFormat_i32_u32,
};
use crate::third_party::re2::src::re2::bitmap256::Bitmap256;
use crate::third_party::re2::src::re2::dfa::DFA;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::sparse_array::{SparseArray, SparseArray_IndexValue};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;

impl Prog_Inst {
    // Compiled regular expression representation.
    // Tested by compile_test.cc

    // Constructors per Inst opcode

    /// Constructors per opcode
    pub unsafe fn InitAlt(this: *mut Self, out: u32, out1: u32) {
        Self::set_out_opcode(this, out as i32, kInstAlt);
        (*this).out1_ = out1;
    }

    pub unsafe fn InitByteRange(this: *mut Self, lo: i32, hi: i32, foldcase: i32, out: u32) {
        Self::set_out_opcode(this, out as i32, kInstByteRange);
        *(*this).lo_() = (lo & 0xFF) as u8;
        *(*this).hi_() = (hi & 0xFF) as u8;
        *(*this).hint_foldcase_() = (foldcase & 1) as u16;
    }

    pub unsafe fn InitCapture(this: *mut Self, cap: i32, out: u32) {
        Self::set_out_opcode(this, out as i32, kInstCapture);
        *(*this).cap_() = cap;
    }

    pub unsafe fn InitEmptyWidth(this: *mut Self, empty: EmptyOp, out: u32) {
        Self::set_out_opcode(this, out as i32, kInstEmptyWidth);
        *(*this).empty_() = empty;
    }

    pub unsafe fn InitMatch(this: *mut Self, id: i32) {
        Self::set_opcode(this, kInstMatch);
        *(*this).match_id_() = id;
    }

    pub unsafe fn InitNop(this: *mut Self, out: u32) { Self::set_opcode(this, kInstNop); }

    pub unsafe fn InitFail(this: *mut Self) { Self::set_opcode(this, kInstFail); }

    /// Returns string representation for debugging.
    pub unsafe fn Dump(ret: *mut basic_string<i8>, this: *mut Self) {
        match Self::opcode(this) {
            kInstAlt => {
                StrFormat_i32_u32(
                    ret,
                    &str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"alt -> %d | %d".as_ptr()),
                    &Self::out(this),
                    &raw const (*this).out1_,
                );
            }
            kInstAltMatch => {
                StrFormat_i32_u32(
                    ret,
                    &str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(
                        c"altmatch -> %d | %d".as_ptr(),
                    ),
                    &Self::out(this),
                    &raw const (*this).out1_,
                );
            }
            kInstByteRange => {
                StrFormat_const_i8_ptr_u8_u8_i32_i32(
                    ret,
                    &FormatSpecTemplate_262148_655355_a093::new(c"byte%s [%02x-%02x] %d -> %d".as_ptr()),
                    if Self::foldcase(this) != 0 { c"/i".as_ptr() } else { rt::EMPTY.as_ptr() },
                    (*this).lo_(),
                    (*this).hi_(),
                    &Self::hint(this),
                    &Self::out(this),
                );
            }
            kInstCapture => {
                StrFormat_i32_i32(
                    ret,
                    &str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"capture %d -> %d".as_ptr()),
                    (*this).cap_(),
                    &Self::out(this),
                );
            }
            kInstEmptyWidth => {
                StrFormat_i32_i32(
                    ret,
                    &str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(
                        c"emptywidth %#x -> %d".as_ptr(),
                    ),
                    &(*(*this).empty_() as i32),
                    &Self::out(this),
                );
            }
            kInstMatch => {
                StrFormat_i32(
                    ret,
                    &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"match! %d".as_ptr()),
                    &Self::match_id(this),
                );
            }
            kInstNop => {
                StrFormat_i32(
                    ret,
                    &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"nop -> %d".as_ptr()),
                    &Self::out(this),
                );
            }
            kInstFail => {
                StrFormat(ret, &FormatSpecTemplate::new(c"fail".as_ptr()));
            }
            _ => {
                StrFormat_i32(
                    ret,
                    &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"opcode %d".as_ptr()),
                    &(Self::opcode(this) as i32),
                );
            }
        }
    }
}

impl Prog {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).anchor_start_ = false;
        (*this).anchor_end_ = false;
        (*this).reversed_ = false;
        (*this).did_flatten_ = false;
        (*this).did_onepass_ = false;
        (*this).start_ = 0;
        (*this).start_unanchored_ = 0;
        (*this).size_ = 0;
        (*this).bytemap_range_ = 0;
        (*this).prefix_foldcase_ = false;
        (*this).prefix_size_ = 0;
        (*this).list_count_ = 0;
        (*this).list_heads_ = PODArray::<u16>::new();
        (*this).bit_state_text_max_size_ = 0;
        (*this).inst_ = PODArray::<Prog_Inst>::new();
        (*this).onepass_nodes_ = PODArray::<u8>::new();
        (*this).dfa_mem_ = 0;
        (*this).dfa_first_ = std::ptr::null_mut::<DFA>();
        (*this).dfa_longest_ = std::ptr::null_mut::<DFA>();
        (*this).dfa_first_once_ = once_flag::new();
        (*this).dfa_longest_once_ = once_flag::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::DeleteDFA(this, (*this).dfa_longest_);
        Self::DeleteDFA(this, (*this).dfa_first_);
        if (*this).prefix_foldcase_ {
            if !(*this).prefix_dfa_.is_null() {
                rt::operator_delete((*this).prefix_dfa_ as *mut rt::c_void);
            }
        }
        PODArray::<u8>::dtor(&raw mut (*this).onepass_nodes_);
        PODArray::<Prog_Inst>::dtor(&raw mut (*this).inst_);
        PODArray::<u16>::dtor(&raw mut (*this).list_heads_);
    }
}

#[inline]
pub unsafe fn AddToQueue(q: *mut SparseSet, id: i32) {
    if id != 0 {
        SparseSet::insert(q, id);
    }
}

pub unsafe fn ProgToString(ret: *mut basic_string<i8>, prog: *mut Prog, q: *mut SparseSet) {
    <basic_string<i8>>::ctor(ret);
    let _s = rt::guard(ret);
    let mut i = SparseSet::begin(q);
    while i != SparseSet::end(q) {
        let id = *i;
        let ip = Prog::inst(prog, id);
        {
            let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            StrFormat_i32_string(
                t_1.p(),
                {
                    t_3 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"%d. %s\n".as_ptr());
                    &raw const t_3
                },
                &raw const id,
                {
                    Prog_Inst::Dump(t_2.p(), ip);
                    t_2.live()
                },
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
        }
        AddToQueue(q, Prog_Inst::out(ip));
        if Prog_Inst::opcode(ip) == kInstAlt || Prog_Inst::opcode(ip) == kInstAltMatch {
            AddToQueue(q, Prog_Inst::out1(ip));
        }
        i = i.add(1);
    }
    core::mem::forget(_s);
}

pub unsafe fn FlattenedProgToString(ret: *mut basic_string<i8>, prog: *mut Prog, start: i32) {
    <basic_string<i8>>::ctor(ret);
    let _s = rt::guard(ret);
    let mut id = start;
    while id < Prog::size(prog) {
        let ip = Prog::inst(prog, id);
        if Prog_Inst::last(ip) != 0 {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                StrFormat_i32_string(
                    t_1.p(),
                    {
                        t_3 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"%d. %s\n".as_ptr());
                        &raw const t_3
                    },
                    &raw const id,
                    {
                        Prog_Inst::Dump(t_2.p(), ip);
                        t_2.live()
                    },
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
        } else {
            {
                let mut t_6 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                StrFormat_i32_string(
                    t_4.p(),
                    {
                        t_6 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"%d+ %s\n".as_ptr());
                        &raw const t_6
                    },
                    &raw const id,
                    {
                        Prog_Inst::Dump(t_5.p(), ip);
                        t_5.live()
                    },
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_4.live());
            }
        }
        id = id.wrapping_add(1);
    }
    core::mem::forget(_s);
}

impl Prog {
    /// Returns string representation of program for debugging.
    pub unsafe fn Dump(ret: *mut basic_string<i8>, this: *mut Self) {
        if (*this).did_flatten_ {
            FlattenedProgToString(ret, this, (*this).start_);
            return;
        }
        let mut q = SparseSet::new((*this).size_);
        let _q = rt::guard(&raw mut q);
        AddToQueue(&raw mut q, (*this).start_);
        ProgToString(ret, this, &raw mut q);
    }

    pub unsafe fn DumpUnanchored(ret: *mut basic_string<i8>, this: *mut Self) {
        if (*this).did_flatten_ {
            FlattenedProgToString(ret, this, (*this).start_unanchored_);
            return;
        }
        let mut q = SparseSet::new((*this).size_);
        let _q = rt::guard(&raw mut q);
        AddToQueue(&raw mut q, (*this).start_unanchored_);
        ProgToString(ret, this, &raw mut q);
    }

    pub unsafe fn DumpByteMap(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::ctor(ret);
        let _map = rt::guard(ret);
        let mut c: i32 = 0;
        while c < 256 {
            let b = *(&raw mut (*this).bytemap_ as *mut u8).offset(c as isize) as i32;
            let lo = c;
            while c < 256 - 1 && *(&raw mut (*this).bytemap_ as *mut u8).offset(c.wrapping_add(1) as isize) as i32 == b
            {
                c = c.wrapping_add(1);
            }
            let hi = c;
            {
                let mut t_2 = rt::room!(FormatSpecTemplate_655355_655355_655355);
                rt::temp!(t_1, basic_string<i8>);
                StrFormat_i32_i32_i32(
                    t_1.p(),
                    {
                        t_2 = FormatSpecTemplate_655355_655355_655355::new(c"[%02x-%02x] -> %d\n".as_ptr());
                        &raw const t_2
                    },
                    &raw const lo,
                    &raw const hi,
                    &raw const b,
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
            c = c.wrapping_add(1);
        }
        core::mem::forget(_map);
    }
}

/// Is ip a guaranteed match at end of text, perhaps after some capturing?
pub unsafe fn IsMatch(prog: *mut Prog, mut ip: *mut Prog_Inst) -> bool {
    loop {
        match Prog_Inst::opcode(ip) {
            kInstAlt | kInstAltMatch | kInstByteRange | kInstFail | kInstEmptyWidth => return false,
            kInstCapture | kInstNop => {
                ip = Prog::inst(prog, Prog_Inst::out(ip));
            }
            kInstMatch => return true,
            _ => {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                        208,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                        LogMessage::op_shl_i8_array_ref::<31>(
                            LogMessage::InternalStream(t_1.live()),
                            c"Unexpected opcode in IsMatch: ".as_ptr() as *const [i8; 31],
                        ),
                        &Prog_Inst::opcode(ip),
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
    pub unsafe fn Optimize(this: *mut Self) {
        let mut q = SparseSet::new((*this).size_);
        let _q = rt::guard(&raw mut q);
        // Eliminate nops.  Most are taken out during compilation
        // but a few are hard to avoid.
        SparseSet::clear(&raw mut q);
        AddToQueue(&raw mut q, (*this).start_);
        let mut i = SparseSet::begin(&raw mut q);
        while i != SparseSet::end(&raw mut q) {
            let id = *i;
            let ip = Self::inst(this, id);
            let mut j = Prog_Inst::out(ip);
            let mut jp = std::ptr::null_mut::<Prog_Inst>();
            while j != 0
                && Prog_Inst::opcode({
                    jp = Self::inst(this, j);
                    jp
                }) == kInstNop
            {
                j = Prog_Inst::out(jp);
            }
            Prog_Inst::set_out(ip, j);
            AddToQueue(&raw mut q, Prog_Inst::out(ip));
            if Prog_Inst::opcode(ip) == kInstAlt {
                j = Prog_Inst::out1(ip);
                while j != 0
                    && Prog_Inst::opcode({
                        jp = Self::inst(this, j);
                        jp
                    }) == kInstNop
                {
                    j = Prog_Inst::out(jp);
                }
                (*ip).out1_ = j as u32;
                AddToQueue(&raw mut q, Prog_Inst::out1(ip));
            }
            i = i.add(1);
        }
        // Insert kInstAltMatch instructions
        // Look for
        //   ip: Alt -> j | k
        // 	  j: ByteRange [00-FF] -> ip
        //    k: Match
        // or the reverse (the above is the greedy one).
        // Rewrite Alt to AltMatch.
        SparseSet::clear(&raw mut q);
        AddToQueue(&raw mut q, (*this).start_);
        let mut i = SparseSet::begin(&raw mut q);
        while i != SparseSet::end(&raw mut q) {
            'next: {
                let id = *i;
                let ip = Self::inst(this, id);
                AddToQueue(&raw mut q, Prog_Inst::out(ip));
                if Prog_Inst::opcode(ip) == kInstAlt {
                    AddToQueue(&raw mut q, Prog_Inst::out1(ip));
                }
                if Prog_Inst::opcode(ip) == kInstAlt {
                    let mut j = Self::inst(this, Prog_Inst::out(ip));
                    let k = Self::inst(this, Prog_Inst::out1(ip));
                    if Prog_Inst::opcode(j) == kInstByteRange
                        && Prog_Inst::out(j) == id
                        && Prog_Inst::lo(j) == 0
                        && Prog_Inst::hi(j) == 0xFF
                        && IsMatch(this, k)
                    {
                        Prog_Inst::set_opcode(ip, kInstAltMatch);
                        break 'next;
                    }
                    if IsMatch(this, j)
                        && Prog_Inst::opcode(k) == kInstByteRange
                        && Prog_Inst::out(k) == id
                        && Prog_Inst::lo(k) == 0
                        && Prog_Inst::hi(k) == 0xFF
                    {
                        Prog_Inst::set_opcode(ip, kInstAltMatch);
                    }
                }
            }
            i = i.add(1);
        }
    }

    /// Returns the set of kEmpty flags that are in effect at
    /// position p within context.
    pub unsafe fn EmptyFlags(text: basic_string_view<i8, char_traits_i8>, p: *const i8) -> u32 {
        let mut flags: i32 = 0;
        // ^ and \A
        if p == text.data() {
            flags |= kEmptyBeginText as i32 | kEmptyBeginLine as i32;
        } else if *p.offset(-1) as u8 == b'\n' {
            flags |= kEmptyBeginLine as i32;
        }
        // $ and \z
        if p == text.data().add(text.size()) {
            flags |= kEmptyEndText as i32 | kEmptyEndLine as i32;
        } else if p < text.data().add(text.size()) && *p.add(0) as u8 == b'\n' {
            flags |= kEmptyEndLine as i32;
        }
        // \b and \B
        if p == text.data() && p == text.data().add(text.size()) {
            // no word boundary here
        } else if p == text.data() {
            if Self::IsWordChar(*p.add(0) as u8) {
                flags |= kEmptyWordBoundary as i32;
            }
        } else if p == text.data().add(text.size()) {
            if Self::IsWordChar(*p.offset(-1) as u8) {
                flags |= kEmptyWordBoundary as i32;
            }
        } else if Self::IsWordChar(*p.offset(-1) as u8) != Self::IsWordChar(*p.add(0) as u8) {
            flags |= kEmptyWordBoundary as i32;
        }
        if (flags & kEmptyWordBoundary as i32) == 0 {
            flags |= kEmptyNonWordBoundary as i32;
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
    pub splits_: Bitmap256,
    pub colors_: [i32; 256],
    pub nextcolor_: i32,
    pub colormap_: vector_pair_i32_i32,
    pub ranges_: vector_pair_i32_i32,
}

impl rt::Destroy for ByteMapBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ByteMapBuilder) { ByteMapBuilder::dtor(this) }
}

impl ByteMapBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_i32_i32::__Cr_dtor_6810b(&raw mut (*this).ranges_);
        vector_pair_i32_i32::__Cr_dtor_6810b(&raw mut (*this).colormap_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).splits_ = Bitmap256::new();
        (*this).colormap_ = vector_pair_i32_i32::new();
        (*this).ranges_ = vector_pair_i32_i32::new();
        // Initial state: the [0-255] range has color 256.
        // This will avoid problems during the second phase,
        // in which we assign byte classes numbered from 0.
        Bitmap256::Set(&raw mut (*this).splits_, 255);
        (*this).colors_[255] = 256;
        (*this).nextcolor_ = 257;
    }

    pub unsafe fn Mark(this: *mut Self, lo: i32, hi: i32) {
        // Ignore any [0-255] ranges. They cause us to recolor every range, which
        // has no effect on the eventual result and is therefore a waste of time.
        if lo == 0 && hi == 255 {
            return;
        }
        vector_pair_i32_i32::__Cr_emplace_back_T_T_1091_e37cb(&raw mut (*this).ranges_, lo, hi);
    }

    pub unsafe fn Merge(this: *mut Self) {
        let mut it = __wrap_iter_const_pair_i32_i32_ptr::new_T_56(vector_pair_i32_i32::begin(&raw mut (*this).ranges_));
        while !op_eq_194::<pair<i32, i32>>(it, vector_pair_i32_i32::end(&raw mut (*this).ranges_)) {
            let lo = (*it.op_arrow()).first.wrapping_sub(1);
            let hi = (*it.op_arrow()).second;
            if 0 <= lo && !Bitmap256::Test(&raw const (*this).splits_, lo) {
                Bitmap256::Set(&raw mut (*this).splits_, lo);
                let next = Bitmap256::FindNextSetBit(&raw const (*this).splits_, lo.wrapping_add(1));
                *(&raw mut (*this).colors_ as *mut i32).offset(lo as isize) =
                    *(&raw mut (*this).colors_ as *mut i32).offset(next as isize);
            }
            if !Bitmap256::Test(&raw const (*this).splits_, hi) {
                Bitmap256::Set(&raw mut (*this).splits_, hi);
                let next = Bitmap256::FindNextSetBit(&raw const (*this).splits_, hi.wrapping_add(1));
                *(&raw mut (*this).colors_ as *mut i32).offset(hi as isize) =
                    *(&raw mut (*this).colors_ as *mut i32).offset(next as isize);
            }
            let mut c = lo.wrapping_add(1);
            while c < 256 {
                let next = Bitmap256::FindNextSetBit(&raw const (*this).splits_, c);
                *(&raw mut (*this).colors_ as *mut i32).offset(next as isize) =
                    Self::Recolor(this, *(&raw mut (*this).colors_ as *mut i32).offset(next as isize));
                if next == hi {
                    break;
                }
                c = next.wrapping_add(1);
            }
            __wrap_iter_const_pair_i32_i32_ptr::__Cr_op_inc_9f5ff(&raw mut it);
        }
        vector_pair_i32_i32::__Cr_clear_b473f(&raw mut (*this).colormap_);
        vector_pair_i32_i32::__Cr_clear_b473f(&raw mut (*this).ranges_);
    }

    pub unsafe fn Build(this: *mut Self, bytemap: *mut u8, bytemap_range: *mut i32) {
        // Assign byte classes numbered from 0.
        (*this).nextcolor_ = 0;
        let mut c: i32 = 0;
        while c < 256 {
            let next = Bitmap256::FindNextSetBit(&raw const (*this).splits_, c);
            let b = Self::Recolor(this, *(&raw mut (*this).colors_ as *mut i32).offset(next as isize)) as u8;
            while c <= next {
                *bytemap.offset(c as isize) = b;
                c = c.wrapping_add(1);
            }
        }
        *bytemap_range = (*this).nextcolor_;
    }

    pub unsafe fn Recolor(this: *mut Self, oldcolor: i32) -> i32 {
        // Yes, this is a linear search. There can be at most 256
        // colors and there will typically be far fewer than that.
        // Also, we need to consider keys *and* values in order to
        // avoid recoloring a given range more than once per batch.
        let it = __wrap_iter_const_pair_i32_i32_ptr::new_T_56(find_if_b51f(
            vector_pair_i32_i32::begin(&raw mut (*this).colormap_),
            vector_pair_i32_i32::end(&raw mut (*this).colormap_),
            ByteMapBuilder_Recolor_Lambda { oldcolor },
        ));
        if !op_eq_194::<pair<i32, i32>>(it, vector_pair_i32_i32::end(&raw mut (*this).colormap_)) {
            return (*it.op_arrow()).second;
        }
        let newcolor = (*this).nextcolor_;
        (*this).nextcolor_ = (*this).nextcolor_.wrapping_add(1);
        vector_pair_i32_i32::__Cr_emplace_back_T_T_1091_e37cb(&raw mut (*this).colormap_, oldcolor, newcolor);
        newcolor
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteMapBuilder_Recolor_Lambda {
    pub oldcolor: i32,
}

impl ByteMapBuilder_Recolor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, kv: pair<i32, i32>) -> bool {
        kv.first == (*this).oldcolor || kv.second == (*this).oldcolor
    }
}

impl Prog {
    /// Compute bytemap.
    pub unsafe fn ComputeByteMap(this: *mut Self) {
        // Fill in bytemap with byte classes for the program.
        // Ranges of bytes that are treated indistinguishably
        // will be mapped to a single byte class.
        rt::local!(builder, ByteMapBuilder);
        ByteMapBuilder::ctor(builder);
        let _builder = rt::guard(builder);
        // Don't repeat the work for ^ and $.
        let mut marked_line_boundaries = false;
        // Don't repeat the work for \b and \B.
        let mut marked_word_boundaries = false;
        let mut id: i32 = 0;
        while id < Self::size(this) {
            'next: {
                let ip = Self::inst(this, id);
                if Prog_Inst::opcode(ip) == kInstByteRange {
                    let lo = Prog_Inst::lo(ip);
                    let hi = Prog_Inst::hi(ip);
                    ByteMapBuilder::Mark(builder, lo, hi);
                    if Prog_Inst::foldcase(ip) != 0 && lo <= b'z' as i32 && hi >= b'a' as i32 {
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
                            ByteMapBuilder::Mark(builder, foldlo, foldhi);
                        }
                    }
                    // If this Inst is not the last Inst in its list AND the next Inst is
                    // also a ByteRange AND the Insts have the same out, defer the merge.
                    if Prog_Inst::last(ip) == 0
                        && Prog_Inst::opcode(Self::inst(this, id.wrapping_add(1))) == kInstByteRange
                        && Prog_Inst::out(ip) == Prog_Inst::out(Self::inst(this, id.wrapping_add(1)))
                    {
                        break 'next;
                    }
                    ByteMapBuilder::Merge(builder);
                } else if Prog_Inst::opcode(ip) == kInstEmptyWidth {
                    if (Prog_Inst::empty(ip) & (kEmptyBeginLine | kEmptyEndLine)) as i32 != 0 && !marked_line_boundaries
                    {
                        ByteMapBuilder::Mark(builder, b'\n' as i32, b'\n' as i32);
                        ByteMapBuilder::Merge(builder);
                        marked_line_boundaries = true;
                    }
                    if (Prog_Inst::empty(ip) & (kEmptyWordBoundary | kEmptyNonWordBoundary)) as i32 != 0
                        && !marked_word_boundaries
                    {
                        // We require two batches here: the first for ranges that are word
                        // characters, the second for ranges that are not word characters.
                        {
                            let mut t_1 = rt::room!([bool; 2]);
                            *(&raw mut t_1 as *mut bool) = true;
                            *(&raw mut t_1 as *mut bool).add(1) = false;
                            let range_1 =
                                initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
                            for isword in rt::values(range_1.begin(), range_1.end()) {
                                let mut j: i32 = 0;
                                let mut i: i32 = 0;
                                while i < 256 {
                                    j = i.wrapping_add(1);
                                    while j < 256 && Self::IsWordChar(i as u8) == Self::IsWordChar(j as u8) {
                                        j = j.wrapping_add(1);
                                    }
                                    if Self::IsWordChar(i as u8) == isword {
                                        ByteMapBuilder::Mark(builder, i, j.wrapping_sub(1));
                                    }
                                    i = j;
                                }
                                ByteMapBuilder::Merge(builder);
                            }
                        }
                        marked_word_boundaries = true;
                    }
                }
            }
            id = id.wrapping_add(1);
        }
        ByteMapBuilder::Build(builder, &raw mut (*this).bytemap_ as *mut u8, &raw mut (*this).bytemap_range_);
    }

    /// Flattens the Prog from "tree" form to "list" form. This is an in-place
    /// operation in the sense that the old instructions are lost.
    /// Prog::Flatten() implements a graph rewriting algorithm.
    ///
    /// The overall process is similar to epsilon removal, but retains some epsilon
    /// transitions: those from Capture and EmptyWidth instructions; and those from
    /// nullable subexpressions. (The latter avoids quadratic blowup in transitions
    /// in the worst case.) It might be best thought of as Alt instruction elision.
    ///
    /// In conceptual terms, it divides the Prog into "trees" of instructions, then
    /// traverses the "trees" in order to produce "lists" of instructions. A "tree"
    /// is one or more instructions that grow from one "root" instruction to one or
    /// more "leaf" instructions; if a "tree" has exactly one instruction, then the
    /// "root" is also the "leaf". In most cases, a "root" is the successor of some
    /// "leaf" (i.e. the "leaf" instruction's out() returns the "root" instruction)
    /// and is considered a "successor root". A "leaf" can be a ByteRange, Capture,
    /// EmptyWidth or Match instruction. However, this is insufficient for handling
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
    pub unsafe fn Flatten(this: *mut Self) {
        if (*this).did_flatten_ {
            return;
        }
        (*this).did_flatten_ = true;
        // Scratch structures. It's important that these are reused by functions
        // that we call in loops because they would thrash the heap otherwise.
        let mut reachable = SparseSet::new(Self::size(this));
        let _reachable = rt::guard(&raw mut reachable);
        let mut stk = vector_i32::new();
        let _stk = rt::guard(&raw mut stk);
        vector_i32::__Cr_reserve_usize_4df19(&raw mut stk, Self::size(this) as usize);
        // First pass: Marks "successor roots" and predecessors.
        // Builds the mapping from inst-ids to root-ids.
        let mut rootmap = SparseArray::<i32>::new_i32(Self::size(this));
        let _rootmap = rt::guard(&raw mut rootmap);
        let mut predmap = SparseArray::<i32>::new_i32(Self::size(this));
        let _predmap = rt::guard(&raw mut predmap);
        let mut predvec = vector_vector_i32::new();
        let _predvec = rt::guard(&raw mut predvec);
        Self::MarkSuccessors(
            this,
            &raw mut rootmap,
            &raw mut predmap,
            &raw mut predvec,
            &raw mut reachable,
            &raw mut stk,
        );
        // Second pass: Marks "dominator roots".
        let mut sorted = SparseArray::<i32>::new_SparseArray_i32_ref(&raw const rootmap);
        let _sorted = rt::guard(&raw mut sorted);
        sort_IndexValue_ptr_fn(
            SparseArray::<i32>::begin(&raw mut sorted),
            SparseArray::<i32>::end(&raw mut sorted),
            Some(SparseArray::<i32>::less_plain),
        );
        let mut i = SparseArray::<i32>::end(&raw mut sorted).sub(1) as *const SparseArray_IndexValue<i32>;
        while i != SparseArray::<i32>::begin(&raw mut sorted) as *const SparseArray_IndexValue<i32> {
            if (*i).index() != Self::start_unanchored(this) && (*i).index() != Self::start(this) {
                Self::MarkDominator(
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
        rt::local!(flatmap, vector_i32);
        vector_i32::__Cr_ctor_usize_b679f(flatmap, SparseArray::<i32>::size(&raw const rootmap) as usize);
        let _flatmap = rt::guard(flatmap);
        let mut flat = vector_Inst::new();
        let _flat = rt::guard(&raw mut flat);
        vector_Inst::__Cr_reserve_usize_4df19(&raw mut flat, Self::size(this) as usize);
        let mut i = SparseArray::<i32>::begin(&raw mut rootmap) as *const SparseArray_IndexValue<i32>;
        while i != SparseArray::<i32>::end(&raw mut rootmap) as *const SparseArray_IndexValue<i32> {
            *vector_i32::op_index(flatmap, *SparseArray_IndexValue::<i32>::value_const(i) as usize) =
                vector_Inst::size(&raw const flat) as i32;
            Self::EmitList(this, (*i).index(), &raw mut rootmap, &raw mut flat, &raw mut reachable, &raw mut stk);
            Prog_Inst::set_last(vector_Inst::back(&raw mut flat));
            // We have the bounds of the "list", so this is the
            // most convenient point at which to compute hints.
            Self::ComputeHints(
                this,
                &raw mut flat,
                *vector_i32::op_index(flatmap, *SparseArray_IndexValue::<i32>::value_const(i) as usize),
                vector_Inst::size(&raw const flat) as i32,
            );
            i = i.add(1);
        }
        (*this).list_count_ = vector_i32::size(flatmap) as i32;
        for i in 0..kNumInst as i32 {
            *(&raw mut (*this).inst_count_ as *mut i32).offset(i as isize) = 0;
        }
        // Fourth pass: Remaps outs to flat-ids.
        // Counts instructions by opcode.
        let mut id: i32 = 0;
        while id < vector_Inst::size(&raw const flat) as i32 {
            let ip = vector_Inst::op_index(&raw mut flat, id as usize);
            // handled in EmitList()
            if Prog_Inst::opcode(ip) != kInstAltMatch {
                Prog_Inst::set_out(ip, *vector_i32::op_index(flatmap, Prog_Inst::out(ip) as usize));
            }
            let p_1 = (&raw mut (*this).inst_count_ as *mut i32).offset(Prog_Inst::opcode(ip) as isize);
            *p_1 = (*p_1).wrapping_add(1);
            id = id.wrapping_add(1);
        }
        // Remap start_unanchored and start.
        if Self::start_unanchored(this) != 0 {
            if Self::start_unanchored(this) == Self::start(this) {
                Self::set_start_unanchored(this, *vector_i32::op_index(flatmap, 1));
                Self::set_start(this, *vector_i32::op_index(flatmap, 1));
            } else {
                Self::set_start_unanchored(this, *vector_i32::op_index(flatmap, 1));
                Self::set_start(this, *vector_i32::op_index(flatmap, 2));
            }
        }
        // Finally, replace the old instructions with the new instructions.
        (*this).size_ = vector_Inst::size(&raw const flat) as i32;
        PODArray::<Prog_Inst>::op_assign(
            &raw mut (*this).inst_,
            &mut rt::scoped(PODArray::<Prog_Inst>::new_i32((*this).size_)).0,
        );
        rt::memmove(
            (*this).inst_.data() as *mut rt::c_void,
            vector_Inst::data(&raw mut flat) as *const rt::c_void,
            ((*this).size_ as usize).wrapping_mul(size_of::<Prog_Inst>()),
        );
        // Populate the list heads for BitState.
        // 512 instructions limits the memory footprint to 1KiB.
        if (*this).size_ <= 512 {
            PODArray::<u16>::op_assign(
                &raw mut (*this).list_heads_,
                &mut rt::scoped(PODArray::<u16>::new_i32((*this).size_)).0,
            );
            // 0xFF makes it more obvious if we try to look up a non-head.
            rt::memset(
                (*this).list_heads_.data() as *mut rt::c_void,
                0xFFi32,
                ((*this).size_ as usize).wrapping_mul(size_of::<u16>()),
            );
            let mut i: i32 = 0;
            while i < (*this).list_count_ {
                *(*this).list_heads_.op_index(*vector_i32::op_index(flatmap, i as usize)) = i as u16;
                i = i.wrapping_add(1);
            }
        }
        // BitState allocates a bitmap of size list_count_ * (text.size()+1)
        // for tracking pairs of possibilities that it has already explored.
        let kBitStateBitmapMaxSize = (256i32 * 1024) as usize; // max size in bits
        (*this).bit_state_text_max_size_ =
            rt::div(kBitStateBitmapMaxSize, (*this).list_count_ as usize).wrapping_sub(1);
    }

    /// Walks the Prog; the "successor roots" or predecessors of the reachable
    /// instructions are marked in rootmap or predmap/predvec, respectively.
    /// reachable and stk are preallocated scratch structures.
    pub unsafe fn MarkSuccessors(
        this: *mut Self,
        rootmap: *mut SparseArray<i32>,
        predmap: *mut SparseArray<i32>,
        predvec: *mut vector_vector_i32,
        reachable: *mut SparseSet,
        stk: *mut vector_i32,
    ) {
        // Mark the kInstFail instruction.
        SparseArray::<i32>::set_new(rootmap, 0, &SparseArray::<i32>::size(rootmap));
        // Mark the start_unanchored and start instructions.
        if !SparseArray::<i32>::has_index(rootmap, Self::start_unanchored(this)) {
            SparseArray::<i32>::set_new(rootmap, Self::start_unanchored(this), &SparseArray::<i32>::size(rootmap));
        }
        if !SparseArray::<i32>::has_index(rootmap, Self::start(this)) {
            SparseArray::<i32>::set_new(rootmap, Self::start(this), &SparseArray::<i32>::size(rootmap));
        }
        SparseSet::clear(reachable);
        vector_i32::__Cr_clear_b473f(stk);
        vector_i32::__Cr_push_back_T_780bf(stk, Self::start_unanchored(this));
        'outer: while !vector_i32::empty(stk) {
            let mut id = *vector_i32::back(stk);
            vector_i32::__Cr_pop_back_a6347(stk);
            loop {
                if SparseSet::contains(reachable, id) {
                    continue 'outer;
                }
                SparseSet::insert_new(reachable, id);
                let ip = Self::inst(this, id);
                match Prog_Inst::opcode(ip) {
                    kInstAltMatch | kInstAlt => {
                        // Mark this instruction as a predecessor of each out.
                        {
                            let mut t_2 = rt::room!([i32; 2]);
                            *(&raw mut t_2 as *mut i32) = Prog_Inst::out(ip);
                            *(&raw mut t_2 as *mut i32).add(1) = Prog_Inst::out1(ip);
                            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_2 as *const i32, __size_: 2 };
                            for out in rt::values(range_1.begin(), range_1.end()) {
                                if !SparseArray::<i32>::has_index(predmap, out) {
                                    SparseArray::<i32>::set_new(
                                        predmap,
                                        out,
                                        &(vector_vector_i32::size(predvec) as i32),
                                    );
                                    vector_vector_i32::__Cr_emplace_back_1091_22537(predvec);
                                }
                                vector_i32::__Cr_emplace_back_T_1091_2584d(
                                    vector_vector_i32::op_index(
                                        predvec,
                                        *SparseArray::<i32>::get_existing(predmap, out) as usize,
                                    ),
                                    id,
                                );
                            }
                        }
                        vector_i32::__Cr_push_back_T_780bf(stk, Prog_Inst::out1(ip));
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstByteRange | kInstCapture | kInstEmptyWidth => {
                        // Mark the out of this instruction as a "root".
                        if !SparseArray::<i32>::has_index(rootmap, Prog_Inst::out(ip)) {
                            SparseArray::<i32>::set_new(
                                rootmap,
                                Prog_Inst::out(ip),
                                &SparseArray::<i32>::size(rootmap),
                            );
                        }
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstNop => {
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstMatch | kInstFail => {}
                    _ => {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            687,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                            LogMessage::op_shl_i8_array_ref::<19>(
                                LogMessage::InternalStream(t_1.live()),
                                c"unhandled opcode: ".as_ptr() as *const [i8; 19],
                            ),
                            &Prog_Inst::opcode(ip),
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
    pub unsafe fn MarkDominator(
        this: *mut Self,
        root: i32,
        rootmap: *mut SparseArray<i32>,
        predmap: *mut SparseArray<i32>,
        predvec: *mut vector_vector_i32,
        reachable: *mut SparseSet,
        stk: *mut vector_i32,
    ) {
        SparseSet::clear(reachable);
        vector_i32::__Cr_clear_b473f(stk);
        vector_i32::__Cr_push_back_T_7444b(stk, root);
        'outer: while !vector_i32::empty(stk) {
            let mut id = *vector_i32::back(stk);
            vector_i32::__Cr_pop_back_a6347(stk);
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
                match Prog_Inst::opcode(ip) {
                    kInstAltMatch | kInstAlt => {
                        vector_i32::__Cr_push_back_T_780bf(stk, Prog_Inst::out1(ip));
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstByteRange | kInstCapture | kInstEmptyWidth => {}
                    kInstNop => {
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstMatch | kInstFail => {}
                    _ => {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            747,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                            LogMessage::op_shl_i8_array_ref::<19>(
                                LogMessage::InternalStream(t_1.live()),
                                c"unhandled opcode: ".as_ptr() as *const [i8; 19],
                            ),
                            &Prog_Inst::opcode(ip),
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
                let range_1 =
                    vector_vector_i32::op_index(predvec, *SparseArray::<i32>::get_existing(predmap, id) as usize);
                for pred in rt::values(vector_i32::begin(range_1).__i_, vector_i32::end(range_1).__i_) {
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
    pub unsafe fn EmitList(
        this: *mut Self,
        root: i32,
        rootmap: *mut SparseArray<i32>,
        flat: *mut vector_Inst,
        reachable: *mut SparseSet,
        stk: *mut vector_i32,
    ) {
        SparseSet::clear(reachable);
        vector_i32::__Cr_clear_b473f(stk);
        vector_i32::__Cr_push_back_T_7444b(stk, root);
        'outer: while !vector_i32::empty(stk) {
            let mut id = *vector_i32::back(stk);
            vector_i32::__Cr_pop_back_a6347(stk);
            loop {
                if SparseSet::contains(reachable, id) {
                    continue 'outer;
                }
                SparseSet::insert_new(reachable, id);
                if id != root && SparseArray::<i32>::has_index(rootmap, id) {
                    // We reached another "tree" via epsilon transition. Emit a kInstNop
                    // instruction so that the Prog does not become quadratically larger.
                    vector_Inst::__Cr_emplace_back_1091_21f75(flat);
                    Prog_Inst::set_opcode(vector_Inst::back(flat), kInstNop);
                    Prog_Inst::set_out(vector_Inst::back(flat), *SparseArray::<i32>::get_existing(rootmap, id));
                    continue 'outer;
                }
                let ip = Self::inst(this, id);
                let on_2 = Prog_Inst::opcode(ip);
                match on_2 {
                    kInstAltMatch | kInstAlt => {
                        if on_2 == kInstAltMatch {
                            vector_Inst::__Cr_emplace_back_1091_21f75(flat);
                            Prog_Inst::set_opcode(vector_Inst::back(flat), kInstAltMatch);
                            Prog_Inst::set_out(vector_Inst::back(flat), vector_Inst::size(flat) as i32);
                            (*vector_Inst::back(flat)).out1_ = (vector_Inst::size(flat) as u32).wrapping_add(1);
                        }
                        vector_i32::__Cr_push_back_T_780bf(stk, Prog_Inst::out1(ip));
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstByteRange | kInstCapture | kInstEmptyWidth => {
                        vector_Inst::__Cr_emplace_back_1091_21f75(flat);
                        rt::memmove_inline(
                            vector_Inst::back(flat) as *mut rt::c_void,
                            ip as *const rt::c_void,
                            size_of::<Prog_Inst>(),
                        );
                        Prog_Inst::set_out(
                            vector_Inst::back(flat),
                            *SparseArray::<i32>::get_existing(rootmap, Prog_Inst::out(ip)),
                        );
                    }
                    kInstNop => {
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstMatch | kInstFail => {
                        vector_Inst::__Cr_emplace_back_1091_21f75(flat);
                        rt::memmove_inline(
                            vector_Inst::back(flat) as *mut rt::c_void,
                            ip as *const rt::c_void,
                            size_of::<Prog_Inst>(),
                        );
                    }
                    _ => {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/prog.cc".as_ptr(),
                            814,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                            LogMessage::op_shl_i8_array_ref::<19>(
                                LogMessage::InternalStream(t_1.live()),
                                c"unhandled opcode: ".as_ptr() as *const [i8; 19],
                            ),
                            &Prog_Inst::opcode(ip),
                        ));
                    }
                }
                break;
            }
        }
    }

    /// Computes hints for ByteRange instructions in [begin, end).
    /// For each ByteRange instruction in [begin, end), computes a hint to execution
    /// engines: the delta to the next instruction (in flat) worth exploring iff the
    /// current instruction matched.
    ///
    /// Implements a coloring algorithm related to ByteMapBuilder, but in this case,
    /// colors are instructions and recoloring ranges precisely identifies conflicts
    /// between instructions. Iterating backwards over [begin, end) is guaranteed to
    /// identify the nearest conflict (if any) with only linear complexity.
    pub unsafe fn ComputeHints(this: *mut Self, flat: *mut vector_Inst, begin: i32, end: i32) {
        let mut splits = Bitmap256::new();
        rt::local!(colors, [i32; 256]);
        let mut dirty = false;
        let mut id = end;
        while id >= begin {
            'next: {
                if id == end || Prog_Inst::opcode(vector_Inst::op_index(flat, id as usize)) != kInstByteRange {
                    if dirty {
                        dirty = false;
                        Bitmap256::Clear(&raw mut splits);
                    }
                    Bitmap256::Set(&raw mut splits, 255);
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
                let Recolor = Prog_ComputeHints_Lambda {
                    splits: &raw mut splits,
                    colors,
                    first: &raw mut first,
                    id: &raw mut id,
                };
                let ip = vector_Inst::op_index(flat, id as usize);
                let lo = Prog_Inst::lo(ip);
                let hi = Prog_Inst::hi(ip);
                Prog_ComputeHints_Lambda::call(&raw const Recolor, lo, hi);
                if Prog_Inst::foldcase(ip) != 0 && lo <= b'z' as i32 && hi >= b'a' as i32 {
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
                        Prog_ComputeHints_Lambda::call(&raw const Recolor, foldlo, foldhi);
                    }
                }
                if first != end {
                    let hint = first.wrapping_sub(id).min(32767) as u16;
                    *(*ip).hint_foldcase_() |= hint << 1;
                }
            }
            id = id.wrapping_sub(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prog_ComputeHints_Lambda {
    pub splits: *mut Bitmap256,
    pub colors: *mut [i32; 256],
    /// Ratchet backwards...
    pub first: *mut i32,
    pub id: *mut i32,
}

impl Prog_ComputeHints_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut lo: i32, hi: i32) {
        // Like ByteMapBuilder, we split at lo-1 and at hi.
        lo = lo.wrapping_sub(1);
        if 0 <= lo && !Bitmap256::Test((*this).splits, lo) {
            Bitmap256::Set((*this).splits, lo);
            let next = Bitmap256::FindNextSetBit((*this).splits, lo.wrapping_add(1));
            *((*this).colors as *mut i32).offset(lo as isize) = *((*this).colors as *mut i32).offset(next as isize);
        }
        if !Bitmap256::Test((*this).splits, hi) {
            Bitmap256::Set((*this).splits, hi);
            let next = Bitmap256::FindNextSetBit((*this).splits, hi.wrapping_add(1));
            *((*this).colors as *mut i32).offset(hi as isize) = *((*this).colors as *mut i32).offset(next as isize);
        }
        let mut c = lo.wrapping_add(1);
        while c < 256 {
            let next = Bitmap256::FindNextSetBit((*this).splits, c);
            // Ratchet backwards...
            *(*this).first = (*(*this).first).min(*((*this).colors as *mut i32).offset(next as isize));
            // Recolor with id - because it's the new nearest conflict!
            *((*this).colors as *mut i32).offset(next as isize) = *(*this).id;
            if next == hi {
                break;
            }
            c = next.wrapping_add(1);
        }
    }
}

/// The final state will always be this, which frees up a register for the hot
/// loop and thus avoids the spilling that can occur when building with Clang.
pub const kShiftDFAFinal: usize = 9;

/// This function takes the prefix as std::string (i.e. not const std::string&
/// as normal) because it's going to clobber it, so a temporary is convenient.
pub unsafe fn BuildShiftDFA(prefix: *mut basic_string<i8>) -> *mut usize {
    // This constant is for convenience now and also for correctness later when
    // we clobber the prefix, but still need to know how long it was initially.
    let size = <basic_string<i8>>::__Cr_size_const_a6eef(prefix);
    // Construct the NFA.
    // The table is indexed by input byte; each element is a bitfield of states
    // reachable by the input byte. Given a bitfield of the current states, the
    // bitfield of states reachable from those is - for this specific purpose -
    // always ((ncurr << 1) | 1). Intersecting the reachability bitfields gives
    // the bitfield of the next states reached by stepping over the input byte.
    // Credits for this technique: the Hyperscan paper by Geoff Langdale et al.
    let mut nfa: [u16; 256] = [0; 256];
    for i in 0..size {
        let mut b = *<basic_string<i8>>::__Cr_op_index_usize_7901d(prefix, i) as u8;
        *(&raw mut nfa as *mut u16).offset(b as isize) |= 1i32.wrapping_shl(i.wrapping_add(1) as u32) as u16;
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
    let mut states: [u16; kShiftDFAFinal + 1] = [0; kShiftDFAFinal + 1];
    states[0] = 1;
    for dcurr in 0..size {
        let mut b = *<basic_string<i8>>::__Cr_op_index_usize_7901d(prefix, dcurr) as u8;
        let ncurr = *(&raw mut states as *mut u16).add(dcurr);
        let nnext = *(&raw mut nfa as *mut u16).offset(b as isize) & ((ncurr << 1) | 1);
        let mut dnext = dcurr.wrapping_add(1);
        if dnext == size {
            dnext = kShiftDFAFinal;
        }
        *(&raw mut states as *mut u16).add(dnext) = nnext;
    }
    // Sort and unique the bytes of the prefix to avoid repeating work while we
    // record transitions. This clobbers the prefix, but it's no longer needed.
    sort___wrap_iter_i8_ptr(<basic_string<i8>>::__Cr_begin_97e26(prefix), <basic_string<i8>>::end(prefix));
    <basic_string<i8>>::erase___wrap_iter_const_i8_ptr(
        prefix,
        __wrap_iter::<*const i8>::new_T_56(unique___wrap_iter_i8_ptr(
            <basic_string<i8>>::__Cr_begin_97e26(prefix),
            <basic_string<i8>>::end(prefix),
        )),
        __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end(prefix)),
    );
    // Construct the DFA.
    // The table is indexed by input byte; each element is effectively a packed
    // array of uint6_t; each array value will be multiplied by six in order to
    // avoid having to do so later in the hot loop as well as masking/shifting.
    // Credits for this technique: "Shift-based DFAs" on GitHub by Per Vognsen.
    let dfa = rt::operator_new(size_of::<[usize; 256]>()) as *mut usize;
    rt::construct_array(dfa, 256usize, |e_2| *e_2 = 0);
    // Record a transition from each state for each of the bytes of the prefix.
    // Note that all other input bytes go back to the initial state by default.
    for dcurr in 0..size {
        let mut begin_1 = <basic_string<i8>>::__Cr_begin_97e26(prefix);
        let end_1 = <basic_string<i8>>::end(prefix);
        while !__Cr_op_eq_T_T_bc68b::<i8>(begin_1, end_1) {
            let mut b = *begin_1.op_deref() as u8;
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
                b = b.wrapping_sub((b'a' as i32 - b'A' as i32) as u8);
                *dfa.offset(b as isize) |= dnext.wrapping_mul(6).wrapping_shl(dcurr.wrapping_mul(6) as u32);
            }
            __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
    }
    // This lets the final state "saturate", which will matter for performance:
    // in the hot loop, we check for a match only at the end of each iteration,
    // so we must keep signalling the match until we get around to checking it.
    for b in 0..256i32 {
        *dfa.offset(b as isize) |= (kShiftDFAFinal * 6) << (kShiftDFAFinal * 6);
    }
    dfa
}

impl Prog {
    /// Configures prefix accel using the analysis performed during compilation.
    pub unsafe fn ConfigurePrefixAccel(this: *mut Self, prefix: *const basic_string<i8>, prefix_foldcase: bool) {
        (*this).prefix_foldcase_ = prefix_foldcase;
        (*this).prefix_size_ = <basic_string<i8>>::__Cr_size_const_a6eef(prefix);
        if (*this).prefix_foldcase_ {
            // Use PrefixAccel_ShiftDFA().
            // ... and no more than nine bytes of the prefix. (See above for details.)
            (*this).prefix_size_ = (*this).prefix_size_.min(kShiftDFAFinal);
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), prefix, 0, (*this).prefix_size_);
                (*this).prefix_dfa_ = BuildShiftDFA(t_1.live());
            }
        } else if (*this).prefix_size_ != 1 {
            // Use PrefixAccel_FrontAndBack().
            *(*this).prefix_front_() = *<basic_string<i8>>::front_const(prefix) as i32;
            *(*this).prefix_back_() = *<basic_string<i8>>::back_const(prefix) as i32;
        } else {
            // Use memchr(3).
            *(*this).prefix_front_() = *<basic_string<i8>>::front_const(prefix) as i32;
        }
    }

    /// An implementation of prefix accel that uses prefix_dfa_ to perform
    /// case-insensitive search.
    pub unsafe fn PrefixAccel_ShiftDFA(
        this: *mut Self,
        mut data: *const rt::c_void,
        mut size: usize,
    ) -> *const rt::c_void {
        if size < (*this).prefix_size_ {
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
                let next0 = *(*this).prefix_dfa_.offset(b0 as isize);
                let next1 = *(*this).prefix_dfa_.offset(b1 as isize);
                let next2 = *(*this).prefix_dfa_.offset(b2 as isize);
                let next3 = *(*this).prefix_dfa_.offset(b3 as isize);
                let next4 = *(*this).prefix_dfa_.offset(b4 as isize);
                let next5 = *(*this).prefix_dfa_.offset(b5 as isize);
                let next6 = *(*this).prefix_dfa_.offset(b6 as isize);
                let next7 = *(*this).prefix_dfa_.offset(b7 as isize);
                let curr0 = next0.wrapping_shr((curr & 63) as u32);
                let curr1 = next1.wrapping_shr((curr0 & 63) as u32);
                let curr2 = next2.wrapping_shr((curr1 & 63) as u32);
                let curr3 = next3.wrapping_shr((curr2 & 63) as u32);
                let curr4 = next4.wrapping_shr((curr3 & 63) as u32);
                let curr5 = next5.wrapping_shr((curr4 & 63) as u32);
                let curr6 = next6.wrapping_shr((curr5 & 63) as u32);
                let curr7 = next7.wrapping_shr((curr6 & 63) as u32);
                if (curr7 & 63) == kShiftDFAFinal * 6 {
                    // At the time of writing, using the same masking subexpressions from
                    // the preceding lines caused Clang to clutter the hot loop computing
                    // them - even though they aren't actually needed for shifting! Hence
                    // these rewritten conditions, which achieve a speedup factor of two.
                    if (curr7.wrapping_sub(curr0) & 63) == 0 {
                        return p.add(1).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr1) & 63) == 0 {
                        return p.add(2).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr2) & 63) == 0 {
                        return p.add(3).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr3) & 63) == 0 {
                        return p.add(4).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr4) & 63) == 0 {
                        return p.add(5).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr5) & 63) == 0 {
                        return p.add(6).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr6) & 63) == 0 {
                        return p.add(7).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
                    }
                    if (curr7.wrapping_sub(curr7) & 63) == 0 {
                        return p.add(8).offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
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
            let next = *(*this).prefix_dfa_.offset(b as isize);
            curr = next.wrapping_shr((curr & 63) as u32);
            if (curr & 63) == kShiftDFAFinal * 6 {
                return p.offset(((*this).prefix_size_ as isize).wrapping_neg()) as *const rt::c_void;
            }
        }
        std::ptr::null::<rt::c_void>()
    }
}

/// Finds the least significant non-zero bit in n.
pub unsafe fn FindLSBSet(n: u32) -> i32 { rt::ctz(n) }

impl Prog {
    /// An implementation of prefix accel that looks for prefix_front_ and
    /// prefix_back_ to return fewer false positives than memchr(3) alone.
    pub unsafe fn PrefixAccel_FrontAndBack(
        this: *mut Self,
        mut data: *const rt::c_void,
        mut size: usize,
    ) -> *const rt::c_void {
        if size < (*this).prefix_size_ {
            return std::ptr::null::<rt::c_void>();
        }
        // Don't bother searching the last prefix_size_-1 bytes for prefix_front_.
        // This also means that probing for prefix_back_ doesn't go out of bounds.
        size = size.wrapping_sub((*this).prefix_size_.wrapping_sub(1));
        // Use AVX2 to look for prefix_front_ and prefix_back_ 32 bytes at a time.
        if size >= size_of::<rt::x86::__m256i>() {
            let mut fp = data as *const rt::x86::__m256i;
            let mut bp = (data as *const i8).add((*this).prefix_size_).sub(1) as *const rt::x86::__m256i;
            let endfp = fp.add(size / size_of::<rt::x86::__m256i>());
            let f_set1: rt::x86::__m256i = rt::x86::_mm256_set1_epi8(*(*this).prefix_front_() as i8);
            let b_set1: rt::x86::__m256i = rt::x86::_mm256_set1_epi8(*(*this).prefix_back_() as i8);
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
                        let fb_ctz = FindLSBSet(fb_movemask as u32);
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
            p = memchr_void_ptr_i32_usize_a01e3(
                p as *const rt::c_void,
                *(*this).prefix_front_(),
                size.wrapping_sub(rt::ptr_diff(p, p0) as usize),
            ) as *const i8;
            if p.is_null() || *p.add((*this).prefix_size_.wrapping_sub(1)) as i32 == *(*this).prefix_back_() {
                return p as *const rt::c_void;
            }
            p = p.add(1);
        }
    }
}

// Compiled representation of regular expressions.
// See regexp.h for the Regexp class, which represents a regular
// expression symbolically.

/// Opcodes for Inst
pub type InstOp = u32;
/// choose between out_ and out1_
pub const kInstAlt: InstOp = 0;
/// Alt: out_ is [00-FF] and back, out1_ is match; or vice versa.
pub const kInstAltMatch: InstOp = 1;
/// next (possible case-folded) byte must be in [lo_, hi_]
pub const kInstByteRange: InstOp = 2;
/// capturing parenthesis number cap_
pub const kInstCapture: InstOp = 3;
/// empty-width special (^ $ ...); bit(s) set in empty_
pub const kInstEmptyWidth: InstOp = 4;
/// found a match!
pub const kInstMatch: InstOp = 5;
/// no-op; occasionally unavoidable
pub const kInstNop: InstOp = 6;
/// never match; occasionally unavoidable
pub const kInstFail: InstOp = 7;
pub const kNumInst: InstOp = 8;

/// Bit flags for empty-width specials
pub type EmptyOp = u32;
/// ^ - beginning of line
pub const kEmptyBeginLine: EmptyOp = 1 << 0;
/// $ - end of line
pub const kEmptyEndLine: EmptyOp = 1 << 1;
/// \A - beginning of text
pub const kEmptyBeginText: EmptyOp = 1 << 2;
/// \z - end of text
pub const kEmptyEndText: EmptyOp = 1 << 3;
/// \b - word boundary
pub const kEmptyWordBoundary: EmptyOp = 1 << 4;
/// \B - not \b
pub const kEmptyNonWordBoundary: EmptyOp = 1 << 5;
pub const kEmptyAllFlags: EmptyOp = (1 << 6) - 1;

/// Compiled form of regexp program.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prog {
    /// regexp has explicit start anchor
    pub anchor_start_: bool,
    /// regexp has explicit end anchor
    pub anchor_end_: bool,
    /// whether program runs backward over input
    pub reversed_: bool,
    /// has Flatten been called?
    pub did_flatten_: bool,
    /// has IsOnePass been called?
    pub did_onepass_: bool,
    /// entry point for program
    pub start_: i32,
    /// unanchored entry point for program
    pub start_unanchored_: i32,
    /// number of instructions
    pub size_: i32,
    /// bytemap_[x] < bytemap_range_
    pub bytemap_range_: i32,
    /// whether prefix is case-insensitive
    pub prefix_foldcase_: bool,
    /// size of prefix (0 if no prefix)
    pub prefix_size_: usize,
    /// "Shift DFA" for prefix
    pub prefix_dfa_: *mut usize,
    /// count of lists (see above)
    pub list_count_: i32,
    /// count of instructions by opcode
    pub inst_count_: [i32; kNumInst as usize],
    /// sparse array enumerating list heads
    /// not populated if size_ is overly large
    pub list_heads_: PODArray<u16>,
    /// upper bound (inclusive) on text.size()
    pub bit_state_text_max_size_: usize,
    /// pointer to instruction array
    pub inst_: PODArray<Prog_Inst>,
    /// data for OnePass nodes
    pub onepass_nodes_: PODArray<u8>,
    /// Maximum memory for DFAs.
    pub dfa_mem_: isize,
    /// DFA cached for kFirstMatch/kManyMatch
    pub dfa_first_: *mut DFA,
    /// DFA cached for kLongestMatch/kFullMatch
    pub dfa_longest_: *mut DFA,
    /// map from input bytes to byte classes
    pub bytemap_: [u8; 256],
    pub dfa_first_once_: once_flag,
    pub dfa_longest_once_: once_flag,
}

impl Prog {
    /// first byte of prefix
    #[inline(always)]
    pub unsafe fn prefix_front_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(40) as *mut i32 }

    /// last byte of prefix
    #[inline(always)]
    pub unsafe fn prefix_back_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(44) as *mut i32 }
}

/// Single instruction in regexp program.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prog_Inst {
    /// 28 bits: out, 1 bit: last, 3 (low) bits: opcode
    pub out_opcode_: u32,
    /// opcode == kInstAlt
    ///   alternate next instruction
    pub out1_: u32,
}

impl Prog_Inst {
    /// opcode == kInstCapture
    ///   Index of capture register (holds text
    ///   position recorded by capturing parentheses).
    ///   For \n (the submatch for the nth parentheses),
    ///   the left parenthesis captures into register 2*n
    ///   and the right one captures into register 2*n+1.
    #[inline(always)]
    pub unsafe fn cap_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(4) as *mut i32 }

    /// opcode == kInstMatch
    ///   Match ID to identify this match (for re2::Set).
    #[inline(always)]
    pub unsafe fn match_id_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(4) as *mut i32 }

    ///   byte range is lo_-hi_ inclusive
    #[inline(always)]
    pub unsafe fn lo_(&self) -> *mut u8 { (&raw const *self as *mut u8).add(4) }

    ///
    #[inline(always)]
    pub unsafe fn hi_(&self) -> *mut u8 { (&raw const *self as *mut u8).add(5) }

    /// 15 bits: hint, 1 (low) bit: foldcase
    #[inline(always)]
    pub unsafe fn hint_foldcase_(&self) -> *mut u16 { (&raw const *self as *mut u8).add(6) as *mut u16 }

    /// opcode == kInstEmptyWidth
    ///   empty_ is bitwise OR of kEmpty* flags above.
    #[inline(always)]
    pub unsafe fn empty_(&self) -> *mut EmptyOp { (&raw const *self as *mut u8).add(4) as *mut EmptyOp }
}

impl Prog_Inst {
    #[inline]
    pub unsafe fn opcode(this: *mut Self) -> InstOp { (*this).out_opcode_ & 7 }

    #[inline]
    pub unsafe fn last(this: *mut Self) -> i32 { (((*this).out_opcode_ >> 3) & 1) as i32 }

    #[inline]
    pub unsafe fn out(this: *mut Self) -> i32 { ((*this).out_opcode_ >> 4) as i32 }

    #[inline]
    pub unsafe fn out1(this: *mut Self) -> i32 { (*this).out1_ as i32 }

    #[inline]
    pub unsafe fn cap(this: *mut Self) -> i32 { *(*this).cap_() }

    #[inline]
    pub unsafe fn lo(this: *mut Self) -> i32 { *(*this).lo_() as i32 }

    #[inline]
    pub unsafe fn hi(this: *mut Self) -> i32 { *(*this).hi_() as i32 }

    #[inline]
    pub unsafe fn foldcase(this: *mut Self) -> i32 { (*(*this).hint_foldcase_() & 1) as i32 }

    #[inline]
    pub unsafe fn hint(this: *mut Self) -> i32 { *(*this).hint_foldcase_() as i32 >> 1 }

    #[inline]
    pub unsafe fn match_id(this: *mut Self) -> i32 { *(*this).match_id_() }

    #[inline]
    pub unsafe fn empty(this: *mut Self) -> EmptyOp { *(*this).empty_() }

    #[inline]
    pub unsafe fn greedy(this: *mut Self, p: *mut Prog) -> bool {
        Self::opcode(Prog::inst(p, Self::out(this))) == kInstByteRange
            || (Self::opcode(Prog::inst(p, Self::out(this))) == kInstNop
                && Self::opcode(Prog::inst(p, Self::out(Prog::inst(p, Self::out(this))))) == kInstByteRange)
    }

    /// Does this inst (an kInstByteRange) match c?
    #[inline]
    pub unsafe fn Matches(this: *mut Self, mut c: i32) -> bool {
        if Self::foldcase(this) != 0 && b'A' as i32 <= c && c <= b'Z' as i32 {
            c = c.wrapping_add(b'a' as i32 - b'A' as i32);
        }
        *(*this).lo_() as i32 <= c && c <= *(*this).hi_() as i32
    }

    /// Maximum instruction id.
    /// (Must fit in out_opcode_. PatchList/last steal another bit.)
    pub const kMaxInst: i32 = (1 << 28) - 1;

    #[inline]
    pub unsafe fn set_opcode(this: *mut Self, opcode: InstOp) {
        (*this).out_opcode_ = ((Self::out(this) << 4) | (Self::last(this) << 3) | opcode as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_last(this: *mut Self) {
        (*this).out_opcode_ = ((Self::out(this) as u32) << 4) | (1 << 3) | Self::opcode(this);
    }

    #[inline]
    pub unsafe fn set_out(this: *mut Self, out: i32) {
        (*this).out_opcode_ = ((out << 4) | (Self::last(this) << 3) | Self::opcode(this) as i32) as u32;
    }

    #[inline]
    pub unsafe fn set_out_opcode(this: *mut Self, out: i32, opcode: InstOp) {
        (*this).out_opcode_ = ((out << 4) | (Self::last(this) << 3) | opcode as i32) as u32;
    }
}

/// Whether to anchor the search.
pub type Prog_Anchor = u32;
impl Prog {
    /// match anywhere
    pub const kUnanchored: Prog_Anchor = 0;
    /// match only starting at beginning of text
    pub const kAnchored: Prog_Anchor = 1;
}

/// Kind of match to look for (for anchor != kFullMatch)
///
/// kLongestMatch mode finds the overall longest
/// match but still makes its submatch choices the way
/// Perl would, not in the way prescribed by POSIX.
/// The POSIX rules are much more expensive to implement,
/// and no one has needed them.
///
/// kFullMatch is not strictly necessary -- we could use
/// kLongestMatch and then check the length of the match -- but
/// the matching code can run faster if it knows to consider only
/// full matches.
pub type Prog_MatchKind = u32;
impl Prog {
    /// like Perl, PCRE
    pub const kFirstMatch: Prog_MatchKind = 0;
    /// like egrep or POSIX
    pub const kLongestMatch: Prog_MatchKind = 1;
    /// match only entire text; implies anchor==kAnchored
    pub const kFullMatch: Prog_MatchKind = 2;
    /// for SearchDFA, records set of matches
    pub const kManyMatch: Prog_MatchKind = 3;

    #[inline]
    pub unsafe fn inst(this: *mut Self, id: i32) -> *mut Prog_Inst { (*this).inst_.op_index(id) }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> i32 { (*this).start_ }

    #[inline]
    pub unsafe fn set_start(this: *mut Self, start: i32) { (*this).start_ = start; }

    #[inline]
    pub unsafe fn start_unanchored(this: *mut Self) -> i32 { (*this).start_unanchored_ }

    #[inline]
    pub unsafe fn set_start_unanchored(this: *mut Self, start: i32) { (*this).start_unanchored_ = start; }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).size_ }

    #[inline]
    pub unsafe fn reversed(this: *mut Self) -> bool { (*this).reversed_ }

    #[inline]
    pub unsafe fn set_reversed(this: *mut Self, reversed: bool) { (*this).reversed_ = reversed; }

    #[inline]
    pub unsafe fn list_count(this: *mut Self) -> i32 { (*this).list_count_ }

    #[inline]
    pub unsafe fn inst_count(this: *mut Self, op: InstOp) -> i32 {
        *(&raw mut (*this).inst_count_ as *mut i32).offset(op as isize)
    }

    #[inline]
    pub unsafe fn list_heads(this: *mut Self) -> *mut u16 { (*this).list_heads_.data() }

    #[inline]
    pub unsafe fn bit_state_text_max_size(this: *mut Self) -> usize { (*this).bit_state_text_max_size_ }

    #[inline]
    pub unsafe fn set_dfa_mem(this: *mut Self, dfa_mem: isize) { (*this).dfa_mem_ = dfa_mem; }

    #[inline]
    pub unsafe fn anchor_start(this: *mut Self) -> bool { (*this).anchor_start_ }

    #[inline]
    pub unsafe fn set_anchor_start(this: *mut Self, b: bool) { (*this).anchor_start_ = b; }

    #[inline]
    pub unsafe fn anchor_end(this: *mut Self) -> bool { (*this).anchor_end_ }

    #[inline]
    pub unsafe fn set_anchor_end(this: *mut Self, b: bool) { (*this).anchor_end_ = b; }

    #[inline]
    pub unsafe fn bytemap_range(this: *mut Self) -> i32 { (*this).bytemap_range_ }

    #[inline]
    pub unsafe fn bytemap(this: *mut Self) -> *const u8 { &raw mut (*this).bytemap_ as *const u8 }

    #[inline]
    pub unsafe fn can_prefix_accel(this: *mut Self) -> bool { (*this).prefix_size_ != 0 }

    /// Accelerates to the first likely occurrence of the prefix.
    /// Returns a pointer to the first byte or NULL if not found.
    #[inline]
    pub unsafe fn PrefixAccel(this: *mut Self, data: *const rt::c_void, size: usize) -> *const rt::c_void {
        if (*this).prefix_foldcase_ {
            Self::PrefixAccel_ShiftDFA(this, data, size)
        } else if (*this).prefix_size_ != 1 {
            Self::PrefixAccel_FrontAndBack(this, data, size)
        } else {
            memchr_void_ptr_i32_usize_a01e3(data, *(*this).prefix_front_(), size)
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
    pub unsafe fn IsWordChar(c: u8) -> bool {
        (b'A' <= c && c <= b'Z') || (b'a' <= c && c <= b'z') || (b'0' <= c && c <= b'9') || c == b'_'
    }

    /// Bit-state backtracking.  Fast on small cases but uses memory
    /// proportional to the product of the list count and the text size.
    #[inline]
    pub unsafe fn CanBitState(this: *mut Self) -> bool { !(*this).list_heads_.data().is_null() }

    /// $0 through $4
    pub const kMaxOnePassCapture: i32 = 5;
}

/// std::string_view in MSVC has iterators that aren't just pointers and
/// that don't allow comparisons between different objects - not even if
/// those objects are views into the same string! Thus, we provide these
/// conversion functions for convenience.
#[inline]
pub unsafe fn BeginPtr(s: basic_string_view<i8, char_traits_i8>) -> *const i8 { s.data() }

#[inline]
pub unsafe fn EndPtr(s: basic_string_view<i8, char_traits_i8>) -> *const i8 { s.data().add(s.size()) }
