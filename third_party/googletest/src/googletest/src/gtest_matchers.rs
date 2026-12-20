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

use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::eq;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::ConstructWithValueAndValue;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, MATCHER_STRING_BASIC_STRING_VTABLE, MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE,
    MATCHER_STRING_VIEW_VTABLE, MATCHER_STRING_VTABLE, MatcherBase, MatcherString, MatcherStringBasicString,
    MatcherStringView, MatcherStringViewBasicStringView,
};

impl MatcherString {
    // The Google C++ Testing and Mocking Framework (Google Test)
    //
    // This file implements just enough of the matcher interface to allow
    // EXPECT_DEATH and friends to accept a matcher argument.

    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a std::string object.
    /// NOLINT
    /// Constructs a matcher that matches a const std::string& whose value is
    /// equal to s.
    pub unsafe fn construct_from_string(this: *mut Self, s: *const string) {
        *(this as *mut MatcherBase<*const string, string>) = MatcherBase::<*const string, string>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct_from_value::<EqMatcher<string>, *mut EqMatcher<string>>(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::new_copy(s);
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }
}

rt::forward!(MatcherString as ConstructWithValueAndValue<*const string>: construct(this: *mut Self, s: *const string) = Self::construct_from_string);

impl MatcherString {
    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a const std::string& whose value is
    /// equal to s.
    pub unsafe fn construct_from_str(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase<*const string, string>) = MatcherBase::<*const string, string>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct_from_value::<EqMatcher<string>, *mut EqMatcher<string>>(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::with_value(s, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }
}

rt::forward!(MatcherString as ConstructWithValueAndValue<*const i8>: construct(this: *mut Self, s: *const i8) = Self::construct_from_str);

impl MatcherStringBasicString {
    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a string object.
    /// NOLINT
    /// Constructs a matcher that matches a std::string whose value is equal to
    /// s.
    pub unsafe fn construct_from_string(this: *mut Self, s: *const string) {
        *(this as *mut MatcherBase<string>) = <MatcherBase<string>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_BASIC_STRING_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::new_copy(s);
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }

    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a std::string whose value is equal to
    /// s.
    pub unsafe fn construct_from_str(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase<string>) = <MatcherBase<string>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_BASIC_STRING_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::with_value(s, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }
}

impl MatcherStringView {
    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a std::string object.
    /// NOLINT
    /// Constructs a matcher that matches a const StringView& whose value is
    /// equal to s.
    pub unsafe fn construct_from_string(this: *mut Self, s: *const string) {
        *(this as *mut MatcherBase<*const string_view, string_view>) =
            MatcherBase::<*const string_view, string_view>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::new_copy(s);
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }

    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a const StringView& whose value is
    /// equal to s.
    pub unsafe fn construct_from_str(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase<*const string_view, string_view>) =
            MatcherBase::<*const string_view, string_view>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::with_value(s, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }

    /// Allows the user to pass std::string_views directly.
    /// NOLINT
    /// Constructs a matcher that matches a const StringView& whose value is
    /// equal to s.
    pub unsafe fn construct_from_string_view(this: *mut Self, s: string_view) {
        *(this as *mut MatcherBase<*const string_view, string_view>) =
            MatcherBase::<*const string_view, string_view>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::with_string_view(s, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }
}

impl MatcherStringViewBasicStringView {
    /// Allows the user to write str instead of Eq(str) sometimes, where
    /// str is a std::string object.
    /// NOLINT
    /// Constructs a matcher that matches a StringView whose value is equal to
    /// s.
    pub unsafe fn construct_from_string(this: *mut Self, s: *const string) {
        *(this as *mut MatcherBase<string_view>) = <MatcherBase<string_view>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::new_copy(s);
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }

    /// Allows the user to write "foo" instead of Eq("foo") sometimes.
    /// NOLINT
    /// Constructs a matcher that matches a StringView whose value is equal to
    /// s.
    pub unsafe fn construct_from_str(this: *mut Self, s: *const i8) {
        *(this as *mut MatcherBase<string_view>) = <MatcherBase<string_view>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::with_value(s, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }

    /// Allows the user to pass std::string_views directly.
    /// NOLINT
    /// Constructs a matcher that matches a StringView whose value is equal to
    /// s.
    pub unsafe fn construct_from_string_view(this: *mut Self, s: string_view) {
        *(this as *mut MatcherBase<string_view>) = <MatcherBase<string_view>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, EqMatcher<string>);
            rt::temp!(t_3, Self);
            Self::construct(t_3.p(), {
                eq(t_2.p(), {
                    *t.p() = string::with_string_view(s, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
            Self::assign_move(this, t_3.live());
        }
    }
}
