// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-grammar.h

use crate::lib::string_view::string_view;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl_PatternNode;

pub static kStrLiteral0: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"$".as_ptr(), __size_: 1 });

pub static kStrLiteral14: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"&&".as_ptr(), __size_: 2 });

pub static kStrLiteral43: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"(".as_ptr(), __size_: 1 });

pub static kStrLiteral38: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"(?!".as_ptr(), __size_: 3 });

pub static kStrLiteral44: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"(?:".as_ptr(), __size_: 3 });

pub static kStrLiteral40: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"(?<!".as_ptr(), __size_: 4 });

pub static kStrLiteral39: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"(?<=".as_ptr(), __size_: 4 });

pub static kStrLiteral36: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"(?=".as_ptr(), __size_: 3 });

pub static kStrLiteral37: rt::Const<string_view> = rt::Const::new(string_view { __data_: c")".as_ptr(), __size_: 1 });

pub static kStrLiteral41: rt::Const<string_view> = rt::Const::new(string_view { __data_: c",".as_ptr(), __size_: 1 });

pub static kStrLiteral8: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"-".as_ptr(), __size_: 1 });

pub static kStrLiteral50: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"--".as_ptr(), __size_: 2 });

pub static kStrLiteral2: rt::Const<string_view> = rt::Const::new(string_view { __data_: c".".as_ptr(), __size_: 1 });

pub static kStrLiteral7: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"/".as_ptr(), __size_: 1 });

pub static kStrLiteral3: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"0".as_ptr(), __size_: 1 });

pub static kStrLiteral5: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"<".as_ptr(), __size_: 1 });

pub static kStrLiteral48: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"=".as_ptr(), __size_: 1 });

pub static kStrLiteral6: rt::Const<string_view> = rt::Const::new(string_view { __data_: c">".as_ptr(), __size_: 1 });

pub static kStrLiteral4: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"?".as_ptr(), __size_: 1 });

pub static kStrLiteral35: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"B".as_ptr(), __size_: 1 });

pub static kStrLiteral9: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"[".as_ptr(), __size_: 1 });

pub static kStrLiteral47: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"\\\\u".as_ptr(), __size_: 3 });

pub static kStrLiteral10: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"]".as_ptr(), __size_: 1 });

pub static kStrLiteral49: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"^".as_ptr(), __size_: 1 });

pub static kStrLiteral1: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"_".as_ptr(), __size_: 1 });

pub static kStrLiteral11: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"b".as_ptr(), __size_: 1 });

pub static kStrLiteral46: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"c".as_ptr(), __size_: 1 });

pub static kStrLiteral45: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"k".as_ptr(), __size_: 1 });

pub static kStrLiteral12: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"q{".as_ptr(), __size_: 2 });

pub static kStrLiteral33: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"u".as_ptr(), __size_: 1 });

pub static kStrLiteral34: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"u{".as_ptr(), __size_: 2 });

pub static kStrLiteral42: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"{".as_ptr(), __size_: 1 });

pub static kStrLiteral13: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"}".as_ptr(), __size_: 1 });

pub static kStrCharSet0: rt::Const<string_view> = rt::Const::new(string_view { __data_: c".".as_ptr(), __size_: 1 });

pub static kStrCharSet17: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[&!#%,:;<=>@`~-]".as_ptr(), __size_: 16 });

pub static kStrCharSet9: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[*+?]".as_ptr(), __size_: 5 });

pub static kStrCharSet5: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[0-9]".as_ptr(), __size_: 5 });

pub static kStrCharSet7: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[0-9a-fA-F]".as_ptr(), __size_: 11 });

pub static kStrCharSet6: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[1-9]".as_ptr(), __size_: 5 });

pub static kStrCharSet15: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[\\\\]".as_ptr(), __size_: 4 });

pub static kStrCharSet2: rt::Const<string_view> = rt::Const::new(string_view {
    __data_: c"[\\p{Lu}\\p{Ll}\\p{Lt}\\p{Lm}\\p{Lo}\\p{Nl}\\p{Mn}\\p{Mc}\\p{Nd}\\p{Pc}]".as_ptr(),
    __size_: 62,
});

pub static kStrCharSet1: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[\\p{Lu}\\p{Ll}\\p{Lt}\\p{Lm}\\p{Lo}\\p{Nl}]".as_ptr(), __size_: 38 });

pub static kStrCharSet3: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[\\x{200C}\\x{200D}]".as_ptr(), __size_: 18 });

pub static kStrCharSet12: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[\\x{D800}-\\x{DBFF}]".as_ptr(), __size_: 19 });

pub static kStrCharSet13: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[\\x{DC00}-\\x{DFFF}]".as_ptr(), __size_: 19 });

pub static kStrCharSet10: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[^$\\\\.*+?()[\\]{}|]".as_ptr(), __size_: 18 });

pub static kStrCharSet8: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"[^$]".as_ptr(), __size_: 4 });

pub static kStrCharSet4: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[a-zA-Z]".as_ptr(), __size_: 8 });

pub static kStrCharSet14: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[dDsSwW]".as_ptr(), __size_: 8 });

pub static kStrCharSet11: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[fnrtv]".as_ptr(), __size_: 7 });

pub static kStrCharSet18: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"[pP]".as_ptr(), __size_: 4 });

#[inline]
pub unsafe fn InPatternGrammar(ret: *mut InGrammarImpl_PatternNode) { *ret = InGrammarImpl_PatternNode::new(); }
