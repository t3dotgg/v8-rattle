// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/search-util.cc

use crate::gen_::src::inspector::protocol::Debugger::{SearchMatch, SearchMatchBuilder};
use crate::lib::memory::{UniquePtrUsizeVector, allocator, default_delete, unique_ptr};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairString16, VectorSearchMatch_2, vector};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_regex::V8Regex;

pub unsafe fn find_magic_comment(ret: *mut String16, content: *const String16, name: *const String16, multiline: bool) {
    rt::dcheck!({
        rt::temp!(t_1, String16);
        String16::NOT_FOUND
            == String16::find(
                name,
                {
                    String16::construct_from_str(t_1.p(), c"=".as_ptr());
                    t_1.live()
                },
                0,
            )
    });
    let length = String16::length(content);
    let name_length = String16::length(name);
    let mut pos = length;
    let mut equal_sign_pos: usize = 0;
    let mut closing_comment_pos: usize = 0;
    loop {
        pos = String16::reverse_find(content, name, pos);
        if pos == String16::NOT_FOUND {
            *ret = String16::new();
            return;
        }
        // Check for a /\/[\/*][@#][ \t]/ regexp (length of 4) before found name.
        if pos < 4 {
            *ret = String16::new();
            return;
        }
        pos -= 4;
        if String16::index(content, pos) != b'/' as u16 {
            continue;
        }
        if (String16::index(content, pos.wrapping_add(1)) != b'/' as u16 || multiline)
            && (String16::index(content, pos.wrapping_add(1)) != b'*' as u16 || !multiline)
        {
            continue;
        }
        if String16::index(content, pos.wrapping_add(2)) != b'#' as u16
            && String16::index(content, pos.wrapping_add(2)) != b'@' as u16
        {
            continue;
        }
        if String16::index(content, pos.wrapping_add(3)) != b' ' as u16
            && String16::index(content, pos.wrapping_add(3)) != 9
        {
            continue;
        }
        equal_sign_pos = pos.wrapping_add(4).wrapping_add(name_length);
        if equal_sign_pos >= length {
            continue;
        }
        if String16::index(content, equal_sign_pos) != b'=' as u16 {
            continue;
        }
        if multiline {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"*/".as_ptr());
                closing_comment_pos = String16::find(content, t.live(), equal_sign_pos + 1);
            }
            if closing_comment_pos == String16::NOT_FOUND {
                *ret = String16::new();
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
        String16::substring(&raw mut match_, content, url_pos, closing_comment_pos.wrapping_sub(url_pos));
    } else {
        String16::substring(&raw mut match_, content, url_pos, (2147483647u32 * 2 + 1) as usize);
    }
    let _match = rt::guard(&raw mut match_);
    let new_line: usize = {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"\n".as_ptr());
        String16::find(&raw const match_, t.live(), 0)
    };
    if new_line != String16::NOT_FOUND {
        {
            rt::temp!(t, String16);
            String16::substring(t.p(), &raw const match_, 0, new_line);
            String16::assign_move(&raw mut match_, t.live());
        }
    }
    {
        rt::temp!(t, String16);
        String16::strip_white_space(t.p(), &raw const match_);
        String16::assign_move(&raw mut match_, t.live());
    }
    let mut i: usize = 0;
    while i < String16::length(&raw const match_) {
        let c = String16::index(&raw const match_, i);
        if c == b'"' as u16 || c == 39 || c == b' ' as u16 || c == 9 {
            String16::construct_from_str(ret, rt::EMPTY.as_ptr());
            return;
        }
        i += 1;
    }
    *ret = String16::new_move(&raw mut match_);
}

pub unsafe fn create_search_regex_source(ret: *mut String16, text: *const String16) {
    rt::object!(result = String16Builder::construct());
    let mut i: usize = 0;
    while i < String16::length(text) {
        let c = String16::index(text, i);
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
            String16Builder::append_i8(result, 92);
        }
        String16Builder::append_u16(result, c);
        i += 1;
    }
    String16Builder::to_string(ret, result);
}

pub unsafe fn line_endings(text: *const String16) -> UniquePtrUsizeVector {
    let mut result = UniquePtrUsizeVector::with_ptr(rt::new_at(
        rt::operator_new(size_of::<vector<usize, allocator<usize>>>()) as *mut vector<usize, allocator<usize>>,
        vector::<usize, allocator<usize>>::new(),
    ));
    let _result = rt::guard(&raw mut result);
    rt::object!(line_end_string = String16::construct_from_str(c"\n".as_ptr()));
    let mut start: usize = 0;
    while start < String16::length(text) {
        let line_end = String16::find(text, line_end_string, start);
        if line_end == String16::NOT_FOUND {
            break;
        }
        vector::<usize, allocator<usize>>::push_back_copy_usize_2(result.arrow(), line_end);
        start = line_end.wrapping_add(1);
    }
    vector::<usize, allocator<usize>>::push_back_usize(result.arrow(), String16::length(text));
    core::mem::forget(_result);
    result
}

