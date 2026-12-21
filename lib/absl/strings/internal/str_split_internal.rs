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
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// This class is implicitly constructible from everything that absl::string_view
/// is implicitly constructible from, except for rvalue strings.  This means it
/// can be used as a function parameter in places where passing a temporary
/// string might cause memory lifetime issues.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertibleToStringView {
    pub value: string_view,
}

impl ConvertibleToStringView {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { value: string_view::from_value(s) } }

    #[inline]
    pub unsafe fn from_string_view(s: string_view) -> Self { Self { value: s } }

    #[inline]
    pub unsafe fn value(self) -> string_view { self.value }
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
    pub curr: string_view,
    pub splitter: Ptr<Splitter>,
    pub delimiter: ByChar,
    pub predicate: AllowEmpty,
}

pub type SplitIteratorState = u32;
impl SplitIterator {
    pub const INIT_STATE: SplitIteratorState = 0;
    pub const LAST_STATE: SplitIteratorState = 1;
    pub const END_STATE: SplitIteratorState = 2;

    #[inline]
    pub unsafe fn construct(&self, state: SplitIteratorState, splitter: Ptr<Splitter>) {
        self.m().pos = 0;
        self.m().state = state;
        self.m().curr = string_view::new();
        self.m().splitter = splitter;
        self.m().delimiter = *splitter.delimiter();
        _ = *splitter.predicate();
        // Hack to maintain backward compatibility. This one block makes it so an
        // empty absl::string_view whose .data() happens to be nullptr behaves
        // *differently* from an otherwise empty absl::string_view whose .data() is
        // not nullptr. This is an undesirable difference in general, but this
        // behavior is maintained to avoid breaking existing code that happens to
        // depend on this old behavior/bug. Perhaps it will be fixed one day. The
        // difference in behavior is as follows:
        //   split(absl::string_view(""), '-');  // {""}
        //   split(absl::string_view(), '-');    // {}
        if self.splitter.text().data().is_null() {
            self.m().state = Self::END_STATE;
            self.m().pos = self.splitter.text().size();
            return;
        }
        if self.state == Self::END_STATE {
            self.m().pos = self.splitter.text().size();
        } else {
            self.inc();
        }
    }

    #[inline]
    pub unsafe fn at_end(&self) -> bool { self.state == Self::END_STATE }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<string_view> { self.curr.p() }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<string_view> { self.curr.p() }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        loop {
            if self.state == Self::LAST_STATE {
                self.m().state = Self::END_STATE;
                return self.p();
            }
            let text = self.splitter.text();
            let d: string_view = rt::same_bytes(find(self.delimiter.p().raw(), rt::same_bytes(text), self.pos));
            if d.data() == text.data().add(text.size()) {
                self.m().state = Self::LAST_STATE;
            }
            self.m().curr = text.substr_i8(self.pos, rt::ptr_diff(d.data(), text.data().add(self.pos)) as usize);
            self.m().pos = self.pos.wrapping_add(self.curr.size().wrapping_add(d.size()));
            if self.predicate.call(self.curr) {
                break;
            }
        }
        self.p()
    }
}

#[inline]
pub unsafe fn eq(a: Ptr<SplitIterator>, b: Ptr<SplitIterator>) -> bool { a.state == b.state && a.pos == b.pos }

#[inline]
pub unsafe fn ne(a: Ptr<SplitIterator>, b: Ptr<SplitIterator>) -> bool { !eq(a, b) }

rt::leads!(SplitIterator => string_view, |this| this.arrow());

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
    pub text: string_view,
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
    pub unsafe fn call(self, ret: Ptr<vector<string_view, allocator<string_view>>>, splitter: Ptr<Splitter>) {
        *ret.m() = vector::new();
        let _v = rt::guard(ret);
        rt::local!(ar, array<raw_view, 16>);
        let it = splitter.begin();
        while !it.at_end() {
            let mut index: usize = 0;
            loop {
                ar.index_mut(index).m().data = it.data();
                ar.index_mut(index).m().size = it.size();
                it.inc();
                index = index.wrapping_add(1);
                if !(index != ar.size_2() && !it.at_end()) {
                    break;
                }
            }
            // We static_cast index to a signed type to work around overzealous
            // compiler warnings about signedness.
            ret.insert_copy_with_last_raw_view(
                __wrap_iter::from_ptr(ret.end_mut()),
                ar.begin_mut(),
                ar.begin_mut().add(index as isize),
            );
        }
        core::mem::forget(_v);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_view {
    pub data: Ptr<i8>,
    pub size: usize,
}

impl raw_view {
    #[inline]
    pub unsafe fn to_string_view(self) -> string_view {
        // NOLINT(runtime/explicit)
        string_view::with_value(self.data, self.size)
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
    pub unsafe fn call(self, ret: Ptr<vector<string, allocator<string>>>, splitter: Ptr<Splitter>) {
        rt::object!(vector<string_view, allocator<string_view>>, mut v = splitter.to_string_view());
        *ret.m() = vector::with_first_first_3(v.begin(), v.end());
    }
}

impl Splitter {
    #[inline]
    pub unsafe fn new(input_text: string_view, d: ByChar, p: AllowEmpty) -> Self {
        Self { text: input_text, delimiter: d, predicate: p }
    }

    #[inline]
    pub unsafe fn text(&self) -> string_view { self.text }

    #[inline]
    pub unsafe fn delimiter(&self) -> Ptr<ByChar> { self.delimiter.p() }

    #[inline]
    pub unsafe fn predicate(&self) -> Ptr<AllowEmpty> { self.predicate.p() }

    /// Range functions that iterate the split substrings as absl::string_view
    /// objects. These methods enable a Splitter to be used in a range-based for
    /// loop.
    #[inline]
    pub unsafe fn begin(&self) -> SplitIterator {
        rt::local!(v = SplitIterator::construct(SplitIterator::INIT_STATE, self.p()));
        *v
    }

    #[inline]
    pub unsafe fn end(&self) -> SplitIterator {
        rt::local!(v = SplitIterator::construct(SplitIterator::END_STATE, self.p()));
        *v
    }

    #[inline]
    pub unsafe fn to_string(&self, ret: Ptr<vector<string, allocator<string>>>) {
        rt::zeroed!(ConvertToContainerString).call(ret, self.p());
    }

    #[inline]
    pub unsafe fn to_string_view(&self, ret: Ptr<vector<string_view, allocator<string_view>>>) {
        rt::zeroed!(ConvertToContainerStringView).call(ret, self.p());
    }
}
