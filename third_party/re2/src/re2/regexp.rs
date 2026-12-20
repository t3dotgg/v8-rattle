// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/regexp.cc, third_party/re2/src/re2/regexp.h

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr_op_eq_T_T_750d1, __Cr_op_ne_T_T_76893, __tree_const_iterator_RuneRange_47c9,
};
use crate::lib::__utility::pair::pair_const_string_i32;
use crate::lib::__vector::vector::{vector_Regexp_ptr, vector_RuneRange};
use crate::lib::map::{map_i32_string, map_string_i32};
use crate::lib::set::RuneRangeSet;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::once_flag;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::base::call_once::absl_call_once_Lambda_once_flag_ref_Lambda_ref_215_eb59d;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_Regexp_ptr_i32_2156;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::walker::Regexp_Walker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{Runemax, UTFmax};

impl Regexp {
    // Regular expression representation.
    // Tested by parse_test.cc

    /// Constructor allocates vectors as appropriate for operator.
    /// Constructor.  Allocates vectors as appropriate for operator.
    pub unsafe fn ctor(this: *mut Self, op: RegexpOp, parse_flags: Regexp_ParseFlags) {
        (*this).op_ = op as u8;
        (*this).simple_ = false as u8;
        (*this).parse_flags_ = parse_flags as u16;
        (*this).ref_ = 1;
        (*this).nsub_ = 0;
        (*this).down_ = std::ptr::null_mut::<Self>();
        *(*this).subone_() = std::ptr::null_mut::<Self>();
        rt::memset_inline((*this).the_union_() as *mut rt::c_void, 0i32, size_of::<[*mut rt::c_void; 2]>());
    }

    /// Use Decref() instead of delete to release Regexps.
    /// This is private to catch deletes at compile time.
    /// Destructor.  Assumes already cleaned up children.
    /// Private: use Decref() instead of delete to destroy Regexps.
    /// Can't call Decref on the sub-Regexps here because
    /// that could cause arbitrarily deep recursion, so
    /// required Decref() to have handled them for us.
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).nsub_ > 0 {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                    50,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<22>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Regexp not destroyed.".as_ptr() as *const [i8; 22],
                ));
            }
        }
        match (*this).op_ as RegexpOp {
            kRegexpCapture => {
                let p_2 = *(*this).name_();
                if !p_2.is_null() {
                    <basic_string<i8>>::__Cr_dtor_8796b(p_2);
                    rt::operator_delete(p_2 as *mut rt::c_void);
                }
            }
            kRegexpLiteralString => {
                let p_3 = *(*this).runes_();
                if !p_3.is_null() {
                    rt::operator_delete(p_3 as *mut rt::c_void);
                }
            }
            kRegexpCharClass => {
                if !(*this).cc_.is_null() {
                    CharClass::Delete((*this).cc_);
                }
                if !(*this).ccb_.is_null() {
                    CharClassBuilder::dtor((*this).ccb_);
                    rt::operator_delete((*this).ccb_ as *mut rt::c_void);
                }
            }
            _ => {}
        }
    }

    /// If it's possible to destroy this regexp without recurring,
    /// do so and return true.  Else return false.
    pub unsafe fn QuickDestroy(this: *mut Self) -> bool {
        if (*this).nsub_ == 0 {
            if !this.is_null() {
                Self::dtor(this);
                rt::operator_delete(this as *mut rt::c_void);
            }
            return true;
        }
        false
    }
}

/// Similar to EmptyStorage in re2.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefStorage {
    pub ref_mutex: Mutex,
    pub ref_map: flat_hash_map_Regexp_ptr_i32_2156,
}

impl RefStorage {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { ref_mutex: Mutex::new(), ref_map: flat_hash_map_Regexp_ptr_i32_2156::absl_new_62f29() }
    }
}

pub static ref_storage: rt::Aligned<rt::Align8<()>, rt::Global<[i8; size_of::<RefStorage>()]>> =
    rt::Aligned::new(rt::Global::zeroed());

#[inline]
pub unsafe fn ref_mutex() -> *mut Mutex { &raw mut (*(ref_storage.p() as *mut RefStorage)).ref_mutex }

#[inline]
pub unsafe fn ref_map() -> *mut flat_hash_map_Regexp_ptr_i32_2156 {
    &raw mut (*(ref_storage.p() as *mut RefStorage)).ref_map
}

impl Regexp {
    /// For testing.
    pub unsafe fn Ref(this: *mut Self) -> i32 {
        if (*this).ref_ < Self::kMaxRef {
            return (*this).ref_ as i32;
        }
        rt::local!(l, MutexLock);
        MutexLock::ctor(l, ref_mutex());
        let _l = rt::guard(l);
        *raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32::op_index_Regexp_ptr_b357(
            ref_map() as *mut raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
            &mut { this },
        )
    }

    /// Increments reference count, returns object as convenience.
    pub unsafe fn Incref(this: *mut Self) -> *mut Self {
        if (*this).ref_ as i32 >= Self::kMaxRef as i32 - 1 {
            absl_call_once_Lambda_once_flag_ref_Lambda_ref_215_eb59d(
                Regexp_Incref_ref_once.p(),
                &mut Regexp_Incref_Lambda { _empty: 0 },
            );
            // Store ref count in overflow map.
            rt::local!(l, MutexLock);
            MutexLock::ctor(l, ref_mutex());
            let _l = rt::guard(l);
            if (*this).ref_ == Self::kMaxRef {
                // already overflowed
                {
                    let mut t_2 = rt::room!(*mut Self);
                    let p_1 = raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32::op_index_Regexp_ptr_b357(
                        ref_map() as *mut raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
                        {
                            t_2 = { this };
                            &raw mut t_2
                        },
                    );
                    *p_1 = (*p_1).wrapping_add(1);
                }
            } else {
                // overflowing now
                *raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32::op_index_Regexp_ptr_b357(
                    ref_map() as *mut raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
                    &mut { this },
                ) = Self::kMaxRef as i32;
                (*this).ref_ = Self::kMaxRef;
            }
            return this;
        }
        (*this).ref_ = (*this).ref_.wrapping_add(1);
        this
    }
}

pub static Regexp_Incref_ref_once: rt::Global<once_flag> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_Incref_Lambda {
    pub _empty: u8,
}

impl Regexp_Incref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::new_at(ref_storage.p() as *mut RefStorage, RefStorage::new()); }
}

impl Regexp {
    /// Decrements reference count and deletes this object if count reaches 0.
    pub unsafe fn Decref(this: *mut Self) {
        if (*this).ref_ == Self::kMaxRef {
            // Ref count is stored in overflow map.
            rt::local!(l, MutexLock);
            MutexLock::ctor(l, ref_mutex());
            let _l = rt::guard(l);
            let r = (*raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32::op_index_Regexp_ptr_b357(
                ref_map() as *mut raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
                &mut { this },
            ))
            .wrapping_sub(1);
            if r < Self::kMaxRef as i32 {
                (*this).ref_ = r as u16;
                raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::erase_Regexp_ptr(&raw mut (*ref_map()).base.base, &{
                    this
                });
            } else {
                *raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32::op_index_Regexp_ptr_b357(
                    ref_map() as *mut raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
                    &mut { this },
                ) = r;
            }
            return;
        }
        (*this).ref_ = (*this).ref_.wrapping_sub(1);
        if (*this).ref_ == 0 {
            Self::Destroy(this);
        }
    }

