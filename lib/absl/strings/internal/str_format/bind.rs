// Copyright 2020 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/strings/internal/str_format/bind.h

use crate::imports::print;
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::absl::strings::str_format::UntypedFormatSpec;
use crate::lib::absl::types::span::Span;
use crate::lib::memory::allocator;
use crate::lib::ostream::ostream;
use crate::lib::string_view::string_view;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVectorFormatArgImpl;
use rt::{Place as _, Ptr, Text as _};

/// This is the type-erased class that the implementation uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFormatSpecImpl {
    pub data: Ptr<rt::c_void>,
    pub size: usize,
}

impl UntypedFormatSpecImpl {
    #[inline]
    pub unsafe fn new(s: string_view) -> Self { Self { data: s.data().cast(), size: s.size() } }

    #[inline]
    pub unsafe fn extract<const N: usize, const M: usize>(s: Ptr<FormatSpecTemplate2<N, M>>) -> Ptr<Self> {
        s.spec_.p()
    }

    #[inline]
    pub unsafe fn extract_2<const N: usize>(s: Ptr<FormatSpecTemplate<N>>) -> Ptr<Self> { s.spec_.p() }

    #[inline]
    pub unsafe fn extract_6<const N: usize, const M: usize>(s: Ptr<FormatSpecTemplate_2<N, M>>) -> Ptr<Self> {
        s.spec_.p()
    }

    #[inline]
    pub unsafe fn extract_3<const N: usize, const M: usize, const K: usize>(
        s: Ptr<FormatSpecTemplate3<N, M, K>>,
    ) -> Ptr<Self> {
        s.spec_.p()
    }

    #[inline]
    pub unsafe fn extract_5<const N: usize, const M: usize, const K: usize, const L: usize, const N2: usize>(
        s: Ptr<FormatSpecTemplate5<N, M, K, L, N2>>,
    ) -> Ptr<Self> {
        s.spec_.p()
    }

    #[inline]
    pub unsafe fn extract_7<const N: usize, const M: usize, const K: usize>(
        s: Ptr<FormatSpecTemplate655355<N, M, K>>,
    ) -> Ptr<Self> {
        s.spec_.p()
    }

    #[inline]
    pub unsafe fn extract_4<const N: usize, const M: usize, const K: usize>(
        s: Ptr<FormatSpecTemplate4<N, M, K>>,
    ) -> Ptr<Self> {
        s.spec_.p()
    }

    #[inline]
    pub unsafe fn extract_9(s: Ptr<FormatSpecTemplate655355_917503>) -> Ptr<Self> { s.spec_.p() }
}

/// Implicitly convertible from `const char*`, `string_view`, and the
/// `ExtendedParsedFormat` type. This abstraction allows all format functions to
/// operate on any without providing too many overloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate2<const ARGS0: usize, const ARGS1: usize> {
    pub base: UntypedFormatSpec,
}

rt::derives!([const ARGS0: usize, const ARGS1: usize] FormatSpecTemplate2<ARGS0, ARGS1>, base: UntypedFormatSpec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate<const ARGS0: usize> {
    pub base: UntypedFormatSpec,
}

rt::derives!([const ARGS0: usize] FormatSpecTemplate<ARGS0>, base: UntypedFormatSpec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_2<const ARGS0: usize, const ARGS6: usize> {
    pub base: UntypedFormatSpec,
}

rt::derives!([const ARGS0: usize, const ARGS6: usize] FormatSpecTemplate_2<ARGS0, ARGS6>, base: UntypedFormatSpec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate3<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> {
    pub base: UntypedFormatSpec,
}

rt::derives!([const ARGS0: usize, const ARGS1: usize, const ARGS2: usize] FormatSpecTemplate3<ARGS0, ARGS1, ARGS2>, base: UntypedFormatSpec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate5<
    const ARGS0: usize,
    const ARGS1: usize,
    const ARGS2: usize,
    const ARGS3: usize,
    const ARGS4: usize,
> {
    pub base: UntypedFormatSpec,
}

rt::derives!([const ARGS0: usize, const ARGS1: usize, const ARGS2: usize, const ARGS3: usize, const ARGS4: usize] FormatSpecTemplate5<ARGS0, ARGS1, ARGS2, ARGS3, ARGS4>, base: UntypedFormatSpec);

pub type FormatSpecTemplate655355_786440 = FormatSpecTemplate5<262148, 655355, 524292, 655355, 262148>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate655355<const ARGS0: usize, const ARGS2: usize, const ARGS5: usize> {
    pub base: UntypedFormatSpec,
}

rt::derives!([const ARGS0: usize, const ARGS2: usize, const ARGS5: usize] FormatSpecTemplate655355<ARGS0, ARGS2, ARGS5>, base: UntypedFormatSpec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate655355_917503 {
    pub base: UntypedFormatSpec,
}

rt::derives!(FormatSpecTemplate655355_917503, base: UntypedFormatSpec);

pub type FormatSpecTemplate655355_917503_2 = FormatSpecTemplate5<262148, 655355, 655355, 655355, 655355>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate4<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> {
    pub base: UntypedFormatSpec,
}

rt::derives!([const ARGS0: usize, const ARGS1: usize, const ARGS2: usize] FormatSpecTemplate4<ARGS0, ARGS1, ARGS2>, base: UntypedFormatSpec);

pub type FormatSpecTemplate524292 = FormatSpecTemplate5<524292, 524292, 524292, 655355, 524292>;

pub type FormatSpecTemplate655355_1048584 = FormatSpecTemplate5<524292, 655355, 655355, 524292, 655355>;

pub type FormatSpecTemplate655355_1179647 = FormatSpecTemplate5<524292, 655355, 655355, 655355, 655355>;

pub type FormatSpecTemplate655355_655355 = FormatSpecTemplate5<655355, 655355, 655355, 524292, 655355>;

impl<const ARGS0: usize, const ARGS1: usize> FormatSpecTemplate2<ARGS0, ARGS1> {
    /// Good format overload.
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl<const ARGS0: usize> FormatSpecTemplate<ARGS0> {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl<const ARGS0: usize, const ARGS6: usize> FormatSpecTemplate_2<ARGS0, ARGS6> {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> FormatSpecTemplate3<ARGS0, ARGS1, ARGS2> {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize, const ARGS3: usize, const ARGS4: usize>
    FormatSpecTemplate5<ARGS0, ARGS1, ARGS2, ARGS3, ARGS4>
{
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl<const ARGS0: usize, const ARGS2: usize, const ARGS5: usize> FormatSpecTemplate655355<ARGS0, ARGS2, ARGS5> {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl FormatSpecTemplate655355_917503 {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> FormatSpecTemplate4<ARGS0, ARGS1, ARGS2> {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Streamable {
    pub format: Ptr<UntypedFormatSpecImpl>,
    pub args: InlinedVectorFormatArgImpl,
}

impl Streamable {
    #[inline]
    pub unsafe fn destroy(&self) { self.args.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, format: Ptr<UntypedFormatSpecImpl>, args: Span<FormatArgImpl>) {
        self.m().format = format;
        self.args.construct_with_first(args.begin(), args.end(), rt::zeroed!(allocator<FormatArgImpl>));
    }
}

#[inline]
pub unsafe fn print_streamable(os: Ptr<ostream>, l: Ptr<Streamable>) -> Ptr<ostream> {
    Ptr::new(print(l.raw(), os.raw()))
}

impl rt::Destroy for Streamable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Streamable) { Streamable::destroy(&*this) }
}
