// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/search-util.cc

use crate::gen_::src::inspector::protocol::Debugger::SearchMatch;
use crate::lib::memory::{UniquePtrUsizeVector, allocator, default_delete, unique_ptr};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairString16, VectorSearchMatch_2, vector};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_regex::V8Regex;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn find_magic_comment(ret: Ptr<String16>, content: Ptr<String16>, name: Ptr<String16>, multiline: bool) {
    rt::dcheck!({
        rt::temp!(t_1, String16);
        String16::NOT_FOUND
            == name.find(
                {
                    t_1.p().construct_from_str(c"=".p());
                    t_1.live()
                },
                0,
            )
    });
    let length = content.length();
    let name_length = name.length();
    let mut pos = length;
    let mut equal_sign_pos: usize = 0;
    let mut closing_comment_pos: usize = 0;
    loop {
        pos = content.reverse_find(name, pos);
        if pos == String16::NOT_FOUND {
            *ret.m() = String16::new();
            return;
        }
        // Check for a /\/[\/*][@#][ \t]/ regexp (length of 4) before found name.
        if pos < 4 {
            *ret.m() = String16::new();
            return;
        }
        pos -= 4;
        if content.index(pos) != b'/' as u16 {
            continue;
        }
        if (content.index(pos.wrapping_add(1)) != b'/' as u16 || multiline)
            && (content.index(pos.wrapping_add(1)) != b'*' as u16 || !multiline)
        {
            continue;
        }
        if content.index(pos.wrapping_add(2)) != b'#' as u16 && content.index(pos.wrapping_add(2)) != b'@' as u16 {
            continue;
        }
        if content.index(pos.wrapping_add(3)) != b' ' as u16 && content.index(pos.wrapping_add(3)) != 9 {
            continue;
        }
        equal_sign_pos = pos.wrapping_add(4).wrapping_add(name_length);
        if equal_sign_pos >= length {
            continue;
        }
        if content.index(equal_sign_pos) != b'=' as u16 {
            continue;
        }
        if multiline {
            {
                rt::object!(t = String16::construct_from_str(c"*/".p()));
                closing_comment_pos = content.find(t, equal_sign_pos + 1);
            }
            if closing_comment_pos == String16::NOT_FOUND {
                *ret.m() = String16::new();
                return;
            }
        }
        break;
    }
    rt::dcheck!(equal_sign_pos != 0);
    rt::dcheck!(equal_sign_pos < length);
    rt::dcheck!(!multiline || closing_comment_pos != 0);
    let url_pos = equal_sign_pos.wrapping_add(1);
    let mut match_ = rt::room!(String16);
    if multiline {
        content.substring(match_.p(), url_pos, closing_comment_pos.wrapping_sub(url_pos));
    } else {
        content.substring(match_.p(), url_pos, (2147483647u32 * 2 + 1) as usize);
    }
    let _match = rt::guard(match_.p());
    let new_line: usize = {
        rt::object!(t = String16::construct_from_str(c"\n".p()));
        match_.find(t, 0)
    };
    if new_line != String16::NOT_FOUND {
        rt::object!(String16, t = match_.substring(0, new_line));
        match_.assign_move(t);
    }
    {
        rt::object!(String16, t = match_.strip_white_space());
        match_.assign_move(t);
    }
    let mut i: usize = 0;
    while i < match_.length() {
        let c = match_.index(i);
        if c == b'"' as u16 || c == 39 || c == b' ' as u16 || c == 9 {
            ret.construct_from_str(Ptr::new(rt::EMPTY.as_ptr()));
            return;
        }
        i += 1;
    }
    *ret.m() = String16::new_move(match_.p());
}

pub unsafe fn create_search_regex_source(ret: Ptr<String16>, text: Ptr<String16>) {
    rt::object!(result = String16Builder::construct());
    let mut i: usize = 0;
    while i < text.length() {
        let c = text.index(i);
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
            result.append_i8(92);
        }
        result.append_u16(c);
        i += 1;
    }
    result.to_string(ret);
}

pub unsafe fn line_endings(text: Ptr<String16>) -> UniquePtrUsizeVector {
    let mut result = UniquePtrUsizeVector::with_ptr(rt::new_at(
        rt::operator_new(size_of::<vector<usize, allocator<usize>>>()).cast::<vector<usize, allocator<usize>>>(),
        vector::<usize, allocator<usize>>::new(),
    ));
    let _result = rt::guard(result.p());
    rt::object!(line_end_string = String16::construct_from_str(c"\n".p()));
    let mut start: usize = 0;
    while start < text.length() {
        let line_end = text.find(line_end_string, start);
        if line_end == String16::NOT_FOUND {
            break;
        }
        result.arrow().push_back_copy_usize_2(line_end);
        start = line_end.wrapping_add(1);
    }
    result.arrow().push_back_usize(text.length());
    core::mem::forget(_result);
    result
}