    /// Deletes this object; ref count has count reached 0.
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::QuickDestroy(this) {
            return;
        }
        // Handle recursive Destroy with explicit stack
        // to avoid arbitrarily deep recursion on process stack [sigh].
        (*this).down_ = std::ptr::null_mut::<Self>();
        let mut stack = this;
        while !stack.is_null() {
            let re = stack;
            stack = (*re).down_;
            if (*re).ref_ != 0 {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                        159,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_u16(
                        LogMessage::op_shl_i8_array_ref::<21>(
                            LogMessage::InternalStream(t_1.live()),
                            c"Bad reference count ".as_ptr() as *const [i8; 21],
                        ),
                        (*re).ref_,
                    ));
                }
            }
            if (*re).nsub_ > 0 {
                let subs = Self::sub(re);
                let mut i: i32 = 0;
                while i < (*re).nsub_ as i32 {
                    'next: {
                        let sub = *subs.offset(i as isize);
                        if sub.is_null() {
                            break 'next;
                        }
                        if (*sub).ref_ == Self::kMaxRef {
                            Self::Decref(sub);
                        } else {
                            (*sub).ref_ = (*sub).ref_.wrapping_sub(1);
                        }
                        if (*sub).ref_ == 0 && !Self::QuickDestroy(sub) {
                            (*sub).down_ = stack;
                            stack = sub;
                        }
                    }
                    i = i.wrapping_add(1);
                }
                if (*re).nsub_ > 1 {
                    if !subs.is_null() {
                        rt::operator_delete(subs as *mut rt::c_void);
                    }
                }
                (*re).nsub_ = 0;
            }
            if !re.is_null() {
                Self::dtor(re);
                rt::operator_delete(re as *mut rt::c_void);
            }
        }
    }

    /// Add Rune to LiteralString
    pub unsafe fn AddRuneToString(this: *mut Self, r: i32) {
        if *(*this).nrunes_() == 0 {
            // start with 8
            *(*this).runes_() = rt::operator_new(size_of::<[i32; 8]>()) as *mut i32;
        } else if *(*this).nrunes_() >= 8 && (*(*this).nrunes_() & (*(*this).nrunes_()).wrapping_sub(1)) == 0 {
            // double on powers of two
            let old = *(*this).runes_();
            *(*this).runes_() =
                rt::operator_new(rt::array_size::<i32>((*(*this).nrunes_()).wrapping_mul(2) as usize, 0)) as *mut i32;
            let mut i: i32 = 0;
            while i < *(*this).nrunes_() {
                *(*(*this).runes_()).offset(i as isize) = *old.offset(i as isize);
                i = i.wrapping_add(1);
            }
            if !old.is_null() {
                rt::operator_delete(old as *mut rt::c_void);
            }
        }
        *(*(*this).runes_()).offset({
            let p_4 = (*this).nrunes_();
            let v_5 = *p_4;
            *p_4 = v_5.wrapping_add(1);
            v_5
        } as isize) = r;
    }

    pub unsafe fn HaveMatch(match_id: i32, flags: Regexp_ParseFlags) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, kRegexpHaveMatch, flags);
        *(*re).match_id_() = match_id;
        re
    }

    /// Constructor that generates a Star, Plus or Quest,
    /// squashing the pair if sub is also a Star, Plus or Quest.
    pub unsafe fn StarPlusOrQuest(op: RegexpOp, sub: *mut Self, flags: Regexp_ParseFlags) -> *mut Self {
        // Squash **, ++ and ??.
        if op == Self::op(sub) && flags == Self::parse_flags(sub) {
            return sub;
        }
        // Squash *+, *?, +*, +?, ?* and ?+. They all squash to *, so because
        // op is Star/Plus/Quest, we just have to check that sub->op() is too.
        if (Self::op(sub) == kRegexpStar || Self::op(sub) == kRegexpPlus || Self::op(sub) == kRegexpQuest)
            && flags == Self::parse_flags(sub)
        {
            // If sub is Star, no need to rewrite it.
            if Self::op(sub) == kRegexpStar {
                return sub;
            }
            // Rewrite sub to Star.
            let re = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(re, kRegexpStar, flags);
            Self::AllocSub(re, 1);
            *Self::sub(re).add(0) = Self::Incref(*Self::sub(sub).add(0));
            Self::Decref(sub); // We didn't consume the reference after all.
            return re;
        }
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, op, flags);
        Self::AllocSub(re, 1);
        *Self::sub(re).add(0) = sub;
        re
    }

    /// Convenience functions.  They consume the passed reference,
    /// so in many cases you should use, e.g., Plus(re->Incref(), flags).
    /// They do not consume allocated arrays like subs or runes.
    pub unsafe fn Plus(sub: *mut Self, flags: Regexp_ParseFlags) -> *mut Self {
        Self::StarPlusOrQuest(kRegexpPlus, sub, flags)
    }

    pub unsafe fn Star(sub: *mut Self, flags: Regexp_ParseFlags) -> *mut Self {
        Self::StarPlusOrQuest(kRegexpStar, sub, flags)
    }

    pub unsafe fn Quest(sub: *mut Self, flags: Regexp_ParseFlags) -> *mut Self {
        Self::StarPlusOrQuest(kRegexpQuest, sub, flags)
    }

    /// Constructor that generates a concatenation or alternation,
    /// enforcing the limit on the number of subexpressions for
    /// a particular Regexp.
    pub unsafe fn ConcatOrAlternate(
        op: RegexpOp,
        mut sub: *mut *mut Self,
        mut nsub: i32,
        flags: Regexp_ParseFlags,
        can_factor: bool,
    ) -> *mut Self {
        if nsub == 1 {
            return *sub.add(0);
        }
        if nsub == 0 {
            if op == kRegexpAlternate {
                let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
                Self::ctor(p_1, kRegexpNoMatch, flags);
                return p_1;
            } else {
                let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
                Self::ctor(p_2, kRegexpEmptyMatch, flags);
                return p_2;
            }
        }
        let mut subcopy = PODArray::<*mut Self>::new();
        let _subcopy = rt::guard(&raw mut subcopy);
        if op == kRegexpAlternate && can_factor {
            // Going to edit sub; make a copy so we don't step on caller.
            PODArray::<*mut Self>::op_assign(&raw mut subcopy, &mut rt::scoped(PODArray::<*mut Self>::new_i32(nsub)).0);
            rt::memmove(
                subcopy.data() as *mut rt::c_void,
                sub as *const rt::c_void,
                (nsub as usize).wrapping_mul(size_of::<*mut Self>()),
            );
            sub = subcopy.data();
            nsub = Self::FactorAlternation(sub, nsub, flags);
            if nsub == 1 {
                let re = *sub.add(0);
                return re;
            }
        }
        if nsub > Self::kMaxNsub as i32 {
            // Too many subexpressions to fit in a single Regexp.
            // Make a two-level tree.  Two levels gets us to 65535^2.
            let nbigsub = nsub.wrapping_add(Self::kMaxNsub as i32).wrapping_sub(1) / Self::kMaxNsub as i32;
            let re = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(re, op, flags);
            Self::AllocSub(re, nbigsub);
            let subs = Self::sub(re);
            for i in 0..nbigsub.wrapping_sub(1) {
                *subs.offset(i as isize) = Self::ConcatOrAlternate(
                    op,
                    sub.offset(i.wrapping_mul(Self::kMaxNsub as i32) as isize),
                    Self::kMaxNsub as i32,
                    flags,
                    false,
                );
            }
            *subs.offset(nbigsub.wrapping_sub(1) as isize) = Self::ConcatOrAlternate(
                op,
                sub.offset(nbigsub.wrapping_sub(1).wrapping_mul(Self::kMaxNsub as i32) as isize),
                nsub.wrapping_sub(nbigsub.wrapping_sub(1).wrapping_mul(Self::kMaxNsub as i32)),
                flags,
                false,
            );
            return re;
        }
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, op, flags);
        Self::AllocSub(re, nsub);
        let subs = Self::sub(re);
        for i in 0..nsub {
            *subs.offset(i as isize) = *sub.offset(i as isize);
        }
        re
    }

    pub unsafe fn Concat(sub: *mut *mut Self, nsub: i32, flags: Regexp_ParseFlags) -> *mut Self {
        Self::ConcatOrAlternate(kRegexpConcat, sub, nsub, flags, false)
    }

    pub unsafe fn Alternate(sub: *mut *mut Self, nsub: i32, flags: Regexp_ParseFlags) -> *mut Self {
        Self::ConcatOrAlternate(kRegexpAlternate, sub, nsub, flags, true)
    }

    /// Like Alternate but does not factor out common prefixes.
    pub unsafe fn AlternateNoFactor(sub: *mut *mut Self, nsub: i32, flags: Regexp_ParseFlags) -> *mut Self {
        Self::ConcatOrAlternate(kRegexpAlternate, sub, nsub, flags, false)
    }

    pub unsafe fn Capture(sub: *mut Self, flags: Regexp_ParseFlags, cap: i32) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, kRegexpCapture, flags);
        Self::AllocSub(re, 1);
        *Self::sub(re).add(0) = sub;
        *(*re).cap_() = cap;
        re
    }

    pub unsafe fn Repeat(sub: *mut Self, flags: Regexp_ParseFlags, min: i32, max: i32) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, kRegexpRepeat, flags);
        Self::AllocSub(re, 1);
        *Self::sub(re).add(0) = sub;
        *(*re).min_() = min;
        *(*re).max_() = max;
        re
    }

    pub unsafe fn NewLiteral(rune: i32, flags: Regexp_ParseFlags) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, kRegexpLiteral, flags);
        *(*re).rune_() = rune;
        re
    }

    pub unsafe fn LiteralString(runes: *mut i32, nrunes: i32, flags: Regexp_ParseFlags) -> *mut Self {
        if nrunes <= 0 {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1, kRegexpEmptyMatch, flags);
            return p_1;
        }
        if nrunes == 1 {
            return Self::NewLiteral(*runes.add(0), flags);
        }
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, kRegexpLiteralString, flags);
        for i in 0..nrunes {
            Self::AddRuneToString(re, *runes.offset(i as isize));
        }
        re
    }

    pub unsafe fn NewCharClass(cc: *mut CharClass, flags: Regexp_ParseFlags) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(re, kRegexpCharClass, flags);
        (*re).cc_ = cc;
        re
    }

    /// Swaps this with that, in place.
    pub unsafe fn Swap(this: *mut Self, that: *mut Self) {
        // Regexp is not trivially copyable, so we cannot freely copy it with
        // memmove(3), but swapping objects like so is safe for our purposes.
        rt::local!(tmp, [i8; size_of::<Self>()]);
        let vthis = this as *mut rt::c_void;
        let vthat = that as *mut rt::c_void;
        rt::memmove_inline(tmp as *mut rt::c_void, vthis, size_of::<Self>());
        rt::memmove_inline(vthis, vthat, size_of::<Self>());
        rt::memmove_inline(vthat, tmp as *const rt::c_void, size_of::<Self>());
    }
}

