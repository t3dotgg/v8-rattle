// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/search-util.cc

use crate::gen_::src::inspector::protocol::Debugger::{
    SearchMatch, SearchMatch_SearchMatchBuilder_0, SearchMatch_SearchMatchBuilder_2, SearchMatch_SearchMatchBuilder_6,
};
use crate::lib::__vector::vector::vector_usize;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_SearchMatch_f5056, unique_ptr_V8Regex, unique_ptr_vector_usize,
};
use crate::src::copies::lib::__utility::pair::pair_i32_String16;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_unique_ptr_SearchMatch_c7530, vector_pair_i32_String16};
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
    let urlPos: usize = equalSignPos.wrapping_add(1);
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
            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut match_, t_3.live())
        };
    }
    {
        rt::temp!(t_4, String16);
        String16::stripWhiteSpace(t_4.p(), &raw const match_);
        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut match_, t_4.live())
    };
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
    let mut result = rt::room!(String16Builder);
    String16Builder::ctor(&raw mut result);
    let _result = rt::guard(&raw mut result);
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
            String16Builder::append(&raw mut result, 92);
        }
        String16Builder::append_u16(&raw mut result, c);
        i = i.wrapping_add(1);
    }
    String16Builder::toString(ret, &raw mut result);
}

pub unsafe fn lineEndings(text: *const String16) -> unique_ptr_vector_usize {
    let mut result = unique_ptr_vector_usize::new_default_delete_vector_usize_0(rt::new_at(
        rt::operator_new(size_of::<vector_usize>()) as *mut vector_usize,
        vector_usize::__Cr_new_ed013(),
    ));
    let _result = rt::guard(&raw mut result);
    let mut lineEndString = rt::room!(String16);
    String16::ctor_i8_ptr(&raw mut lineEndString, c"\n".as_ptr());
    let _lineEndString = rt::guard(&raw mut lineEndString);
    let mut start: usize = 0;
    while start < String16::length(text) {
        let lineEnd = String16::find_String16_ref(text, &raw const lineEndString, start);
        if lineEnd == String16::kNotFound {
            break;
        }
        vector_usize::__Cr_push_back_usize_ref_dd770(result.op_arrow(), &raw const lineEnd);
        start = lineEnd.wrapping_add(1);
    }
    vector_usize::__Cr_push_back_usize_ref_dc848(result.op_arrow(), &mut String16::length(text));
    _result.forget();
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
        _result.forget();
        return;
    }
    let mut endings = lineEndings(text);
    let _endings = rt::guard(&raw mut endings);
    let size = vector_usize::__Cr_size_const_9a6d6(endings.op_arrow());
    let mut start: usize = 0;
    let mut lineNumber: usize = 0;
    while lineNumber < size {
        {
            let lineEnd = *vector_usize::at(endings.op_arrow(), lineNumber);
            let mut line = rt::room!(String16);
            String16::substring(&raw mut line, text, start, lineEnd.wrapping_sub(start));
            let _line = rt::guard(&raw mut line);
            if String16::length(&raw const line) != 0
                && String16::op_index(&raw const line, String16::length(&raw const line).wrapping_sub(1)) == 13
            {
                {
                    rt::temp!(t_1, String16);
                    String16::substring(t_1.p(), &raw const line, 0, String16::length(&raw const line).wrapping_sub(1));
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut line, t_1.live())
                };
            }
            let mut matchLength: i32 = 0;
            if V8Regex::match_(regex, &raw const line, 0, &raw mut matchLength) != -1 {
                {
                    rt::temp!(t_2, pair_i32_String16);
                    pair_i32_String16::ctor_usize_ref_String16_ref_0(t_2.p(), lineNumber, &raw mut line);
                    vector_pair_i32_String16::push_back(ret, t_2.live());
                }
            }
            start = lineEnd.wrapping_add(1);
        }
        lineNumber = lineNumber.wrapping_add(1);
    }
    _result.forget();
}

pub unsafe fn buildObjectForSearchMatch(
    lineNumber: i32,
    lineContent: *const String16,
) -> __Cr_unique_ptr_SearchMatch_f5056 {
    SearchMatch_SearchMatchBuilder_6::build(SearchMatch_SearchMatchBuilder_2::setLineContent(
        SearchMatch_SearchMatchBuilder_0::setLineNumber(&mut rt::scoped(SearchMatch::create()).0, lineNumber as f64),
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
    unique_ptr_V8Regex::new_default_delete_V8Regex_0_V8Regex_ptr(p_1)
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
    let mut matches = rt::room!(vector_pair_i32_String16);
    scriptRegexpMatchesByLines(&raw mut matches, regex.op_deref_V8Regex_ptr_0(), text);
    let _matches = rt::guard(&raw mut matches);
    *ret = __Cr_vector_unique_ptr_SearchMatch_c7530::new();
    let _result = rt::guard(ret);
    __Cr_vector_unique_ptr_SearchMatch_c7530::reserve(ret, vector_pair_i32_String16::size(&raw const matches));
    for match_ in rt::each(
        vector_pair_i32_String16::begin(&raw mut matches).__i_,
        vector_pair_i32_String16::end(&raw mut matches).__i_,
    ) {
        __Cr_vector_unique_ptr_SearchMatch_c7530::push_back(
            ret,
            &mut rt::scoped(buildObjectForSearchMatch((*match_).first, &raw const (*match_).second)).0,
        );
    }
    _result.forget();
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
