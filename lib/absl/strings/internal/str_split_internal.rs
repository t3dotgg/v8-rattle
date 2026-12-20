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

use crate::imports::find;
use crate::lib::absl::strings::str_split::{AllowEmpty, ByChar};
use crate::lib::array::array;
use crate::lib::iterator::WrapIterStringView;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorStringViewAllocator};

/// This class is implicitly constructible from everything that absl::string_view
/// is implicitly constructible from, except for rvalue strings.  This means it
/// can be used as a function parameter in places where passing a temporary
/// string might cause memory lifetime issues.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertibleToStringView {
    pub value: basic_string_view<i8, CharTraitsI8>,
}

impl ConvertibleToStringView {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self { Self { value: basic_string_view::<i8, CharTraitsI8>::from_s(s) } }

    #[inline]
    pub unsafe fn from_string_view(s: basic_string_view<i8, CharTraitsI8>) -> Self { Self { value: s } }

    #[inline]
    pub unsafe fn value(self) -> basic_string_view<i8, CharTraitsI8> { self.value }
}

/// An iterator that enumerates the parts of a string from a Splitter. The text
/// to be split, the Delimiter, and the Predicate are all taken from the given
/// Splitter object. Iterators may only be compared if they refer to the same
/// Splitter instance.
///
/// This class is NOT part of the public splitting API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitIterator {
    pub pos: usize,
    pub state: SplitIteratorState,
    pub curr: basic_string_view<i8, CharTraitsI8>,
    pub splitter: *const Splitter,
    pub delimiter: ByChar,
    pub predicate: AllowEmpty,
}

pub type SplitIteratorState = u32;
impl SplitIterator {
    pub const INIT_STATE: SplitIteratorState = 0;
    pub const LAST_STATE: SplitIteratorState = 1;
    pub const END_STATE: SplitIteratorState = 2;

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: SplitIteratorState, splitter: *const Splitter) {
        (*this).pos = 0;
        (*this).state = state;
        (*this).curr = basic_string_view::<i8, CharTraitsI8>::new();
        (*this).splitter = splitter;
        (*this).delimiter = *Splitter::delimiter(splitter);
        _ = *Splitter::predicate(splitter);
        // Hack to maintain backward compatibility. This one block makes it so an
        // empty absl::string_view whose .data() happens to be nullptr behaves
        // *differently* from an otherwise empty absl::string_view whose .data() is
        // not nullptr. This is an undesirable difference in general, but this
        // behavior is maintained to avoid breaking existing code that happens to
        // depend on this old behavior/bug. Perhaps it will be fixed one day. The
        // difference in behavior is as follows:
        //   split(absl::string_view(""), '-');  // {""}
        //   split(absl::string_view(), '-');    // {}
        if Splitter::text((*this).splitter).data().is_null() {
            (*this).state = Self::END_STATE;
            (*this).pos = Splitter::text((*this).splitter).size();
            return;
        }
        if (*this).state == Self::END_STATE {
            (*this).pos = Splitter::text((*this).splitter).size();
        } else {
            Self::inc(this);
        }
    }

    #[inline]
    pub unsafe fn at_end(this: *const Self) -> bool { (*this).state == Self::END_STATE }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const basic_string_view<i8, CharTraitsI8> { &raw const (*this).curr }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const basic_string_view<i8, CharTraitsI8> { &raw const (*this).curr }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).state == Self::LAST_STATE {
                (*this).state = Self::END_STATE;
                return this;
            }
            let text = Splitter::text((*this).splitter);
            let d = find(&raw const (*this).delimiter, text, (*this).pos);
            if d.data() == text.data().add(text.size()) {
                (*this).state = Self::LAST_STATE;
            }
            (*this).curr = text.substr_i8((*this).pos, rt::ptr_diff(d.data(), text.data().add((*this).pos)) as usize);
            (*this).pos = (*this).pos.wrapping_add((*this).curr.size().wrapping_add(d.size()));
            if (*this).predicate.call((*this).curr) {
                break;
            }
        }
        this
    }
}

#[inline]
pub unsafe fn eq(a: *const SplitIterator, b: *const SplitIterator) -> bool {
    (*a).state == (*b).state && (*a).pos == (*b).pos
}

#[inline]
pub unsafe fn ne(a: *const SplitIterator, b: *const SplitIterator) -> bool { !eq(a, b) }