/// Tests equality of all top-level structure but not subregexps.
pub unsafe fn TopEqual(a: *mut Regexp, b: *mut Regexp) -> bool {
    if Regexp::op(a) != Regexp::op(b) {
        return false;
    }
    match Regexp::op(a) {
        kRegexpNoMatch
        | kRegexpEmptyMatch
        | kRegexpAnyChar
        | kRegexpAnyByte
        | kRegexpBeginLine
        | kRegexpEndLine
        | kRegexpWordBoundary
        | kRegexpNoWordBoundary
        | kRegexpBeginText => return true,
        kRegexpEndText => {
            // The parse flags remember whether it's \z or (?-m:$),
            // which matters when testing against PCRE.
            return op_and(op_xor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::WasDollar) == 0;
        }
        kRegexpLiteral => {
            return Regexp::rune(a) == Regexp::rune(b)
                && op_and(op_xor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::FoldCase) == 0;
        }
        kRegexpLiteralString => {
            return Regexp::nrunes(a) == Regexp::nrunes(b)
                && op_and(op_xor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::FoldCase) == 0
                && rt::memcmp(
                    Regexp::runes(a) as *const rt::c_void,
                    Regexp::runes(b) as *const rt::c_void,
                    (Regexp::nrunes(a) as usize).wrapping_mul(size_of::<i32>()),
                ) == 0;
        }
        kRegexpAlternate | kRegexpConcat => return Regexp::nsub(a) == Regexp::nsub(b),
        kRegexpStar | kRegexpPlus | kRegexpQuest => {
            return op_and(op_xor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::NonGreedy) == 0;
        }
        kRegexpRepeat => {
            return op_and(op_xor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::NonGreedy) == 0
                && Regexp::min(a) == Regexp::min(b)
                && Regexp::max(a) == Regexp::max(b);
        }
        kRegexpCapture => {
            if Regexp::name(a).is_null() || Regexp::name(b).is_null() {
                // One pointer is null, so the other pointer should also be null.
                return Regexp::cap(a) == Regexp::cap(b) && Regexp::name(a) == Regexp::name(b);
            } else {
                // Neither pointer is null, so compare the pointees for equality.
                return Regexp::cap(a) == Regexp::cap(b)
                    && op_eq_i8_char_traits_i8_allocator_i8_string_ref(Regexp::name(a), Regexp::name(b));
            }
        }
        kRegexpHaveMatch => return Regexp::match_id(a) == Regexp::match_id(b),
        kRegexpCharClass => {
            let acc = Regexp::cc(a);
            let bcc = Regexp::cc(b);
            return CharClass::size(acc) == CharClass::size(bcc)
                && rt::ptr_diff(CharClass::end(acc), CharClass::begin(acc))
                    == rt::ptr_diff(CharClass::end(bcc), CharClass::begin(bcc))
                && rt::memcmp(
                    CharClass::begin(acc) as *const rt::c_void,
                    CharClass::begin(bcc) as *const rt::c_void,
                    (rt::ptr_diff(CharClass::end(acc), CharClass::begin(acc)) as usize)
                        .wrapping_mul(size_of::<RuneRange>()),
                ) == 0;
        }
        _ => {}
    }
    {
        rt::temp!(t_1, LogMessage);
        ctor_i8_ptr_i32_LogSeverity(t_1.p(), c"../../third_party/re2/src/re2/regexp.cc".as_ptr(), 426, kLogDebugFatal);
        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
            LogMessage::op_shl_i8_array_ref::<33>(
                LogMessage::InternalStream(t_1.live()),
                c"Unexpected op in Regexp::Equal: ".as_ptr() as *const [i8; 33],
            ),
            &Regexp::op(a),
        ));
    }
    false
}

impl Regexp {
    /// Is a == b?  Only efficient on regexps that have not been through
    /// Simplify yet - the expansion of a kRegexpRepeat will make this
    /// take a long time.  Do not call on such regexps, hence private.
    pub unsafe fn Equal(mut a: *mut Self, mut b: *mut Self) -> bool {
        if a.is_null() || b.is_null() {
            return a == b;
        }
        if !TopEqual(a, b) {
            return false;
        }
        // Fast path:
        // return without allocating vector if there are no subregexps.
        match Self::op(a) {
            kRegexpAlternate | kRegexpConcat | kRegexpStar | kRegexpPlus | kRegexpQuest | kRegexpRepeat
            | kRegexpCapture => {}
            _ => return true,
        }
        // Committed to doing real work.
        // The stack (vector) has pairs of regexps waiting to
        // be compared.  The regexps are only equal if
        // all the pairs end up being equal.
        let mut stk = vector_Regexp_ptr::new();
        let _stk = rt::guard(&raw mut stk);
        loop {
            // Invariant: TopEqual(a, b) == true.
            let mut a2 = std::ptr::null_mut::<Self>();
            let mut b2 = std::ptr::null_mut::<Self>();
            match Self::op(a) {
                kRegexpAlternate | kRegexpConcat => {
                    let mut i: i32 = 0;
                    while i < Self::nsub(a) {
                        a2 = *Self::sub(a).offset(i as isize);
                        b2 = *Self::sub(b).offset(i as isize);
                        if !TopEqual(a2, b2) {
                            return false;
                        }
                        vector_Regexp_ptr::__Cr_push_back_T_7444b(&raw mut stk, a2);
                        vector_Regexp_ptr::__Cr_push_back_T_7444b(&raw mut stk, b2);
                        i = i.wrapping_add(1);
                    }
                }
                kRegexpStar | kRegexpPlus | kRegexpQuest | kRegexpRepeat | kRegexpCapture => {
                    a2 = *Self::sub(a).add(0);
                    b2 = *Self::sub(b).add(0);
                    if !TopEqual(a2, b2) {
                        return false;
                    }
                    // Really:
                    //   stk.push_back(a2);
                    //   stk.push_back(b2);
                    //   break;
                    // but faster to assign directly and loop.
                    a = a2;
                    b = b2;
                    continue;
                }
                _ => {}
            }
            let n = vector_Regexp_ptr::size(&raw const stk);
            if n == 0 {
                break;
            }
            a = *vector_Regexp_ptr::op_index(&raw mut stk, n.wrapping_sub(2));
            b = *vector_Regexp_ptr::op_index(&raw mut stk, n.wrapping_sub(1));
            vector_Regexp_ptr::__Cr_resize_usize_7584b(&raw mut stk, n.wrapping_sub(2));
        }
        true
    }
}

/// Keep in sync with enum RegexpStatusCode in regexp.h
pub static kErrorStrings: rt::Global<[*const i8; 15]> = rt::Global::new([
    c"no error".as_ptr(),
    c"unexpected error".as_ptr(),
    c"invalid escape sequence".as_ptr(),
    c"invalid character class".as_ptr(),
    c"invalid character class range".as_ptr(),
    c"missing ]".as_ptr(),
    c"missing )".as_ptr(),
    c"unexpected )".as_ptr(),
    c"trailing \\".as_ptr(),
    c"no argument for repetition operator".as_ptr(),
    c"invalid repetition size".as_ptr(),
    c"bad repetition operator".as_ptr(),
    c"invalid perl operator".as_ptr(),
    c"invalid UTF-8".as_ptr(),
    c"invalid named capture group".as_ptr(),
]);

impl RegexpStatus {
    /// Returns text equivalent of code, e.g.:
    ///   "Bad character class"
    pub unsafe fn CodeText(ret: *mut basic_string<i8>, mut code: RegexpStatusCode) {
        if (code as i32) < 0 || code as usize >= rt::len(kErrorStrings.p()) {
            code = kRegexpInternalError;
        }
        <basic_string<i8>>::ctor_0(
            ret,
            *(kErrorStrings.p() as *mut *const i8).offset(code as isize),
            rt::zeroed!(allocator<i8>),
        );
    }

    /// Returns text describing error, e.g.:
    ///   "Bad character class: [z-a]"
    pub unsafe fn Text(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).error_arg_.empty() {
            Self::CodeText(ret, (*this).code_);
            return;
        }
        <basic_string<i8>>::ctor(ret);
        let _s = rt::guard(ret);
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::CodeText(t_1.p(), (*this).code_);
            <basic_string<i8>>::append_string_ref(ret, t_1.live());
        }
        <basic_string<i8>>::append(ret, c": ".as_ptr());
        <basic_string<i8>>::append_i8_ptr_usize(ret, (*this).error_arg_.data(), (*this).error_arg_.size());
        core::mem::forget(_s);
    }

    /// Copies state from status.
    pub unsafe fn Copy_(this: *mut Self, status: *const Self) {
        (*this).code_ = (*status).code_;
        (*this).error_arg_ = (*status).error_arg_;
    }
}

/// Walker subclass to count capturing parens in regexp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumCapturesWalker {
    pub base: Regexp_Walker<i32>,
    pub ncapture_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumCapturesWalker_vtable {
    pub destroy: unsafe fn(*mut NumCapturesWalker),
    pub delete: unsafe fn(*mut NumCapturesWalker),
    pub PreVisit: unsafe fn(*mut NumCapturesWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub PostVisit: unsafe fn(*mut NumCapturesWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub Copy_: unsafe fn(*mut NumCapturesWalker, i32) -> i32,
    pub ShortVisit: unsafe fn(*mut NumCapturesWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for NumCapturesWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut NumCapturesWalker) { NumCapturesWalker::dtor(this) }
}

pub static NumCapturesWalker_VTABLE: rt::Const<(rt::VTable<NumCapturesWalker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NumCapturesWalker_vtable {
            destroy: NumCapturesWalker::dtor,
            delete: |p0| unsafe {
                NumCapturesWalker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: NumCapturesWalker::PreVisit,
            PostVisit: |p0, p1, p2, p3, p4, p5| unsafe {
                Regexp_Walker::<i32>::PostVisit(p0 as *mut Regexp_Walker<i32>, p1, p2, p3, p4, p5)
            },
            Copy_: |p0, p1| unsafe { Regexp_Walker::<i32>::Copy_(p0 as *mut Regexp_Walker<i32>, p1) },
            ShortVisit: NumCapturesWalker::ShortVisit,
        },
    },));

impl NumCapturesWalker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Regexp_Walker::<i32>::re2_dtor_bd4dd(this as *mut Regexp_Walker<i32>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<i32>), ncapture_: 0 };
        Regexp_Walker::<i32>::re2_ctor_af455(&raw mut this as *mut Regexp_Walker<i32>);
        this.base.vptr = &raw const NumCapturesWalker_VTABLE.0.0.slots as *const rt::Table;
        this.ncapture_ = 0;
        this
    }

    #[inline]
    pub unsafe fn ncapture(this: *mut Self) -> i32 { (*this).ncapture_ }

    #[inline]
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, ignored: i32, stop: *mut bool) -> i32 {
        if Regexp::op(re) == kRegexpCapture {
            (*this).ncapture_ = (*this).ncapture_.wrapping_add(1);
        }
        ignored
    }

    #[inline]
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, ignored: i32) -> i32 {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                567,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                LogMessage::InternalStream(t_1.live()),
                c"NumCapturesWalker::ShortVisit called".as_ptr() as *const [i8; 37],
            ));
        }
        ignored
    }
}

