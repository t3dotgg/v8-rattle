// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/src/gtest-matchers.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, Eq_string, MatcherBase, MatcherBase_string_ref, MatcherBase_string_view, MatcherBase_string_view_ref,
    Matcher_string, Matcher_string_VTABLE, Matcher_string_ref, Matcher_string_ref_VTABLE, Matcher_string_view,
    Matcher_string_view_VTABLE, Matcher_string_view_ref, Matcher_string_view_ref_VTABLE,
};

impl Matcher_string_ref {
    // The Google C++ Testing and Mocking Framework (Google Test)
    //
    // This file implements just enough of the matcher interface to allow
    // EXPECT_DEATH and friends to accept a matcher argument.

    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a std::string object.
    /// NOLINT
    /// Constructs a matcher that matches a const std::string& whose value is
    /// equal to s.
    pub unsafe fn ctor_string_ref(this: *mut Self, s: *const basic_string<i8>) {
        *(this as *mut MatcherBase_string_ref) = MatcherBase_string_ref::internal_new_ed8ac();
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), s);
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }

    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a const std::string& whose value is
    /// equal to s.
    pub unsafe fn ctor(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase_string_ref) = MatcherBase_string_ref::internal_new_ed8ac();
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), s, rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl Matcher_string {
    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a string object.
    /// NOLINT
    /// Constructs a matcher that matches a std::string whose value is equal to
    /// s.
    pub unsafe fn ctor_string_ref(this: *mut Self, s: *const basic_string<i8>) {
        *(this as *mut MatcherBase<basic_string<i8>>) = <MatcherBase<basic_string<i8>>>::internal_new_1e32f();
        (*this).base.base.vptr = &raw const Matcher_string_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), s);
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }

    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a std::string whose value is equal to
    /// s.
    pub unsafe fn ctor(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase<basic_string<i8>>) = <MatcherBase<basic_string<i8>>>::internal_new_1e32f();
        (*this).base.base.vptr = &raw const Matcher_string_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), s, rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl Matcher_string_view_ref {
    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a std::string object.
    /// NOLINT
    /// Constructs a matcher that matches a const StringView& whose value is
    /// equal to s.
    pub unsafe fn ctor_string_ref(this: *mut Self, s: *const basic_string<i8>) {
        *(this as *mut MatcherBase_string_view_ref) = MatcherBase_string_view_ref::internal_new_24069();
        (*this).base.base.vptr = &raw const Matcher_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), s);
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }

    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a const StringView& whose value is
    /// equal to s.
    pub unsafe fn ctor(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase_string_view_ref) = MatcherBase_string_view_ref::internal_new_24069();
        (*this).base.base.vptr = &raw const Matcher_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), s, rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }

    /// Allows the user to pass std::string_views directly.
    /// NOLINT
    /// Constructs a matcher that matches a const StringView& whose value is
    /// equal to s.
    pub unsafe fn ctor_string_view(this: *mut Self, s: basic_string_view<i8, char_traits_i8>) {
        *(this as *mut MatcherBase_string_view_ref) = MatcherBase_string_view_ref::internal_new_24069();
        (*this).base.base.vptr = &raw const Matcher_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::ctor_string_view_0(t_3.p(), s, rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl Matcher_string_view {
    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a std::string object.
    /// NOLINT
    /// Constructs a matcher that matches a StringView whose value is equal to
    /// s.
    pub unsafe fn ctor_string_ref(this: *mut Self, s: *const basic_string<i8>) {
        *(this as *mut MatcherBase_string_view) = MatcherBase_string_view::internal_new_7198f();
        (*this).base.base.vptr = &raw const Matcher_string_view_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), s);
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }

    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a StringView whose value is equal to
    /// s.
    pub unsafe fn ctor(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase_string_view) = MatcherBase_string_view::internal_new_7198f();
        (*this).base.base.vptr = &raw const Matcher_string_view_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), s, rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }

    /// Allows the user to pass std::string_views directly.
    /// NOLINT
    /// Constructs a matcher that matches a StringView whose value is equal to
    /// s.
    pub unsafe fn ctor_string_view(this: *mut Self, s: basic_string_view<i8, char_traits_i8>) {
        *(this as *mut MatcherBase_string_view) = MatcherBase_string_view::internal_new_7198f();
        (*this).base.base.vptr = &raw const Matcher_string_view_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, EqMatcher<basic_string<i8>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_string_void(t_1.p(), {
                Eq_string(t_2.p(), {
                    <basic_string<i8>>::ctor_string_view_0(t_3.p(), s, rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
                t_2.live()
            });
            Self::op_assign(this, t_1.live());
        }
    }
}
