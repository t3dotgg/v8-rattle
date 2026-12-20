// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/search-util.cc

use crate::gen_::src::inspector::protocol::Debugger::{SearchMatch, SearchMatch_SearchMatchBuilder};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_SearchMatch_f5056, unique_ptr_V8Regex, unique_ptr_vector_usize};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    __Cr_vector_unique_ptr_SearchMatch_c7530, vector_ElementOfImplCorpusType, vector_pair_i32_String16,
};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_regex::V8Regex;

pub unsafe fn findMagicComment(ret: *mut String16, content: *const String16, name: *const String16, multiline: bool) {
    let length = String16::length(content);
    let nameLength = String16::length(name);
    let mut pos = length;
    let mut equalSignPos: usize = 0;
    let mut closingCommentPos: usize = 0;
    loop {
        pos = String16::reverseFind(content, name, pos);
        if pos == String16::kNotFound {
            String16::ctor(ret);
            return;
        }
        // Check for a /\/[\/*][@#][ \t]/ regexp (length of 4) before found name.
        if pos < 4 {
            String16::ctor(ret);
            return;
        }
        pos = pos.wrapping_sub(4);
        if String16::op_index(content, pos) != b'/' as u16 {
            continue;
        }
        if (String16::op_index(content, pos.wrapping_add(1)) != b'/' as u16 || multiline)
            && (String16::op_index(content, pos.wrapping_add(1)) != b'*' as u16 || !multiline)
        {
            continue;
        }
        if String16::op_index(content, pos.wrapping_add(2)) != b'#' as u16
            && String16::op_index(content, pos.wrapping_add(2)) != b'@' as u16
        {
            continue;
        }
        if String16::op_index(content, pos.wrapping_add(3)) != b' ' as u16
            && String16::op_index(content, pos.wrapping_add(3)) != 9
        {
            continue;
        }
        equalSignPos = pos.wrapping_add(4).wrapping_add(nameLength);
        if equalSignPos >= length {
            continue;
        }
        if String16::op_index(content, equalSignPos) != b'=' as u16 {
            continue;
        }
        if multiline {
            {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), c"*/".as_ptr());
                closingCommentPos = String16::find_String16_ref(content, t_1.live(), equalSignPos.wrapping_add(1));
            }
            if closingCommentPos == String16::kNotFound {
                String16::ctor(ret);
                return;
            }
        }
        break;
    }
    let urlPos = equalSignPos.wrapping_add(1);
    let mut match_ = rt::room!(String16);
    if multiline {
        String16::substring(&raw mut match_, content, urlPos, closingCommentPos.wrapping_sub(urlPos));
    } else {
        String16::substring(&raw mut match_, content, urlPos, (2147483647u32 * 2 + 1) as usize);
    }
    let _match = rt::guard(&raw mut match_);
    let newLine: usize = {
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_2.p(), c"\n".as_ptr());
        String16::find_String16_ref(&raw const match_, t_2.live(), 0)
    };
    if newLine != String16::kNotFound {
        {
            rt::temp!(t_3, String16);
            String16::substring(t_3.p(), &raw const match_, 0, newLine);
            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut match_, t_3.live());
        }
    }
    {
        rt::temp!(t_4, String16);
        String16::stripWhiteSpace(t_4.p(), &raw const match_);
        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut match_, t_4.live());
    }
    let mut i: usize = 0;
    while i < String16::length(&raw const match_) {
        let c = String16::op_index(&raw const match_, i);
        if c == b'"' as u16 || c == 39 || c == b' ' as u16 || c == 9 {
            String16::ctor_i8_ptr(ret, rt::EMPTY.as_ptr());
            return;
        }
        i = i.wrapping_add(1);
    }
    String16::v8_inspector_ctor_String16_ref_63135(ret, &raw mut match_);
}

pub unsafe fn createSearchRegexSource(ret: *mut String16, text: *const String16) {
    rt::local!(result, String16Builder);
    String16Builder::ctor(result);
    let _result = rt::guard(result);
    let mut i: usize = 0;
    while i < String16::length(text) {
        let c = String16::op_index(text, i);
        if c == b'[' as u16
            || c == b']' as u16
            || c == b'(' as u16
            || c == b')' as u16
            || c == b'{' as u16
            || c == b'}' as u16
            || c == b'+' as u16
            || c == b'-' as u16
            || c == b'*' as u16
            || c == b'.' as u16
            || c == b',' as u16
            || c == b'?' as u16
            || c == 92
            || c == b'^' as u16
            || c == b'$' as u16
            || c == b'|' as u16
        {
            String16Builder::append(result, 92);
        }
        String16Builder::append_u16(result, c);
        i = i.wrapping_add(1);
    }
    String16Builder::toString(ret, result);
}

pub unsafe fn lineEndings(text: *const String16) -> unique_ptr_vector_usize {
    let mut result = unique_ptr_vector_usize::new_165(rt::new_at(
        rt::operator_new(size_of::<vector_ElementOfImplCorpusType>()) as *mut vector_ElementOfImplCorpusType,
        vector_ElementOfImplCorpusType::new(),
    ));
    let _result = rt::guard(&raw mut result);
    rt::local!(lineEndString, String16);
    String16::ctor_i8_ptr(lineEndString, c"\n".as_ptr());
    let _lineEndString = rt::guard(lineEndString);
    let mut start: usize = 0;
    while start < String16::length(text) {
        let lineEnd = String16::find_String16_ref(text, lineEndString, start);
        if lineEnd == String16::kNotFound {
            break;
        }
        vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(result.op_arrow(), lineEnd);
        start = lineEnd.wrapping_add(1);
    }
    vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(result.op_arrow(), String16::length(text));
    core::mem::forget(_result);
    result
}