impl Regexp {
    /// Returns the number of capturing groups in the regexp.
    pub unsafe fn NumCaptures(this: *mut Self) -> i32 {
        let mut w = NumCapturesWalker::new();
        let _w = rt::guard(&raw mut w);
        Regexp_Walker::<i32>::Walk(&raw mut w.base, this, 0);
        NumCapturesWalker::ncapture(&raw mut w)
    }
}

/// Walker class to build map of named capture groups and their indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedCapturesWalker {
    pub base: Regexp_Walker<i32>,
    pub map_: *mut map_string_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedCapturesWalker_vtable {
    pub destroy: unsafe fn(*mut NamedCapturesWalker),
    pub delete: unsafe fn(*mut NamedCapturesWalker),
    pub PreVisit: unsafe fn(*mut NamedCapturesWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub PostVisit: unsafe fn(*mut NamedCapturesWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub Copy_: unsafe fn(*mut NamedCapturesWalker, i32) -> i32,
    pub ShortVisit: unsafe fn(*mut NamedCapturesWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for NamedCapturesWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamedCapturesWalker) { NamedCapturesWalker::dtor(this) }
}

pub static NamedCapturesWalker_VTABLE: rt::Const<(rt::VTable<NamedCapturesWalker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NamedCapturesWalker_vtable {
            destroy: NamedCapturesWalker::dtor,
            delete: |p0| unsafe {
                NamedCapturesWalker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: NamedCapturesWalker::PreVisit,
            PostVisit: |p0, p1, p2, p3, p4, p5| unsafe {
                Regexp_Walker::<i32>::PostVisit(p0 as *mut Regexp_Walker<i32>, p1, p2, p3, p4, p5)
            },
            Copy_: |p0, p1| unsafe { Regexp_Walker::<i32>::Copy_(p0 as *mut Regexp_Walker<i32>, p1) },
            ShortVisit: NamedCapturesWalker::ShortVisit,
        },
    },));

impl NamedCapturesWalker {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<i32>), map_: std::ptr::null_mut::<map_string_i32>() };
        Regexp_Walker::<i32>::re2_ctor_af455(&raw mut this as *mut Regexp_Walker<i32>);
        this.base.vptr = &raw const NamedCapturesWalker_VTABLE.0.0.slots as *const rt::Table;
        this.map_ = std::ptr::null_mut::<map_string_i32>();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const NamedCapturesWalker_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).map_.is_null() {
            map_string_i32::__Cr_dtor_10063((*this).map_);
            rt::operator_delete((*this).map_ as *mut rt::c_void);
        }
        Regexp_Walker::<i32>::re2_dtor_bd4dd(this as *mut Regexp_Walker<i32>);
    }

    #[inline]
    pub unsafe fn TakeMap(this: *mut Self) -> *mut map_string_i32 {
        let m = (*this).map_;
        (*this).map_ = std::ptr::null_mut::<map_string_i32>();
        m
    }

    #[inline]
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, ignored: i32, stop: *mut bool) -> i32 {
        if Regexp::op(re) == kRegexpCapture && !Regexp::name(re).is_null() {
            // Allocate map once we find a name.
            if (*this).map_.is_null() {
                let p_1 = rt::operator_new(size_of::<map_string_i32>()) as *mut map_string_i32;
                map_string_i32::ctor(p_1);
                (*this).map_ = p_1;
            }
            // Record first occurrence of each name.
            // (The rule is that if you have the same name
            // multiple times, only the leftmost one counts.)
            {
                let mut t_3 = rt::room!(i32);
                rt::temp!(t_2, pair_const_string_i32);
                map_string_i32::insert_pair_const_string_i32_ref((*this).map_, {
                    pair_const_string_i32::__Cr_ctor_string_ref_T_155_d60c1(t_2.p(), Regexp::name(re), {
                        t_3 = Regexp::cap(re);
                        &raw mut t_3
                    });
                    t_2.live()
                });
            }
        }
        ignored
    }

    #[inline]
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, ignored: i32) -> i32 {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                614,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<39>(
                LogMessage::InternalStream(t_1.live()),
                c"NamedCapturesWalker::ShortVisit called".as_ptr() as *const [i8; 39],
            ));
        }
        ignored
    }
}

impl Regexp {
    /// Returns a map from names to capturing group indices,
    /// or NULL if the regexp contains no named capture groups.
    /// The caller is responsible for deleting the map.
    pub unsafe fn NamedCaptures(this: *mut Self) -> *mut map_string_i32 {
        let mut w = NamedCapturesWalker::new();
        let _w = rt::guard(&raw mut w);
        Regexp_Walker::<i32>::Walk(&raw mut w.base, this, 0);
        NamedCapturesWalker::TakeMap(&raw mut w)
    }
}

/// Walker class to build map from capture group indices to their names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureNamesWalker {
    pub base: Regexp_Walker<i32>,
    pub map_: *mut map_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureNamesWalker_vtable {
    pub destroy: unsafe fn(*mut CaptureNamesWalker),
    pub delete: unsafe fn(*mut CaptureNamesWalker),
    pub PreVisit: unsafe fn(*mut CaptureNamesWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub PostVisit: unsafe fn(*mut CaptureNamesWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub Copy_: unsafe fn(*mut CaptureNamesWalker, i32) -> i32,
    pub ShortVisit: unsafe fn(*mut CaptureNamesWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for CaptureNamesWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureNamesWalker) { CaptureNamesWalker::dtor(this) }
}

pub static CaptureNamesWalker_VTABLE: rt::Const<(rt::VTable<CaptureNamesWalker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CaptureNamesWalker_vtable {
            destroy: CaptureNamesWalker::dtor,
            delete: |p0| unsafe {
                CaptureNamesWalker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: CaptureNamesWalker::PreVisit,
            PostVisit: |p0, p1, p2, p3, p4, p5| unsafe {
                Regexp_Walker::<i32>::PostVisit(p0 as *mut Regexp_Walker<i32>, p1, p2, p3, p4, p5)
            },
            Copy_: |p0, p1| unsafe { Regexp_Walker::<i32>::Copy_(p0 as *mut Regexp_Walker<i32>, p1) },
            ShortVisit: CaptureNamesWalker::ShortVisit,
        },
    },));

impl CaptureNamesWalker {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<i32>), map_: std::ptr::null_mut::<map_i32_string>() };
        Regexp_Walker::<i32>::re2_ctor_af455(&raw mut this as *mut Regexp_Walker<i32>);
        this.base.vptr = &raw const CaptureNamesWalker_VTABLE.0.0.slots as *const rt::Table;
        this.map_ = std::ptr::null_mut::<map_i32_string>();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CaptureNamesWalker_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).map_.is_null() {
            map_i32_string::__Cr_dtor_36a41((*this).map_);
            rt::operator_delete((*this).map_ as *mut rt::c_void);
        }
        Regexp_Walker::<i32>::re2_dtor_bd4dd(this as *mut Regexp_Walker<i32>);
    }

    #[inline]
    pub unsafe fn TakeMap(this: *mut Self) -> *mut map_i32_string {
        let m = (*this).map_;
        (*this).map_ = std::ptr::null_mut::<map_i32_string>();
        m
    }

    #[inline]
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, ignored: i32, stop: *mut bool) -> i32 {
        if Regexp::op(re) == kRegexpCapture && !Regexp::name(re).is_null() {
            // Allocate map once we find a name.
            if (*this).map_.is_null() {
                let p_1 = rt::operator_new(size_of::<map_i32_string>()) as *mut map_i32_string;
                map_i32_string::ctor(p_1);
                (*this).map_ = p_1;
            }
            let a_2 = Regexp::name(re);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                map_i32_string::__Cr_op_index_i32_ref_82633((*this).map_, &mut Regexp::cap(re)),
                a_2,
            );
        }
        ignored
    }

    #[inline]
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, ignored: i32) -> i32 {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                658,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<38>(
                LogMessage::InternalStream(t_1.live()),
                c"CaptureNamesWalker::ShortVisit called".as_ptr() as *const [i8; 38],
            ));
        }
        ignored
    }
}

impl Regexp {
    /// Returns a map from capturing group indices to capturing group
    /// names or NULL if the regexp contains no named capture groups. The
    /// caller is responsible for deleting the map.
    pub unsafe fn CaptureNames(this: *mut Self) -> *mut map_i32_string {
        let mut w = CaptureNamesWalker::new();
        let _w = rt::guard(&raw mut w);
        Regexp_Walker::<i32>::Walk(&raw mut w.base, this, 0);
        CaptureNamesWalker::TakeMap(&raw mut w)
    }
}

pub unsafe fn ConvertRunesToBytes(latin1: bool, runes: *mut i32, nrunes: i32, bytes: *mut basic_string<i8>) {
    if latin1 {
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(bytes, nrunes as usize);
        for i in 0..nrunes {
            *<basic_string<i8>>::__Cr_op_index_usize_7901d(bytes, i as usize) = *runes.offset(i as isize) as i8;
        }
    } else {
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(bytes, nrunes.wrapping_mul(UTFmax as i32) as usize); // worst case
        let mut p = <basic_string<i8>>::__Cr_op_index_usize_7901d(bytes, 0);
        for i in 0..nrunes {
            p = p.offset(runetochar(p, runes.offset(i as isize)) as isize);
        }
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(
            bytes,
            rt::ptr_diff(p, <basic_string<i8>>::__Cr_op_index_usize_7901d(bytes, 0)) as usize,
        );
        <basic_string<i8>>::shrink_to_fit(bytes);
    }
}

