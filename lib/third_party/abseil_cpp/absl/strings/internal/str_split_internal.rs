// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/strings/internal/str_split_internal.h

use crate::imports::Find;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_view_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_string, vector_string_view};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_split::{AllowEmpty, ByChar};

/// This class is implicitly constructible from everything that absl::string_view
/// is implicitly constructible from, except for rvalue strings.  This means it
/// can be used as a function parameter in places where passing a temporary
/// string might cause memory lifetime issues.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertibleToStringView {
    pub value_: basic_string_view<i8, char_traits_i8>,
}

impl ConvertibleToStringView {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { value_: basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s) }
    }

    #[inline]
    pub unsafe fn new_string_view(s: basic_string_view<i8, char_traits_i8>) -> Self { Self { value_: s } }

    #[inline]
    pub unsafe fn value(self) -> basic_string_view<i8, char_traits_i8> { self.value_ }
}

/// An iterator that enumerates the parts of a string from a Splitter. The text
/// to be split, the Delimiter, and the Predicate are all taken from the given
/// Splitter object. Iterators may only be compared if they refer to the same
/// Splitter instance.
///
/// This class is NOT part of the public splitting API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitIterator_77b5 {
    pub pos_: usize,
    pub state_: SplitIterator_77b5_State,
    pub curr_: basic_string_view<i8, char_traits_i8>,
    pub splitter_: *const Splitter_ByChar_AllowEmpty_string_view,
    pub delimiter_: ByChar,
    pub predicate_: AllowEmpty,
}

pub type SplitIterator_77b5_State = u32;
impl SplitIterator_77b5 {
    pub const kInitState: SplitIterator_77b5_State = 0;
    pub const kLastState: SplitIterator_77b5_State = 1;
    pub const kEndState: SplitIterator_77b5_State = 2;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: SplitIterator_77b5_State,
        splitter: *const Splitter_ByChar_AllowEmpty_string_view,
    ) {
        (*this).pos_ = 0;
        (*this).state_ = state;
        (*this).curr_ = basic_string_view::<i8, char_traits_i8>::new();
        (*this).splitter_ = splitter;
        (*this).delimiter_ = *Splitter_ByChar_AllowEmpty_string_view::delimiter(splitter);
        _ = *Splitter_ByChar_AllowEmpty_string_view::predicate(splitter);
        // Hack to maintain backward compatibility. This one block makes it so an
        // empty absl::string_view whose .data() happens to be nullptr behaves
        // *differently* from an otherwise empty absl::string_view whose .data() is
        // not nullptr. This is an undesirable difference in general, but this
        // behavior is maintained to avoid breaking existing code that happens to
        // depend on this old behavior/bug. Perhaps it will be fixed one day. The
        // difference in behavior is as follows:
        //   Split(absl::string_view(""), '-');  // {""}
        //   Split(absl::string_view(), '-');    // {}
        if Splitter_ByChar_AllowEmpty_string_view::text((*this).splitter_).data().is_null() {
            (*this).state_ = Self::kEndState;
            (*this).pos_ = Splitter_ByChar_AllowEmpty_string_view::text((*this).splitter_).size();
            return;
        }
        if (*this).state_ == Self::kEndState {
            (*this).pos_ = Splitter_ByChar_AllowEmpty_string_view::text((*this).splitter_).size();
        } else {
            Self::op_inc(this);
        }
    }

    #[inline]
    pub unsafe fn at_end(this: *const Self) -> bool { (*this).state_ == Self::kEndState }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const basic_string_view<i8, char_traits_i8> {
        &raw const (*this).curr_
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const basic_string_view<i8, char_traits_i8> {
        &raw const (*this).curr_
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).state_ == Self::kLastState {
                (*this).state_ = Self::kEndState;
                return this;
            }
            let text = Splitter_ByChar_AllowEmpty_string_view::text((*this).splitter_);
            let d = Find(&raw const (*this).delimiter_, text, (*this).pos_);
            if d.data() == text.data().add(text.size()) {
                (*this).state_ = Self::kLastState;
            }
            (*this).curr_ = text.__Cr_substr_usize_usize_const_620df(
                (*this).pos_,
                rt::ptr_diff(d.data(), text.data().add((*this).pos_)) as usize,
            );
            (*this).pos_ = (*this).pos_.wrapping_add((*this).curr_.size().wrapping_add(d.size()));
            if (*this).predicate_.call((*this).curr_) {
                break;
            }
        }
        this
    }
}

#[inline]
pub unsafe fn op_eq(a: *const SplitIterator_77b5, b: *const SplitIterator_77b5) -> bool {
    (*a).state_ == (*b).state_ && (*a).pos_ == (*b).pos_
}

#[inline]
pub unsafe fn op_ne(a: *const SplitIterator_77b5, b: *const SplitIterator_77b5) -> bool { !op_eq(a, b) }

/// This class implements the range that is returned by absl::StrSplit(). This
/// class has templated conversion operators that allow it to be implicitly
/// converted to a variety of types that the caller may have specified on the
/// left-hand side of an assignment.
///
/// The main interface for interacting with this class is through its implicit
/// conversion operators. However, this class may also be used like a container
/// in that it has .begin() and .end() member functions. It may also be used
/// within a range-for loop.
///
/// Output containers can be collections of any type that is constructible from
/// an absl::string_view.
///
/// An Predicate functor may be supplied. This predicate will be used to filter
/// the split strings: only strings for which the predicate returns true will be
/// kept. A Predicate object is any unary functor that takes an absl::string_view
/// and returns bool.
///
/// The StringType parameter can be either string_view or string, depending on
/// whether the Splitter refers to a string stored elsewhere, or if the string
/// resides inside the Splitter itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Splitter_ByChar_AllowEmpty_string_view {
    pub text_: basic_string_view<i8, char_traits_i8>,
    pub delimiter_: ByChar,
    pub predicate_: AllowEmpty,
}