pub unsafe fn script_regexp_matches_by_lines(
    ret: Ptr<VectorI32PairString16>,
    regex: Ptr<V8Regex>,
    text: Ptr<String16>,
) {
    *ret.m() = VectorI32PairString16::new();
    let _result = rt::guard(ret);
    if text.is_empty() {
        core::mem::forget(_result);
        return;
    }
    rt::scoped!(UniquePtrUsizeVector, endings = line_endings(text));
    let size = endings.arrow().size();
    let mut start: usize = 0;
    let mut line_number: usize = 0;
    while line_number < size {
        {
            let line_end = *endings.arrow().at_mut(line_number);
            rt::object!(String16, mut line = text.substring(start, line_end.wrapping_sub(start)));
            if line.length() != 0 && line.index(line.length().wrapping_sub(1)) == 13 {
                rt::object!(String16, t = line.substring(0, line.length().wrapping_sub(1)));
                line.assign_move(t);
            }
            let mut match_length: i32 = 0;
            if regex.match_(line.p(), 0, match_length.p()) != -1 {
                ret.push_back_move_2(Ptr::to(
                    &mut rt::scoped(pair::<i32, String16>::with_u1_i32(line_number, line.p())).0,
                ));
            }
            start = line_end.wrapping_add(1);
        }
        line_number = line_number.wrapping_add(1);
    }
    core::mem::forget(_result);
}

pub unsafe fn build_object_for_search_match(
    line_number: i32,
    line_content: Ptr<String16>,
) -> unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    Ptr::to(&mut rt::scoped(SearchMatch::create()).0)
        .set_line_number(line_number as f64)
        .set_line_content(line_content)
        .build()
}

pub unsafe fn create_search_regex(
    inspector: Ptr<V8InspectorImpl>,
    query: Ptr<String16>,
    case_sensitive: bool,
    is_regex: bool,
) -> unique_ptr<V8Regex, default_delete<V8Regex>> {
    let mut regex_source = rt::room!(String16);
    if is_regex {
        regex_source = String16::new_copy(query);
    } else {
        create_search_regex_source(regex_source.p(), query);
    }
    let _regex_source = rt::guard(regex_source.p());
    let p = rt::operator_new(size_of::<V8Regex>()).cast::<V8Regex>();
    p.construct(inspector, regex_source.p(), case_sensitive, false);
    unique_ptr::with_ptr(p)
}

pub unsafe fn search_in_text_by_lines_impl(
    ret: Ptr<VectorSearchMatch_2>,
    inspector: Ptr<V8InspectorImpl>,
    text: Ptr<String16>,
    query: Ptr<String16>,
    case_sensitive: bool,
    is_regex: bool,
) {
    rt::scoped!(unique_ptr<V8Regex, default_delete<V8Regex>>, regex = create_search_regex(inspector, query, case_sensitive, is_regex));
    rt::object!(VectorI32PairString16, matches = script_regexp_matches_by_lines(regex.deref(), text));
    *ret.m() = VectorSearchMatch_2::new();
    let _result = rt::guard(ret);
    ret.reserve(matches.size());
    for match_ in rt::each(matches.begin_mut().__i, matches.end_mut().__i) {
        ret.push_back(Ptr::to(&mut rt::scoped(build_object_for_search_match(match_.first, match_.second.p())).0));
    }
    core::mem::forget(_result);
}

pub unsafe fn find_source_url(ret: Ptr<String16>, content: Ptr<String16>, multiline: bool) {
    rt::object!(t = String16::construct_from_str(c"sourceURL".p()));
    find_magic_comment(ret, content, t, multiline);
}

pub unsafe fn find_source_map_url(ret: Ptr<String16>, content: Ptr<String16>, multiline: bool) {
    rt::object!(t = String16::construct_from_str(c"sourceMappingURL".p()));
    find_magic_comment(ret, content, t, multiline);
}

pub unsafe fn find_debug_id(ret: Ptr<String16>, content: Ptr<String16>, multiline: bool) {
    rt::object!(t = String16::construct_from_str(c"debugId".p()));
    find_magic_comment(ret, content, t, multiline);
}