impl Regexp {
    /// Whether every match of this regexp must be anchored and
    /// begin with a non-empty fixed string (perhaps after ASCII
    /// case-folding).  If so, returns the prefix and the sub-regexp that
    /// follows it.
    /// Callers should expect *prefix, *foldcase and *suffix to be "zeroed"
    /// regardless of the return value.
    /// Determines whether regexp matches must be anchored
    /// with a fixed string prefix.  If so, returns the prefix and
    /// the regexp that remains after the prefix.  The prefix might
    /// be ASCII case-insensitive.
    pub unsafe fn RequiredPrefix(
        this: *mut Self,
        prefix: *mut basic_string<i8>,
        foldcase: *mut bool,
        suffix: *mut *mut Self,
    ) -> bool {
        <basic_string<i8>>::clear(prefix);
        *foldcase = false;
        *suffix = std::ptr::null_mut::<Self>();
        // No need for a walker: the regexp must be of the form
        // 1. some number of ^ anchors
        // 2. a literal char or string
        // 3. the rest
        if (*this).op_ as i32 != kRegexpConcat as i32 {
            return false;
        }
        let mut i: i32 = 0;
        while i < (*this).nsub_ as i32 && (**Self::sub(this).offset(i as isize)).op_ as i32 == kRegexpBeginText as i32 {
            i = i.wrapping_add(1);
        }
        if i == 0 || i >= (*this).nsub_ as i32 {
            return false;
        }
        let re = *Self::sub(this).offset(i as isize);
        if (*re).op_ as i32 != kRegexpLiteral as i32 && (*re).op_ as i32 != kRegexpLiteralString as i32 {
            return false;
        }
        i = i.wrapping_add(1);
        if i < (*this).nsub_ as i32 {
            let mut j = i;
            while j < (*this).nsub_ as i32 {
                Self::Incref(*Self::sub(this).offset(j as isize));
                j = j.wrapping_add(1);
            }
            *suffix = Self::Concat(
                Self::sub(this).offset(i as isize),
                ((*this).nsub_ as i32).wrapping_sub(i),
                Self::parse_flags(this),
            );
        } else {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1, kRegexpEmptyMatch, Self::parse_flags(this));
            *suffix = p_1;
        }
        let latin1 = op_and(Self::parse_flags(re), Self::Latin1) != 0;
        let runes: *mut i32 = if (*re).op_ as i32 == kRegexpLiteral as i32 { (*re).rune_() } else { *(*re).runes_() };
        let nrunes: i32 = if (*re).op_ as i32 == kRegexpLiteral as i32 { 1 } else { *(*re).nrunes_() };
        ConvertRunesToBytes(latin1, runes, nrunes, prefix);
        *foldcase = op_and(Self::parse_flags(re), Self::FoldCase) != 0;
        true
    }

    /// Whether every match of this regexp must be unanchored and
    /// begin with a non-empty fixed string (perhaps after ASCII
    /// case-folding).  If so, returns the prefix.
    /// Callers should expect *prefix and *foldcase to be "zeroed"
    /// regardless of the return value.
    /// Determines whether regexp matches must be unanchored
    /// with a fixed string prefix.  If so, returns the prefix.
    /// The prefix might be ASCII case-insensitive.
    pub unsafe fn RequiredPrefixForAccel(this: *mut Self, prefix: *mut basic_string<i8>, foldcase: *mut bool) -> bool {
        <basic_string<i8>>::clear(prefix);
        *foldcase = false;
        // No need for a walker: the regexp must either begin with or be
        // a literal char or string. We "see through" capturing groups,
        // but make no effort to glue multiple prefix fragments together.
        let mut re: *mut Self = if (*this).op_ as i32 == kRegexpConcat as i32 && (*this).nsub_ > 0 {
            *Self::sub(this).add(0)
        } else {
            this
        };
        while (*re).op_ as i32 == kRegexpCapture as i32 {
            re = *Self::sub(re).add(0);
            if (*re).op_ as i32 == kRegexpConcat as i32 && (*re).nsub_ > 0 {
                re = *Self::sub(re).add(0);
            }
        }
        if (*re).op_ as i32 != kRegexpLiteral as i32 && (*re).op_ as i32 != kRegexpLiteralString as i32 {
            return false;
        }
        let latin1 = op_and(Self::parse_flags(re), Self::Latin1) != 0;
        let runes: *mut i32 = if (*re).op_ as i32 == kRegexpLiteral as i32 { (*re).rune_() } else { *(*re).runes_() };
        let nrunes: i32 = if (*re).op_ as i32 == kRegexpLiteral as i32 { 1 } else { *(*re).nrunes_() };
        ConvertRunesToBytes(latin1, runes, nrunes, prefix);
        *foldcase = op_and(Self::parse_flags(re), Self::FoldCase) != 0;
        true
    }
}

impl CharClassBuilder {
    // Character class builder is a balanced binary tree (STL set)
    // containing non-overlapping, non-abutting RuneRanges.
    // The less-than operator used in the tree treats two
    // ranges as equal if they overlap at all, so that
    // lookups for a particular Rune are possible.

    pub unsafe fn ctor(this: *mut Self) {
        RuneRangeSet::ctor(&raw mut (*this).ranges_);
        (*this).nrunes_ = 0;
        (*this).upper_ = 0;
        (*this).lower_ = 0;
    }