/// This class implements the range that is returned by absl::str_split(). This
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
pub struct Splitter {
    pub text: basic_string_view<i8, CharTraitsI8>,
    pub delimiter: ByChar,
    pub predicate: AllowEmpty,
}

/// Partial specialization for a std::vector<absl::string_view>.
///
/// Optimized for the common case of splitting to a
/// std::vector<absl::string_view>. In this case we first split the results to
/// a small array of absl::string_view on the stack, to reduce reallocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertToContainerStringView {
    pub _empty: u8,
}

impl ConvertToContainerStringView {
    #[inline]
    pub unsafe fn call(ret: *mut VectorStringViewAllocator, this: Self, splitter: *const Splitter) {
        *ret = VectorStringViewAllocator::new();
        let _v = rt::guard(ret);
        rt::local!(ar, array<raw_view, 16>);
        let mut it = Splitter::begin(splitter);
        while !SplitIterator::at_end(&raw const it) {
            let mut index: usize = 0;
            loop {
                (*array::<raw_view, 16>::index(ar, index)).data = (*SplitIterator::arrow(&raw const it)).data();
                (*array::<raw_view, 16>::index(ar, index)).size = (*SplitIterator::arrow(&raw const it)).size();
                SplitIterator::inc(&raw mut it);
                index = index.wrapping_add(1);
                if !(index != array::<raw_view, 16>::size_2(ar) && !SplitIterator::at_end(&raw const it)) {
                    break;
                }
            }
            // We static_cast index to a signed type to work around overzealous
            // compiler warnings about signedness.
            VectorStringViewAllocator::insert_with_last_raw_view(
                ret,
                WrapIterStringView::from_ptr(VectorStringViewAllocator::end(ret)),
                array::<raw_view, 16>::begin(ar),
                array::<raw_view, 16>::begin(ar).add(index as isize),
            );
        }
        core::mem::forget(_v);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_view {
    pub data: *const i8,
    pub size: usize,
}

impl raw_view {
    #[inline]
    pub unsafe fn to_string_view(self) -> basic_string_view<i8, CharTraitsI8> {
        // NOLINT(runtime/explicit)
        basic_string_view::with_s(self.data, self.size)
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
pub struct ConvertToContainerString {
    pub _empty: u8,
}

impl ConvertToContainerString {
    #[inline]
    pub unsafe fn call(ret: *mut VectorStringAllocator, this: Self, splitter: *const Splitter) {
        let mut v = rt::room!(VectorStringViewAllocator);
        Splitter::to_string_view_vector(&raw mut v, splitter);
        let _v = rt::guard(&raw mut v);
        VectorStringAllocator::construct_with_first_first_4::<WrapIterStringView, basic_string_view<i8, CharTraitsI8>>(
            ret,
            VectorStringViewAllocator::begin_const(&raw const v),
            VectorStringViewAllocator::end_const(&raw const v),
        );
    }
}

impl Splitter {
    #[inline]
    pub unsafe fn new(input_text: basic_string_view<i8, CharTraitsI8>, d: ByChar, p: AllowEmpty) -> Self {
        Self { text: input_text, delimiter: d, predicate: p }
    }

    #[inline]
    pub unsafe fn text(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { (*this).text }

    #[inline]
    pub unsafe fn delimiter(this: *const Self) -> *const ByChar { &raw const (*this).delimiter }

    #[inline]
    pub unsafe fn predicate(this: *const Self) -> *const AllowEmpty { &raw const (*this).predicate }

    /// Range functions that iterate the split substrings as absl::string_view
    /// objects. These methods enable a Splitter to be used in a range-based for
    /// loop.
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SplitIterator {
        rt::local!(v = SplitIterator::construct(SplitIterator::INIT_STATE, this));
        *v
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SplitIterator {
        rt::local!(v = SplitIterator::construct(SplitIterator::END_STATE, this));
        *v
    }

    #[inline]
    pub unsafe fn to_string_vector(ret: *mut VectorStringAllocator, this: *const Self) {
        ConvertToContainerString::call(ret, rt::zeroed!(ConvertToContainerString), this);
    }

    #[inline]
    pub unsafe fn to_string_view_vector(ret: *mut VectorStringViewAllocator, this: *const Self) {
        ConvertToContainerStringView::call(ret, rt::zeroed!(ConvertToContainerStringView), this);
    }
}