pub unsafe fn scriptRegexpMatchesByLines(
    ret: *mut vector_pair_i32_String16,
    regex: *const V8Regex,
    text: *const String16,
) {
    *ret = vector_pair_i32_String16::new();
    let _result = rt::guard(ret);
    if String16::isEmpty(text) {
        core::mem::forget(_result);
        return;
    }
    let mut endings = lineEndings(text);
    let _endings = rt::guard(&raw mut endings);
    let size = vector_ElementOfImplCorpusType::size(endings.op_arrow());
    let mut start: usize = 0;
    let mut lineNumber: usize = 0;
    while lineNumber < size {
        {
            let lineEnd = *vector_ElementOfImplCorpusType::__Cr_at_usize_ca7ed(endings.op_arrow(), lineNumber);
            let mut line = rt::room!(String16);
            String16::substring(&raw mut line, text, start, lineEnd.wrapping_sub(start));
            let _line = rt::guard(&raw mut line);
            if String16::length(&raw const line) != 0
                && String16::op_index(&raw const line, String16::length(&raw const line).wrapping_sub(1)) == 13
            {
                {
                    rt::temp!(t_1, String16);
                    String16::substring(t_1.p(), &raw const line, 0, String16::length(&raw const line).wrapping_sub(1));
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut line, t_1.live());
                }
            }
            let mut matchLength: i32 = 0;
            if V8Regex::match_(regex, &raw const line, 0, &raw mut matchLength) != -1 {
                {
                    rt::temp!(t_2, pair<i32, String16>);
                    pair::<i32, String16>::ctor_usize_ref_String16_ref_0(t_2.p(), lineNumber, &raw mut line);
                    vector_pair_i32_String16::push_back_pair_i32_String16_ref(ret, t_2.live());
                }
            }
            start = lineEnd.wrapping_add(1);
        }
        lineNumber = lineNumber.wrapping_add(1);
    }
    core::mem::forget(_result);
}

pub unsafe fn buildObjectForSearchMatch(
    lineNumber: i32,
    lineContent: *const String16,
) -> __Cr_unique_ptr_SearchMatch_f5056 {
    SearchMatch_SearchMatchBuilder::<6>::build(SearchMatch_SearchMatchBuilder::<2>::setLineContent(
        SearchMatch_SearchMatchBuilder::<0>::setLineNumber(&mut rt::scoped(SearchMatch::create()).0, lineNumber as f64),
        lineContent,
    ))
}

pub unsafe fn createSearchRegex(
    inspector: *mut V8InspectorImpl,
    query: *const String16,
    caseSensitive: bool,
    isRegex: bool,
) -> unique_ptr_V8Regex {
    let mut regexSource = rt::room!(String16);
    if isRegex {
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut regexSource, query);
    } else {
        createSearchRegexSource(&raw mut regexSource, query);
    }
    let _regexSource = rt::guard(&raw mut regexSource);
    let p_1 = rt::operator_new(size_of::<V8Regex>()) as *mut V8Regex;
    V8Regex::ctor(p_1, inspector, &raw const regexSource, caseSensitive, false);
    unique_ptr_V8Regex::new_165(p_1)
}

pub unsafe fn searchInTextByLinesImpl(
    ret: *mut __Cr_vector_unique_ptr_SearchMatch_c7530,
    inspector: *mut V8InspectorImpl,
    text: *const String16,
    query: *const String16,
    caseSensitive: bool,
    isRegex: bool,
) {
    let mut regex = createSearchRegex(inspector, query, caseSensitive, isRegex);
    let _regex = rt::guard(&raw mut regex);
    rt::local!(matches, vector_pair_i32_String16);
    scriptRegexpMatchesByLines(matches, regex.op_deref(), text);
    let _matches = rt::guard(matches);
    *ret = __Cr_vector_unique_ptr_SearchMatch_c7530::new();
    let _result = rt::guard(ret);
    __Cr_vector_unique_ptr_SearchMatch_c7530::__Cr_reserve_usize_4df19(ret, vector_pair_i32_String16::size(matches));
    for match_ in rt::each(vector_pair_i32_String16::begin(matches).__i_, vector_pair_i32_String16::end(matches).__i_) {
        __Cr_vector_unique_ptr_SearchMatch_c7530::__Cr_push_back_T_73067(
            ret,
            &mut rt::scoped(buildObjectForSearchMatch((*match_).first, &raw const (*match_).second)).0,
        );
    }
    core::mem::forget(_result);
}

pub unsafe fn findSourceURL(ret: *mut String16, content: *const String16, multiline: bool) {
    {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), c"sourceURL".as_ptr());
        findMagicComment(ret, content, t_1.live(), multiline);
    }
}

pub unsafe fn findSourceMapURL(ret: *mut String16, content: *const String16, multiline: bool) {
    {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), c"sourceMappingURL".as_ptr());
        findMagicComment(ret, content, t_1.live(), multiline);
    }
}

pub unsafe fn findDebugId(ret: *mut String16, content: *const String16, multiline: bool) {
    {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), c"debugId".as_ptr());
        findMagicComment(ret, content, t_1.live(), multiline);
    }
}