    /// returns whether class changed
    /// Add lo-hi to the class; return whether class got bigger.
    pub unsafe fn AddRange(this: *mut Self, mut lo: i32, mut hi: i32) -> bool {
        if hi < lo {
            return false;
        }
        if lo <= b'z' as i32 && hi >= b'A' as i32 {
            // Overlaps some alpha, maybe not all.
            // Update bitmaps telling which ASCII letters are in the set.
            let mut lo1 = lo.max(b'A' as i32);
            let mut hi1 = hi.min(b'Z' as i32);
            if lo1 <= hi1 {
                (*this).upper_ |= 1i32
                    .wrapping_shl(hi1.wrapping_sub(lo1).wrapping_add(1) as u32)
                    .wrapping_sub(1)
                    .wrapping_shl(lo1.wrapping_sub(b'A' as i32) as u32) as u32;
            }
            lo1 = lo.max(b'a' as i32);
            hi1 = hi.min(b'z' as i32);
            if lo1 <= hi1 {
                (*this).lower_ |= 1i32
                    .wrapping_shl(hi1.wrapping_sub(lo1).wrapping_add(1) as u32)
                    .wrapping_sub(1)
                    .wrapping_shl(lo1.wrapping_sub(b'a' as i32) as u32) as u32;
            }
        }
        // Check whether lo, hi is already in the class.
        let it = RuneRangeSet::find_RuneRange_ref(&raw mut (*this).ranges_, &RuneRange::new_i32(lo, lo));
        if __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this))
            && (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo <= lo
            && hi <= (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).hi
        {
            return false;
        }
        // Look for a range abutting lo on the left.
        // If it exists, take it out and increase our range.
        if lo > 0 {
            let it = RuneRangeSet::find_RuneRange_ref(
                &raw mut (*this).ranges_,
                &RuneRange::new_i32(lo.wrapping_sub(1), lo.wrapping_sub(1)),
            );
            if __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
                lo = (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo;
                if (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).hi > hi {
                    hi = (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).hi;
                }
                (*this).nrunes_ = (*this).nrunes_.wrapping_sub(
                    (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it))
                        .hi
                        .wrapping_sub(
                            (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo,
                        )
                        .wrapping_add(1),
                );
                RuneRangeSet::__Cr_erase_T_56d1d::<__Cr___tree_node_51565<RuneRange>>(&raw mut (*this).ranges_, it);
            }
        }
        // Look for a range abutting hi on the right.
        // If it exists, take it out and increase our range.
        if hi < Runemax as i32 {
            let it = RuneRangeSet::find_RuneRange_ref(
                &raw mut (*this).ranges_,
                &RuneRange::new_i32(hi.wrapping_add(1), hi.wrapping_add(1)),
            );
            if __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
                hi = (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).hi;
                (*this).nrunes_ = (*this).nrunes_.wrapping_sub(
                    (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it))
                        .hi
                        .wrapping_sub(
                            (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo,
                        )
                        .wrapping_add(1),
                );
                RuneRangeSet::__Cr_erase_T_56d1d::<__Cr___tree_node_51565<RuneRange>>(&raw mut (*this).ranges_, it);
            }
        }
        // Look for ranges between lo and hi.  Take them out.
        // This is only safe because the set has no overlapping ranges.
        // We've already removed any ranges abutting lo and hi, so
        // any that overlap [lo, hi] must be contained within it.
        loop {
            let it = RuneRangeSet::find_RuneRange_ref(&raw mut (*this).ranges_, &RuneRange::new_i32(lo, hi));
            if __Cr_op_eq_T_T_750d1::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
                break;
            }
            (*this).nrunes_ = (*this).nrunes_.wrapping_sub(
                (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it))
                    .hi
                    .wrapping_sub((*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo)
                    .wrapping_add(1),
            );
            RuneRangeSet::__Cr_erase_T_56d1d::<__Cr___tree_node_51565<RuneRange>>(&raw mut (*this).ranges_, it);
        }
        // Finally, add [lo, hi].
        (*this).nrunes_ = (*this).nrunes_.wrapping_add(hi.wrapping_sub(lo).wrapping_add(1));
        RuneRangeSet::__Cr_insert_RuneRange_ref_af66f(&raw mut (*this).ranges_, &mut RuneRange::new_i32(lo, hi));
        true
    }

    pub unsafe fn AddCharClass(this: *mut Self, cc: *mut Self) {
        let mut it = Self::begin(cc);
        while __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(cc)) {
            Self::AddRange(
                this,
                (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo,
                (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).hi,
            );
            __tree_const_iterator_RuneRange_47c9::op_inc(&raw mut it);
        }
    }

    pub unsafe fn Contains(this: *mut Self, r: i32) -> bool {
        __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(
            RuneRangeSet::find_RuneRange_ref(&raw mut (*this).ranges_, &RuneRange::new_i32(r, r)),
            Self::end(this),
        )
    }

    /// Does the character class behave the same on A-Z as on a-z?
    pub unsafe fn FoldsASCII(this: *mut Self) -> bool { (((*this).upper_ ^ (*this).lower_) & Self::AlphaMask) == 0 }

    pub unsafe fn Copy_(this: *mut Self) -> *mut Self {
        let cc = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(cc);
        let mut it = Self::begin(this);
        while __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
            RuneRangeSet::__Cr_insert_RuneRange_ref_af66f(
                &raw mut (*cc).ranges_,
                &mut RuneRange::new_i32(
                    (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo,
                    (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).hi,
                ),
            );
            __tree_const_iterator_RuneRange_47c9::op_inc(&raw mut it);
        }
        (*cc).upper_ = (*this).upper_;
        (*cc).lower_ = (*this).lower_;
        (*cc).nrunes_ = (*this).nrunes_;
        cc
    }

    pub unsafe fn RemoveAbove(this: *mut Self, r: i32) {
        if r >= Runemax as i32 {
            return;
        }
        if r < b'z' as i32 {
            if r < b'a' as i32 {
                (*this).lower_ = 0;
            } else {
                (*this).lower_ &= Self::AlphaMask.wrapping_shr((b'z' as i32).wrapping_sub(r) as u32);
            }
        }
        if r < b'Z' as i32 {
            if r < b'A' as i32 {
                (*this).upper_ = 0;
            } else {
                (*this).upper_ &= Self::AlphaMask.wrapping_shr((b'Z' as i32).wrapping_sub(r) as u32);
            }
        }
        loop {
            let it = RuneRangeSet::find_RuneRange_ref(
                &raw mut (*this).ranges_,
                &RuneRange::new_i32(r.wrapping_add(1), Runemax as i32),
            );
            if __Cr_op_eq_T_T_750d1::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
                break;
            }
            let mut rr = *__tree_const_iterator_RuneRange_47c9::__Cr_op_deref_const_d92db(&raw const it);
            RuneRangeSet::__Cr_erase_T_56d1d::<__Cr___tree_node_51565<RuneRange>>(&raw mut (*this).ranges_, it);
            (*this).nrunes_ = (*this).nrunes_.wrapping_sub(rr.hi.wrapping_sub(rr.lo).wrapping_add(1));
            if rr.lo <= r {
                rr.hi = r;
                RuneRangeSet::__Cr_insert_RuneRange_ref_c797f(&raw mut (*this).ranges_, &raw const rr);
                (*this).nrunes_ = (*this).nrunes_.wrapping_add(rr.hi.wrapping_sub(rr.lo).wrapping_add(1));
            }
        }
    }

    pub unsafe fn Negate(this: *mut Self) {
        // Build up negation and then copy in.
        // Could edit ranges in place, but C++ won't let me.
        let mut v = vector_RuneRange::new();
        let _v = rt::guard(&raw mut v);
        vector_RuneRange::__Cr_reserve_usize_4df19(
            &raw mut v,
            RuneRangeSet::__Cr_size_const_35003(&raw const (*this).ranges_).wrapping_add(1),
        );
        // In negation, first range begins at 0, unless
        // the current class begins at 0.
        let mut it = Self::begin(this);
        if __Cr_op_eq_T_T_750d1::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
            vector_RuneRange::__Cr_push_back_T_780bf(&raw mut v, RuneRange::new_i32(0, Runemax as i32));
        } else {
            let mut nextlo: i32 = 0;
            if (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it)).lo == 0 {
                nextlo = (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it))
                    .hi
                    .wrapping_add(1);
                __tree_const_iterator_RuneRange_47c9::op_inc(&raw mut it);
            }
            while __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
                vector_RuneRange::__Cr_push_back_T_780bf(
                    &raw mut v,
                    RuneRange::new_i32(
                        nextlo,
                        (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it))
                            .lo
                            .wrapping_sub(1),
                    ),
                );
                nextlo = (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&raw const it))
                    .hi
                    .wrapping_add(1);
                __tree_const_iterator_RuneRange_47c9::op_inc(&raw mut it);
            }
            if nextlo <= Runemax as i32 {
                vector_RuneRange::__Cr_push_back_T_780bf(&raw mut v, RuneRange::new_i32(nextlo, Runemax as i32));
            }
        }
        RuneRangeSet::__Cr_clear_28c37(&raw mut (*this).ranges_);
        let mut i: usize = 0;
        while i < vector_RuneRange::size(&raw const v) {
            RuneRangeSet::__Cr_insert_RuneRange_ref_c797f(
                &raw mut (*this).ranges_,
                vector_RuneRange::op_index(&raw mut v, i),
            );
            i = i.wrapping_add(1);
        }
        (*this).upper_ = Self::AlphaMask & !(*this).upper_;
        (*this).lower_ = Self::AlphaMask & !(*this).lower_;
        (*this).nrunes_ = (Runemax as i32 + 1).wrapping_sub((*this).nrunes_);
    }
}

impl CharClass {
    // Character class is a sorted list of ranges.
    // The ranges are allocated in the same block as the header,
    // necessitating a special allocator and Delete method.

    pub unsafe fn New(maxranges: usize) -> *mut Self {
        let data = rt::operator_new(rt::array_size::<u8>(
            size_of::<Self>().wrapping_add(maxranges.wrapping_mul(size_of::<RuneRange>())),
            0,
        )) as *mut u8;
        let cc = data as *mut Self;
        (*cc).ranges_ = data.add(size_of::<Self>()) as *mut RuneRange;
        (*cc).nranges_ = 0;
        (*cc).folds_ascii_ = false;
        (*cc).nrunes_ = 0;
        cc
    }

    pub unsafe fn Delete(this: *mut Self) {
        let data = this as *mut u8;
        if !data.is_null() {
            rt::operator_delete(data as *mut rt::c_void);
        }
    }

    pub unsafe fn Negate(this: *mut Self) -> *mut Self {
        let cc = Self::New((*this).nranges_.wrapping_add(1) as usize);
        (*cc).folds_ascii_ = (*this).folds_ascii_;
        (*cc).nrunes_ = (Runemax as i32 + 1).wrapping_sub((*this).nrunes_);
        let mut n: i32 = 0;
        let mut nextlo: i32 = 0;
        let mut it = Self::begin(this);
        while it != Self::end(this) {
            if (*it).lo == nextlo {
                nextlo = (*it).hi.wrapping_add(1);
            } else {
                *(*cc).ranges_.offset(n as isize) = RuneRange::new_i32(nextlo, (*it).lo.wrapping_sub(1));
                n = n.wrapping_add(1);
                nextlo = (*it).hi.wrapping_add(1);
            }
            it = it.add(1);
        }
        if nextlo <= Runemax as i32 {
            *(*cc).ranges_.offset(n as isize) = RuneRange::new_i32(nextlo, Runemax as i32);
            n = n.wrapping_add(1);
        }
        (*cc).nranges_ = n;
        cc
    }

    pub unsafe fn Contains(this: *const Self, r: i32) -> bool {
        let mut rr = (*this).ranges_;
        let mut n = (*this).nranges_;
        while n > 0 {
            let m = n / 2;
            if (*rr.offset(m as isize)).hi < r {
                rr = rr.offset(m.wrapping_add(1) as isize);
                n = n.wrapping_sub(m.wrapping_add(1));
            } else if r < (*rr.offset(m as isize)).lo {
                n = m;
            } else {
                // rr[m].lo <= r && r <= rr[m].hi
                return true;
            }
        }
        false
    }
}

impl CharClassBuilder {
    pub unsafe fn GetCharClass(this: *mut Self) -> *mut CharClass {
        let cc = CharClass::New(RuneRangeSet::__Cr_size_const_35003(&raw const (*this).ranges_));
        let mut n: i32 = 0;
        let mut it = Self::begin(this);
        while __Cr_op_ne_T_T_76893::<RuneRange, __Cr___tree_node_51565<RuneRange>>(it, Self::end(this)) {
            *(*cc).ranges_.offset(n as isize) =
                *__tree_const_iterator_RuneRange_47c9::__Cr_op_deref_const_d92db(&raw const it);
            n = n.wrapping_add(1);
            __tree_const_iterator_RuneRange_47c9::op_inc(&raw mut it);
        }
        (*cc).nranges_ = n;
        (*cc).nrunes_ = (*this).nrunes_;
        (*cc).folds_ascii_ = Self::FoldsASCII(this);
        cc
    }
}

// --- SPONSORED LINK --------------------------------------------------
// If you want to use this library for regular expression matching,
// you should use re2/re2.h, which provides a class RE2 that
// mimics the PCRE interface provided by PCRE's C++ wrappers.
// This header describes the low-level interface used to implement RE2
// and may change in backwards-incompatible ways from time to time.
// In contrast, RE2's interface will not.
// ---------------------------------------------------------------------