impl Splitter_ByChar_AllowEmpty_string_view {
    #[inline]
    pub unsafe fn new(input_text: basic_string_view<i8, char_traits_i8>, d: ByChar, p: AllowEmpty) -> Self {
        Self { text_: input_text, delimiter_: d, predicate_: p }
    }

    #[inline]
    pub unsafe fn text(this: *const Self) -> basic_string_view<i8, char_traits_i8> { (*this).text_ }

    #[inline]
    pub unsafe fn delimiter(this: *const Self) -> *const ByChar { &raw const (*this).delimiter_ }

    #[inline]
    pub unsafe fn predicate(this: *const Self) -> *const AllowEmpty { &raw const (*this).predicate_ }

    /// Range functions that iterate the split substrings as absl::string_view
    /// objects. These methods enable a Splitter to be used in a range-based for
    /// loop.
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SplitIterator_77b5 {
        rt::local!(v_1, SplitIterator_77b5);
        SplitIterator_77b5::ctor(v_1, SplitIterator_77b5::kInitState, this);
        *v_1
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SplitIterator_77b5 {
        rt::local!(v_1, SplitIterator_77b5);
        SplitIterator_77b5::ctor(v_1, SplitIterator_77b5::kEndState, this);
        *v_1
    }

    #[inline]
    pub unsafe fn to_vector_string_vector_string(ret: *mut vector_string, this: *const Self) {
        Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_string::call(
            ret,
            rt::zeroed!(Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_string),
            this,
        );
    }

    #[inline]
    pub unsafe fn to_vector_string_view_vector_string_view(ret: *mut vector_string_view, this: *const Self) {
        Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view::call(
            ret,
            rt::zeroed!(Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view),
            this,
        );
    }
}

/// Partial specialization for a std::vector<absl::string_view>.
///
/// Optimized for the common case of splitting to a
/// std::vector<absl::string_view>. In this case we first split the results to
/// a small array of absl::string_view on the stack, to reduce reallocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view {
    pub _empty: u8,
}

impl Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view {
    #[inline]
    pub unsafe fn call(
        ret: *mut vector_string_view,
        this: Self,
        splitter: *const Splitter_ByChar_AllowEmpty_string_view,
    ) {
        *ret = vector_string_view::new();
        let _v = rt::guard(ret);
        rt::local!(ar, __Cr_array_b7f31<Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view, 16>);
        let mut it = Splitter_ByChar_AllowEmpty_string_view::begin(splitter);
        while !SplitIterator_77b5::at_end(&raw const it) {
            let mut index: usize = 0;
            loop {
                (*__Cr_array_b7f31::<Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view, 16>::op_index(ar, index)).data = (*SplitIterator_77b5::op_arrow(&raw const it)).data();
                (*__Cr_array_b7f31::<Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view, 16>::op_index(ar, index)).size = (*SplitIterator_77b5::op_arrow(&raw const it)).size();
                SplitIterator_77b5::op_inc(&raw mut it);
                index = index.wrapping_add(1);
                if !(index != __Cr_array_b7f31::<Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view, 16>::__Cr_size_const_4e757(ar) && !SplitIterator_77b5::at_end(&raw const it)) {
                    break;
                }
            }
            // We static_cast index to a signed type to work around overzealous
            // compiler warnings about signedness.
            vector_string_view::insert___wrap_iter_raw_view_ptr_0(ret, __wrap_iter_const_string_view_ptr::new_T_56(vector_string_view::end(ret)), __Cr_array_b7f31::<Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view, 16>::begin(ar), __Cr_array_b7f31::<Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view, 16>::begin(ar).__Cr_op_add_isize_const_972f5(index as isize));
        }
        core::mem::forget(_v);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view {
    pub data: *const i8,
    pub size: usize,
}

impl Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view {
    #[inline]
    pub unsafe fn to_string_view(self) -> basic_string_view<i8, char_traits_i8> {
        // NOLINT(runtime/explicit)
        basic_string_view::<i8, char_traits_i8>::new_T(self.data, self.size)
    }
}

/// Partial specialization for a std::vector<std::string>.
///
/// Optimized for the common case of splitting to a std::vector<std::string>.
/// In this case we first split the results to a std::vector<absl::string_view>
/// so the returned std::vector<std::string> can have space reserved to avoid
/// std::string moves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_string {
    pub _empty: u8,
}

impl Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_string {
    #[inline]
    pub unsafe fn call(ret: *mut vector_string, this: Self, splitter: *const Splitter_ByChar_AllowEmpty_string_view) {
        let mut v = rt::room!(vector_string_view);
        Splitter_ByChar_AllowEmpty_string_view::to_vector_string_view_vector_string_view(&raw mut v, splitter);
        let _v = rt::guard(&raw mut v);
        vector_string::ctor_142f(
            ret,
            vector_string_view::begin_const(&raw const v),
            vector_string_view::end_const(&raw const v),
        );
    }
}