pub unsafe fn script_regexp_matches_by_lines(
    ret: *mut VectorI32PairString16,
    regex: *const V8Regex,
    text: *const String16,
) {
    *ret = VectorI32PairString16::new();
    let _result = rt::guard(ret);
    if String16::is_empty(text) {
        core::mem::forget(_result);
        return;
    }
    rt::scoped!(UniquePtrUsizeVector, endings = line_endings(text));
    let size = vector::size(endings.arrow());
    let mut start: usize = 0;
    let mut line_number: usize = 0;
    while line_number < size {
        {
            let line_end = *vector::at_mut(endings.arrow(), line_number);
            let mut line = rt::room!(String16);
            String16::substring(&raw mut line, text, start, line_end.wrapping_sub(start));
            let _line = rt::guard(&raw mut line);
            if String16::length(&raw const line) != 0
                && String16::index(&raw const line, String16::length(&raw const line).wrapping_sub(1)) == 13
            {
                {
                    rt::temp!(t, String16);
                    String16::substring(t.p(), &raw const line, 0, String16::length(&raw const line).wrapping_sub(1));
                    String16::assign_move(&raw mut line, t.live());
                }
            }
            let mut match_length: i32 = 0;
            if V8Regex::match_(regex, &raw const line, 0, &raw mut match_length) != -1 {
                VectorI32PairString16::push_back_move_5(
                    ret,
                    &mut rt::scoped(pair::<i32, String16>::with_u1_usize_ref(line_number, &raw mut line)).0,
                );
            }
            start = line_end.wrapping_add(1);
        }
        line_number = line_number.wrapping_add(1);
    }
    core::mem::forget(_result);
}

pub unsafe fn build_object_for_search_match(
    line_number: i32,
    line_content: *const String16,
) -> unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    SearchMatchBuilder::<6>::build(SearchMatchBuilder::<2>::set_line_content(
        SearchMatchBuilder::<0>::set_line_number(&mut rt::scoped(SearchMatch::create()).0, line_number as f64),
        line_content,
    ))
}

pub unsafe fn create_search_regex(
    inspector: *mut V8InspectorImpl,
    query: *const String16,
    case_sensitive: bool,
    is_regex: bool,
) -> unique_ptr<V8Regex, default_delete<V8Regex>> {
    let mut regex_source = rt::room!(String16);
    if is_regex {
        regex_source = String16::new_copy(query);
    } else {
        create_search_regex_source(&raw mut regex_source, query);
    }
    let _regex_source = rt::guard(&raw mut regex_source);
    let p = rt::operator_new(size_of::<V8Regex>()) as *mut V8Regex;
    V8Regex::construct(p, inspector, &raw const regex_source, case_sensitive, false);
    unique_ptr::with_ptr(p)
}

pub unsafe fn search_in_text_by_lines_impl(
    ret: *mut VectorSearchMatch_2,
    inspector: *mut V8InspectorImpl,
    text: *const String16,
    query: *const String16,
    case_sensitive: bool,
    is_regex: bool,
) {
    rt::scoped!(unique_ptr<V8Regex, default_delete<V8Regex>>, regex = create_search_regex(inspector, query, case_sensitive, is_regex));
    rt::object!(VectorI32PairString16, matches = script_regexp_matches_by_lines(regex.deref(), text));
    *ret = VectorSearchMatch_2::new();
    let _result = rt::guard(ret);
    VectorSearchMatch_2::reserve(ret, VectorI32PairString16::size(matches));
    for match_ in rt::each(VectorI32PairString16::begin_mut(matches).__i, VectorI32PairString16::end_mut(matches).__i) {
        VectorSearchMatch_2::push_back_move(
            ret,
            &mut rt::scoped(build_object_for_search_match((*match_).first, &raw const (*match_).second)).0,
        );
    }
    core::mem::forget(_result);
}

pub unsafe fn find_source_url(ret: *mut String16, content: *const String16, multiline: bool) {
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"sourceURL".as_ptr());
        find_magic_comment(ret, content, t.live(), multiline);
    }
}

pub unsafe fn find_source_map_url(ret: *mut String16, content: *const String16, multiline: bool) {
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"sourceMappingURL".as_ptr());
        find_magic_comment(ret, content, t.live(), multiline);
    }
}

pub unsafe fn find_debug_id(ret: *mut String16, content: *const String16, multiline: bool) {
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"debugId".as_ptr());
        find_magic_comment(ret, content, t.live(), multiline);
    }
}