// Regular expression library: parsing, execution, and manipulation
// of regular expressions.
//
// Any operation that traverses the Regexp structures should be written
// using Regexp::Walker (see walker-inl.h), not recursively, because deeply nested
// regular expressions such as x++++++++++++++++++++... might cause recursive
// traversals to overflow the stack.
//
// It is the caller's responsibility to provide appropriate mutual exclusion
// around manipulation of the regexps.  RE2 does this.
//
// PARSING
//
// Regexp::Parse parses regular expressions encoded in UTF-8.
// The default syntax is POSIX extended regular expressions,
// with the following changes:
//
//   1.  Backreferences (optional in POSIX EREs) are not supported.
//         (Supporting them precludes the use of DFA-based
//          matching engines.)
//
//   2.  Collating elements and collation classes are not supported.
//         (No one has needed or wanted them.)
//
// The exact syntax accepted can be modified by passing flags to
// Regexp::Parse.  In particular, many of the basic Perl additions
// are available.  The flags are documented below (search for LikePerl).
//
// If parsed with the flag Regexp::Latin1, both the regular expression
// and the input to the matching routines are assumed to be encoded in
// Latin-1, not UTF-8.
//
// EXECUTION
//
// Once Regexp has parsed a regular expression, it provides methods
// to search text using that regular expression.  These methods are
// implemented via calling out to other regular expression libraries.
// (Let's call them the sublibraries.)
//
// To call a sublibrary, Regexp does not simply prepare a
// string version of the regular expression and hand it to the
// sublibrary.  Instead, Regexp prepares, from its own parsed form, the
// corresponding internal representation used by the sublibrary.
// This has the drawback of needing to know the internal representation
// used by the sublibrary, but it has two important benefits:
//
//   1. The syntax and meaning of regular expressions is guaranteed
//      to be that used by Regexp's parser, not the syntax expected
//      by the sublibrary.  Regexp might accept a restricted or
//      expanded syntax for regular expressions as compared with
//      the sublibrary.  As long as Regexp can translate from its
//      internal form into the sublibrary's, clients need not know
//      exactly which sublibrary they are using.
//
//   2. The sublibrary parsers are bypassed.  For whatever reason,
//      sublibrary regular expression parsers often have security
//      problems.  For example, plan9grep's regular expression parser
//      has a buffer overflow in its handling of large character
//      classes, and PCRE's parser has had buffer overflow problems
//      in the past.  Security-team requires sandboxing of sublibrary
//      regular expression parsers.  Avoiding the sublibrary parsers
//      avoids the sandbox.
//
// The execution methods we use now are provided by the compiled form,
// Prog, described in prog.h
//
// MANIPULATION
//
// Unlike other regular expression libraries, Regexp makes its parsed
// form accessible to clients, so that client code can analyze the
// parsed regular expressions.

/// Keep in sync with string list kOpcodeNames[] in testing/dump.cc
pub type RegexpOp = u32;
/// Matches no strings.
pub const kRegexpNoMatch: RegexpOp = 1;
/// Matches empty string.
pub const kRegexpEmptyMatch: RegexpOp = 2;
/// Matches rune_.
pub const kRegexpLiteral: RegexpOp = 3;
/// Matches runes_.
pub const kRegexpLiteralString: RegexpOp = 4;
/// Matches concatenation of sub_[0..nsub-1].
pub const kRegexpConcat: RegexpOp = 5;
/// Matches union of sub_[0..nsub-1].
pub const kRegexpAlternate: RegexpOp = 6;
/// Matches sub_[0] zero or more times.
pub const kRegexpStar: RegexpOp = 7;
/// Matches sub_[0] one or more times.
pub const kRegexpPlus: RegexpOp = 8;
/// Matches sub_[0] zero or one times.
pub const kRegexpQuest: RegexpOp = 9;
/// Matches sub_[0] at least min_ times, at most max_ times.
/// max_ == -1 means no upper limit.
pub const kRegexpRepeat: RegexpOp = 10;
/// Parenthesized (capturing) subexpression.  Index is cap_.
/// Optionally, capturing name is name_.
pub const kRegexpCapture: RegexpOp = 11;
/// Matches any character.
pub const kRegexpAnyChar: RegexpOp = 12;
/// Matches any byte [sic].
pub const kRegexpAnyByte: RegexpOp = 13;
/// Matches empty string at beginning of line.
pub const kRegexpBeginLine: RegexpOp = 14;
/// Matches empty string at end of line.
pub const kRegexpEndLine: RegexpOp = 15;
/// Matches word boundary "\b".
pub const kRegexpWordBoundary: RegexpOp = 16;
/// Matches not-a-word boundary "\B".
pub const kRegexpNoWordBoundary: RegexpOp = 17;
/// Matches empty string at beginning of text.
pub const kRegexpBeginText: RegexpOp = 18;
/// Matches empty string at end of text.
pub const kRegexpEndText: RegexpOp = 19;
/// Matches character class given by cc_.
pub const kRegexpCharClass: RegexpOp = 20;
/// Forces match of entire expression right now,
/// with match ID match_id_ (used by RE2::Set).
pub const kRegexpHaveMatch: RegexpOp = 21;
pub const kMaxRegexpOp: RegexpOp = kRegexpHaveMatch;

/// Keep in sync with string list in regexp.cc
pub type RegexpStatusCode = u32;
/// No error
pub const kRegexpSuccess: RegexpStatusCode = 0;
/// Unexpected error
pub const kRegexpInternalError: RegexpStatusCode = 1;
/// Parse errors
/// bad escape sequence
pub const kRegexpBadEscape: RegexpStatusCode = 2;
/// bad character class
pub const kRegexpBadCharClass: RegexpStatusCode = 3;
/// bad character class range
pub const kRegexpBadCharRange: RegexpStatusCode = 4;
/// missing closing ]
pub const kRegexpMissingBracket: RegexpStatusCode = 5;
/// missing closing )
pub const kRegexpMissingParen: RegexpStatusCode = 6;
/// unexpected closing )
pub const kRegexpUnexpectedParen: RegexpStatusCode = 7;
/// at end of regexp
pub const kRegexpTrailingBackslash: RegexpStatusCode = 8;
/// repeat argument missing, e.g. "*"
pub const kRegexpRepeatArgument: RegexpStatusCode = 9;
/// bad repetition argument
pub const kRegexpRepeatSize: RegexpStatusCode = 10;
/// bad repetition operator
pub const kRegexpRepeatOp: RegexpStatusCode = 11;
/// bad perl operator
pub const kRegexpBadPerlOp: RegexpStatusCode = 12;
/// invalid UTF-8 in regexp
pub const kRegexpBadUTF8: RegexpStatusCode = 13;
/// bad named capture
pub const kRegexpBadNamedCapture: RegexpStatusCode = 14;

/// Error status for certain operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpStatus {
    /// Kind of error.
    pub code_: RegexpStatusCode,
    /// Piece of regexp containing syntax error.
    pub error_arg_: basic_string_view<i8, char_traits_i8>,
    /// Temporary storage, possibly for error_arg_.
    pub tmp_: *mut basic_string<i8>,
}

impl rt::Destroy for RegexpStatus {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexpStatus) { RegexpStatus::dtor(this) }
}

impl RegexpStatus {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code_: kRegexpSuccess,
            error_arg_: basic_string_view::<i8, char_traits_i8>::new(),
            tmp_: std::ptr::null_mut::<basic_string<i8>>(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).tmp_.is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b((*this).tmp_);
            rt::operator_delete((*this).tmp_ as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, code: RegexpStatusCode) { (*this).code_ = code; }

    #[inline]
    pub unsafe fn set_error_arg(this: *mut Self, error_arg: basic_string_view<i8, char_traits_i8>) {
        (*this).error_arg_ = error_arg;
    }

    #[inline]
    pub unsafe fn set_tmp(this: *mut Self, tmp: *mut basic_string<i8>) {
        if !(*this).tmp_.is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b((*this).tmp_);
            rt::operator_delete((*this).tmp_ as *mut rt::c_void);
        }
        (*this).tmp_ = tmp;
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> RegexpStatusCode { (*this).code_ }

    #[inline]
    pub unsafe fn error_arg(this: *const Self) -> basic_string_view<i8, char_traits_i8> { (*this).error_arg_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuneRange {
    pub lo: i32,
    pub hi: i32,
}

impl RuneRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { lo: 0, hi: 0 } }

    #[inline]
    pub unsafe fn new_i32(l: i32, h: i32) -> Self { Self { lo: l, hi: h } }
}

/// Less-than on RuneRanges treats a == b if they overlap at all.
/// This lets us look in a set to find the range covering a particular Rune.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuneRangeLess {
    pub _empty: u8,
}

impl RuneRangeLess {
    #[inline]
    pub unsafe fn call(self, a: RuneRange, b: RuneRange) -> bool { a.hi < b.lo }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharClass {
    pub folds_ascii_: bool,
    pub nrunes_: i32,
    pub ranges_: *mut RuneRange,
    pub nranges_: i32,
}

impl CharClass {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut RuneRange { (*this).ranges_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut RuneRange { (*this).ranges_.offset((*this).nranges_ as isize) }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).nrunes_ }

    #[inline]
    pub unsafe fn empty(this: *mut Self) -> bool { (*this).nrunes_ == 0 }

    #[inline]
    pub unsafe fn full(this: *mut Self) -> bool { (*this).nrunes_ == Runemax as i32 + 1 }

    #[inline]
    pub unsafe fn FoldsASCII(this: *mut Self) -> bool { (*this).folds_ascii_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp {
    /// Operator.  See description of operators above.
    /// uint8_t instead of RegexpOp to control space usage.
    pub op_: u8,
    /// Is this regexp structure already simple
    /// (has it been returned by Simplify)?
    /// uint8_t instead of bool to control space usage.
    pub simple_: u8,
    /// Flags saved from parsing and used during execution.
    /// (Only FoldCase is used.)
    /// uint16_t instead of ParseFlags to control space usage.
    pub parse_flags_: u16,
    /// Reference count.  Exists so that SimplifyRegexp can build
    /// regexp structures that are dags rather than trees to avoid
    /// exponential blowup in space requirements.
    /// uint16_t to control space usage.
    /// The standard regexp routines will never generate a
    /// ref greater than the maximum repeat count (kMaxRepeat),
    /// but even so, Incref and Decref consult an overflow map
    /// when ref_ reaches kMaxRef.
    pub ref_: u16,
    /// Subexpressions.
    /// uint16_t to control space usage.
    /// Concat and Alternate handle larger numbers of subexpressions
    /// by building concatenation or alternation trees.
    /// Other routines should call Concat or Alternate instead of
    /// filling in sub() by hand.
    pub nsub_: u16,
    /// if nsub_ > 1
    pub submany_: *mut *mut Regexp,
    /// Extra space for parse and teardown stacks.
    pub down_: *mut Regexp,
    /// These two could be in separate union members,
    /// but it wouldn't save any space (there are other two-word structs)
    /// and keeping them separate avoids confusion during parsing.
    pub cc_: *mut CharClass,
    pub ccb_: *mut CharClassBuilder,
}

impl Regexp {
    /// if nsub_ == 1
    #[inline(always)]
    pub unsafe fn subone_(&self) -> *mut *mut Regexp { (&raw const *self as *mut u8).add(8) as *mut *mut Regexp }

    #[inline(always)]
    pub unsafe fn max_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(24) as *mut i32 }

    #[inline(always)]
    pub unsafe fn min_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(28) as *mut i32 }

    #[inline(always)]
    pub unsafe fn cap_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(24) as *mut i32 }

    #[inline(always)]
    pub unsafe fn name_(&self) -> *mut *mut basic_string<i8> {
        (&raw const *self as *mut u8).add(32) as *mut *mut basic_string<i8>
    }

    #[inline(always)]
    pub unsafe fn nrunes_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(24) as *mut i32 }

    #[inline(always)]
    pub unsafe fn runes_(&self) -> *mut *mut i32 { (&raw const *self as *mut u8).add(32) as *mut *mut i32 }

    /// Literal
    #[inline(always)]
    pub unsafe fn rune_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(24) as *mut i32 }

    /// HaveMatch
    #[inline(always)]
    pub unsafe fn match_id_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(24) as *mut i32 }

    /// as big as any other element, for memset
    #[inline(always)]
    pub unsafe fn the_union_(&self) -> *mut [*mut rt::c_void; 2] {
        (&raw const *self as *mut u8).add(24) as *mut [*mut rt::c_void; 2]
    }
}

/// Flags for parsing.  Can be ORed together.
pub type Regexp_ParseFlags = u32;
impl Regexp {
    pub const NoParseFlags: Regexp_ParseFlags = 0;
    /// Fold case during matching (case-insensitive).
    pub const FoldCase: Regexp_ParseFlags = 1 << 0;
    /// Treat s as literal string instead of a regexp.
    pub const Literal: Regexp_ParseFlags = 1 << 1;
    /// Allow char classes like [^a-z] and \D and \s
    /// and [[:space:]] to match newline.
    pub const ClassNL: Regexp_ParseFlags = 1 << 2;
    /// Allow . to match newline.
    pub const DotNL: Regexp_ParseFlags = 1 << 3;
    pub const MatchNL: Regexp_ParseFlags = Self::ClassNL | Self::DotNL;
    /// Treat ^ and $ as only matching at beginning and
    /// end of text, not around embedded newlines.
    /// (Perl's default)
    pub const OneLine: Regexp_ParseFlags = 1 << 4;
    /// Regexp and text are in Latin1, not UTF-8.
    pub const Latin1: Regexp_ParseFlags = 1 << 5;
    /// Repetition operators are non-greedy by default.
    pub const NonGreedy: Regexp_ParseFlags = 1 << 6;
    /// Allow Perl character classes like \d.
    pub const PerlClasses: Regexp_ParseFlags = 1 << 7;
    /// Allow Perl's \b and \B.
    pub const PerlB: Regexp_ParseFlags = 1 << 8;
    /// Perl extensions:
    ///   non-capturing parens - (?: )
    ///   non-greedy operators - *? +? ?? {}?
    ///   flag edits - (?i) (?-i) (?i: )
    ///     i - FoldCase
    ///     m - !OneLine
    ///     s - DotNL
    ///     U - NonGreedy
    ///   line ends: \A \z
    ///   \Q and \E to disable/enable metacharacters
    ///   (?P<name>expr) for named captures
    ///   \C to match any single byte
    pub const PerlX: Regexp_ParseFlags = 1 << 9;
    /// Allow \p{Han} for Unicode Han group
    ///   and \P{Han} for its negation.
    pub const UnicodeGroups: Regexp_ParseFlags = 1 << 10;
    /// Never match NL, even if the regexp mentions
    ///   it explicitly.
    pub const NeverNL: Regexp_ParseFlags = 1 << 11;
    /// Parse all parens as non-capturing.
    pub const NeverCapture: Regexp_ParseFlags = 1 << 12;
    /// As close to Perl as we can get.
    pub const LikePerl: Regexp_ParseFlags =
        Self::ClassNL | Self::OneLine | Self::PerlClasses | Self::PerlB | Self::PerlX | Self::UnicodeGroups;
    /// Internal use only.
    /// on kRegexpEndText: was $ in regexp text
    pub const WasDollar: Regexp_ParseFlags = 1 << 13;
    pub const AllParseFlags: Regexp_ParseFlags = (1 << 14) - 1;

    /// Get.  No set, Regexps are logically immutable once created.
    #[inline]
    pub unsafe fn op(this: *mut Self) -> RegexpOp { (*this).op_ as RegexpOp }

    #[inline]
    pub unsafe fn nsub(this: *mut Self) -> i32 { (*this).nsub_ as i32 }

    #[inline]
    pub unsafe fn simple(this: *mut Self) -> bool { (*this).simple_ != 0 }

    #[inline]
    pub unsafe fn parse_flags(this: *mut Self) -> Regexp_ParseFlags { (*this).parse_flags_ as Regexp_ParseFlags }

    #[inline]
    pub unsafe fn sub(this: *mut Self) -> *mut *mut Self {
        if (*this).nsub_ <= 1 { (*this).subone_() } else { (*this).submany_ }
    }

    #[inline]
    pub unsafe fn min(this: *mut Self) -> i32 { *(*this).min_() }

    #[inline]
    pub unsafe fn max(this: *mut Self) -> i32 { *(*this).max_() }

    #[inline]
    pub unsafe fn rune(this: *mut Self) -> i32 { *(*this).rune_() }

    #[inline]
    pub unsafe fn cc(this: *mut Self) -> *mut CharClass { (*this).cc_ }

    #[inline]
    pub unsafe fn cap(this: *mut Self) -> i32 { *(*this).cap_() }

    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const basic_string<i8> { *(*this).name_() }

    #[inline]
    pub unsafe fn runes(this: *mut Self) -> *mut i32 { *(*this).runes_() }

    #[inline]
    pub unsafe fn nrunes(this: *mut Self) -> i32 { *(*this).nrunes_() }

    #[inline]
    pub unsafe fn match_id(this: *mut Self) -> i32 { *(*this).match_id_() }

    /// Allocate space for n sub-regexps.
    #[inline]
    pub unsafe fn AllocSub(this: *mut Self, n: i32) {
        if n > 1 {
            (*this).submany_ = rt::operator_new(rt::array_size::<*mut Self>(n as usize, 0)) as *mut *mut Self;
        }
        (*this).nsub_ = n as u16;
    }

    pub const kMaxRef: u16 = 0xffff;

    pub const kMaxNsub: u16 = 0xffff;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharClassBuilder {
    /// bitmap of A-Z
    pub upper_: u32,
    /// bitmap of a-z
    pub lower_: u32,
    pub nrunes_: i32,
    pub ranges_: RuneRangeSet,
}

impl rt::Destroy for CharClassBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CharClassBuilder) { CharClassBuilder::dtor(this) }
}

impl CharClassBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RuneRangeSet::__Cr_dtor_92975(&raw mut (*this).ranges_); }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_RuneRange_47c9 {
        RuneRangeSet::__Cr_begin_23251::<__Cr___tree_node_51565<RuneRange>>(&raw mut (*this).ranges_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_RuneRange_47c9 {
        RuneRangeSet::__Cr_end_f4c17::<__Cr___tree_node_51565<RuneRange>>(&raw mut (*this).ranges_)
    }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).nrunes_ }

    #[inline]
    pub unsafe fn empty(this: *mut Self) -> bool { (*this).nrunes_ == 0 }

    #[inline]
    pub unsafe fn full(this: *mut Self) -> bool { (*this).nrunes_ == Runemax as i32 + 1 }

    pub const AlphaMask: u32 = (1 << 26) - 1;
}

/// Bitwise ops on ParseFlags produce ParseFlags.
#[inline]
pub unsafe fn op_or(a: Regexp_ParseFlags, b: Regexp_ParseFlags) -> Regexp_ParseFlags { a | b }

#[inline]
pub unsafe fn op_xor(a: Regexp_ParseFlags, b: Regexp_ParseFlags) -> Regexp_ParseFlags { a ^ b }

#[inline]
pub unsafe fn op_and(a: Regexp_ParseFlags, b: Regexp_ParseFlags) -> Regexp_ParseFlags { a & b }

#[inline]
pub unsafe fn op_not(a: Regexp_ParseFlags) -> Regexp_ParseFlags {
    // Attempting to produce a value out of enum's range has undefined behaviour.
    !a & Regexp::AllParseFlags
}
