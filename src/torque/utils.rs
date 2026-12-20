// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.cc, src/torque/utils.h

use crate::lib::__ios::fpos::streampos;
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_string_ptr};
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_string, optional_usize};
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_char_traits_i8_u8,
    op_shl_i8_char_traits_i8_allocator_i8, ostream, ostream_vtable,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_pair_string_string, vector_string};
use crate::lib::ctype::{isdigit, islower, isupper, isxdigit, tolower, toupper};
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::ios::{ios, ios_base, ios_base_seekdir, ios_vtable};
use crate::lib::istream::istream;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::streambuf::streambuf;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
    string,
};
use crate::lib::string_view::string_view;
use crate::src::base::bits::CountTrailingZeros_usize_64;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::torque::ast::Identifier;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::any_of::any_of___wrap_iter_const_i8_ptr_Lambda;
use crate::src::torque::copies::lib::__algorithm::find::{find_const_i8_ptr_ptr_string, find_const_i8_ptr_ptr_string_view};
use crate::src::torque::copies::lib::__algorithm::replace::replace___wrap_iter_i8_ptr_i8;
use crate::src::torque::copies::lib::__algorithm::transform::{transform_3741, transform_df8c};
use crate::src::torque::copies::lib::__hash_table::op_ne___hash_const_iterator_ed97_ref;
use crate::src::torque::copies::lib::__iterator::access::{
    begin_const_i8_ptr_23, begin_const_i8_ptr_7, end_const_i8_ptr_23, end_const_i8_ptr_7,
};
use crate::src::torque::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_optional_const_Type_ptr;
use crate::src::torque::copies::lib::__iterator::distance::distance___wrap_iter_const_i8_ptr;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::op_ne_ce6a;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_DefinitionLocation_ptr, __wrap_iter_Type_ptr_ptr, op_eq___wrap_iter_DefinitionLocation_ptr_ref,
    op_eq___wrap_iter_Type_ptr_ptr_ref, op_eq___wrap_iter_const_i8_ptr_ref, op_eq___wrap_iter_string_ptr_ref,
};
use crate::src::torque::copies::lib::__optional::optional::{optional_SourcePosition, optional_const_Type_ptr};
use crate::src::torque::copies::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8, ostream_TYPE_INFO};
use crate::src::torque::copies::lib::__tree::{
    __tree_const_iterator_const_Type_ptr_01d5, op_ne___tree_const_iterator_const_Type_ptr_01d5_ref,
};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, vector_Block_ptr, vector_DefinitionLocation, vector_TorqueMessage, vector_const_Type_ptr,
    vector_optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::queue::queue_Block_ptr;
use crate::src::torque::copies::lib::set::set_const_Type_ptr_TypeLess;
use crate::src::torque::copies::lib::streambuf::streambuf_TYPE_INFO;
use crate::src::torque::copies::lib::unordered_set::{
    unordered_set_2d68, unordered_set_Block_ptr, unordered_set_UnionType_hash_UnionType,
};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_CurrentScope_Scope_ptr, ContextualVariable_TorqueMessages_aba8,
    ContextualVariable_TorqueMessages_aba8_Scope, ContextualVariable_TorqueMessages_aba8_top_, ContextualVariable_e4cb,
};
use crate::src::torque::copies::src::base::iterator::Reversed_vector_string;
use crate::src::torque::declarable::{
    Callable, Declarable, Macro, QualifiedName, Scope, SpecializationRequester, op_shl_Callable_ref, op_shl_Lambda,
    op_shl_QualifiedName_ref,
};
use crate::src::torque::instructions::{DefinitionLocation, op_shl_Lambda_199, op_shl_Lambda_412};
use crate::src::torque::rust_generator::{RustGenerator_EmitBlockWithDeclarations_Lambda, WriteFunctionHead_Lambda};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::types::{
    AbstractType, AggregateType, BuiltinPointerType, ClassType, Type, UnionType, UnionType_Extend_Lambda,
    op_shl_vector_const_Type_ptr_ref,
};

impl ContextualVariable_TorqueMessages_aba8 {
    pub unsafe fn ExportedTop() -> *mut *mut ContextualVariable_TorqueMessages_aba8_Scope {
        ContextualVariable_TorqueMessages_aba8_top_.p()
    }
}

pub unsafe fn StringLiteralUnquote(ret: *mut string, s: *const string) {
    rt::large!(result, stringstream);
    stringstream::ctor(result);
    let _result = rt::guard(result);
    let mut i: usize = 1;
    while i < string::length(s).wrapping_sub(1) {
        if *string::op_index_const(s, i) == 92 {
            i = i.wrapping_add(1);
            match *string::op_index_const(s, i) as u8 {
                b'n' => {
                    op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, b'\n' as i8);
                }
                b'r' => {
                    op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, 13);
                }
                b't' => {
                    op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, 9);
                }
                b'\'' | b'"' | b'\\' => {
                    op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, *string::op_index_const(s, i));
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else {
            op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, *string::op_index_const(s, i));
        }
        i = i.wrapping_add(1);
    }
    stringstream::str__const(ret, result);
}

pub unsafe fn StringLiteralQuote(ret: *mut string, s: *const string) {
    rt::large!(result, stringstream);
    stringstream::ctor(result);
    let _result = rt::guard(result);
    op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, b'"' as i8);
    let mut i: usize = 0;
    while i < string::length(s) {
        match *string::op_index_const(s, i) as u8 {
            b'\n' => {
                op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c"\\n".as_ptr());
            }
            b'\r' => {
                op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c"\\r".as_ptr());
            }
            b'\t' => {
                op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c"\\t".as_ptr());
            }
            b'"' | b'\\' => {
                op_shl_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c"\\".as_ptr()),
                    *string::op_index_const(s, i),
                );
            }
            _ => {
                op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, *string::op_index_const(s, i));
            }
        }
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8((result as *mut u8).add(16) as *mut ostream, b'"' as i8);
    stringstream::str__const(ret, result);
}

pub static kFileUriPrefix: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"file://"));

pub const kFileUriPrefixLength: i32 = (size_of::<[i8; 8]>() - 1) as i32;

pub unsafe fn HexCharToInt(c: u8) -> i32 {
    if isdigit(c as i32) != 0 {
        return (c as i32).wrapping_sub(b'0' as i32);
    }
    if isupper(c as i32) != 0 {
        return (c as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
    }
    (c as i32).wrapping_sub(b'a' as i32).wrapping_add(10)
}

pub unsafe fn FileUriDecode(ret: *mut optional_string, uri: string_view) {
    // Abort decoding of URIs that don't start with "file://".
    if uri.__Cr_rfind_i8_ptr_usize_const_d608f(kFileUriPrefix.p() as *const i8, usize::MAX) != 0 {
        *ret = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
        return;
    }
    let path: string_view = uri.__Cr_substr_usize_usize_const_e5c3a(kFileUriPrefixLength as usize, usize::MAX);
    rt::large!(decoded, ostringstream);
    ostringstream::ctor(decoded);
    let _decoded = rt::guard(decoded);
    let mut iter: __wrap_iter_const_i8_ptr = path.__Cr_begin_const_e9c8b();
    let end: __wrap_iter_const_i8_ptr = path.__Cr_end_const_d8221();
    while !op_eq___wrap_iter_const_i8_ptr_ref(iter, end) {
        'next: {
            let c = *iter.__Cr_op_deref_const_9b876();
            // Normal characters are appended.
            if c as u8 != b'%' {
                op_shl_char_traits_i8(decoded as *mut ostream, c);
                break 'next;
            }
            // If '%' is not followed by at least two hex digits, we abort.
            if distance___wrap_iter_const_i8_ptr(iter, end) <= 2 {
                *ret = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
                return;
            }
            let first =
                *(*__wrap_iter_const_i8_ptr::__Cr_op_inc_481e1(&raw mut iter)).__Cr_op_deref_const_9b876() as u8;
            let second =
                *(*__wrap_iter_const_i8_ptr::__Cr_op_inc_481e1(&raw mut iter)).__Cr_op_deref_const_9b876() as u8;
            if isxdigit(first as i32) == 0 || isxdigit(second as i32) == 0 {
                *ret = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
                return;
            }
            // An escaped hex value needs converting.
            let value = HexCharToInt(first).wrapping_mul(16).wrapping_add(HexCharToInt(second)) as u8;
            op_shl_char_traits_i8_u8(decoded as *mut ostream, value);
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_481e1(&raw mut iter);
    }
    {
        rt::temp!(t_1, string);
        optional_string::__Cr_ctor_string_0_string_ref_389_3ce25(ret, {
            ostringstream::str__const(t_1.p(), decoded);
            t_1.live()
        });
    }
}

impl MessageBuilder {
    pub unsafe fn ctor(this: *mut Self, message: *const string, kind: TorqueMessage_Kind) {
        TorqueMessage::ctor(&raw mut (*this).message_);
        (*this).extra_messages_ = vector_TorqueMessage::new();
        let mut position = optional_SourcePosition::new();
        if ContextualVariable_e4cb::HasScope() {
            optional_SourcePosition::op_assign_SourcePosition_ref_0(&raw mut position, ContextualVariable_e4cb::Get());
        }
        {
            rt::temp!(t_1, TorqueMessage);
            TorqueMessage::torque_op_assign_TorqueMessage_ref_f0bb5(&raw mut (*this).message_, {
                let v_2 = t_1.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).message, message);
                (*v_2).position = position;
                (*v_2).kind = kind;
                t_1.live()
            })
        };
        if ContextualVariable_CurrentScope_Scope_ptr::HasScope() {
            // Traverse the parent scopes to find one that was created to represent a
            // specialization of something generic. If we find one, then log it and
            // continue walking the scope tree of the code that requested that
            // specialization. This allows us to collect the stack of locations that
            // caused a specialization.
            let mut scope = *ContextualVariable_CurrentScope_Scope_ptr::Get();
            while !scope.is_null() {
                let mut requester = rt::room!(SpecializationRequester);
                SpecializationRequester::ctor(&raw mut requester, Scope::GetSpecializationRequester(scope));
                let _requester = rt::guard(&raw mut requester);
                if !SpecializationRequester::IsNone(&raw const requester) {
                    {
                        rt::temp!(t_5, string);
                        rt::temp!(t_3, TorqueMessage);
                        vector_TorqueMessage::__Cr_push_back_TorqueMessage_ref_ff891(
                            &raw mut (*this).extra_messages_,
                            {
                                {
                                    let v_4 = t_3.p();
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        &raw mut (*v_4).message,
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(
                                                t_5.p(),
                                                c"Note: in specialization ".as_ptr(),
                                                &raw const requester.name,
                                            );
                                            t_5.live()
                                        },
                                        c" requested here".as_ptr(),
                                    );
                                    (*v_4).position = optional_SourcePosition::__Cr_new_SourcePosition_ref_0_SourcePosition_ref_389_14fd3(&raw mut requester.position);
                                    (*v_4).kind = kind;
                                }
                                t_3.live()
                            },
                        );
                    }
                    scope = requester.scope;
                } else {
                    scope = Declarable::ParentScope(scope as *const Declarable);
                }
            }
        }
    }

    pub unsafe fn Report(this: *const Self) {
        vector_TorqueMessage::__Cr_push_back_TorqueMessage_ref_4f2ed(
            ContextualVariable_TorqueMessages_aba8::Get(),
            &raw const (*this).message_,
        );
        for message in rt::each(
            vector_TorqueMessage::begin_const(&raw const (*this).extra_messages_).__i_,
            vector_TorqueMessage::end_const(&raw const (*this).extra_messages_).__i_,
        ) {
            vector_TorqueMessage::__Cr_push_back_TorqueMessage_ref_4f2ed(
                ContextualVariable_TorqueMessages_aba8::Get(),
                message,
            );
        }
    }

    pub unsafe fn Throw(this: *const Self) {
        let thrown_1 = rt::exception::<TorqueAbortCompilation>();
        rt::throw_plain(thrown_1, &[rt::Kind(c"N2v88internal6torque22TorqueAbortCompilationE", 0)]);
        return rt::nothing();
    }
}

pub unsafe fn ContainsUnderscore(s: string_view) -> bool {
    if s.__Cr_empty_const_babf4() {
        return false;
    }
    s.__Cr_find_i8_ptr_usize_const_b9ed5(c"_".as_ptr(), 0) != usize::MAX
}

pub unsafe fn ContainsUpperCase(s: *const string) -> bool {
    if string::empty(s) {
        return false;
    }
    any_of___wrap_iter_const_i8_ptr_Lambda(
        string::begin_const(s),
        string::end_const(s),
        ContainsUpperCase_Lambda { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsUpperCase_Lambda {
    pub _empty: u8,
}

impl ContainsUpperCase_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> i32 { isupper(c as i32) }
}

// Torque has some namespace constants that are used like language level
// keywords, e.g.: 'True', 'Undefined', etc.
// These do not need to follow the default naming convention for constants.
pub unsafe fn IsKeywordLikeName(s: string_view) -> bool {
    find_const_i8_ptr_ptr_string_view(
        begin_const_i8_ptr_7(IsKeywordLikeName_keyword_like_constants.p()),
        end_const_i8_ptr_7(IsKeywordLikeName_keyword_like_constants.p()),
        &raw const s,
    ) != end_const_i8_ptr_7(IsKeywordLikeName_keyword_like_constants.p())
}

pub static IsKeywordLikeName_keyword_like_constants: rt::Const<[*const i8; 7]> = rt::Const::new([
    c"True".as_ptr(),
    c"False".as_ptr(),
    c"TheHole".as_ptr(),
    c"TdzHole".as_ptr(),
    c"PromiseHole".as_ptr(),
    c"Null".as_ptr(),
    c"Undefined".as_ptr(),
]);

// Untagged/MachineTypes like 'int32', 'intptr' etc. follow a 'all-lowercase'
// naming convention and are those exempt from the normal type convention.
pub unsafe fn IsMachineType(s: *const string) -> bool {
    find_const_i8_ptr_ptr_string(
        begin_const_i8_ptr_23(IsMachineType_machine_types.p()),
        end_const_i8_ptr_23(IsMachineType_machine_types.p()),
        s,
    ) != end_const_i8_ptr_23(IsMachineType_machine_types.p())
}

pub static IsMachineType_machine_types: rt::Const<[*const i8; 23]> = rt::Const::new([
    c"void".as_ptr(),
    c"never".as_ptr(),
    c"int8".as_ptr(),
    c"uint8".as_ptr(),
    c"int16".as_ptr(),
    c"uint16".as_ptr(),
    c"int31".as_ptr(),
    c"uint31".as_ptr(),
    c"int32".as_ptr(),
    c"uint32".as_ptr(),
    c"int64".as_ptr(),
    c"uint64".as_ptr(),
    c"intptr".as_ptr(),
    c"uintptr".as_ptr(),
    c"float16_raw_bits".as_ptr(),
    c"float32".as_ptr(),
    c"float64".as_ptr(),
    c"float64_or_undefined_or_hole".as_ptr(),
    c"bool".as_ptr(),
    c"string".as_ptr(),
    c"bint".as_ptr(),
    c"char8".as_ptr(),
    c"char16".as_ptr(),
]);

pub unsafe fn IsLowerCamelCase(s: string_view) -> bool {
    if s.__Cr_empty_const_babf4() {
        return false;
    }
    let mut start: usize = 0;
    if *s.__Cr_op_index_usize_const_7efc0(0) as u8 == b'_' {
        start = 1;
    }
    islower(*s.__Cr_op_index_usize_const_7efc0(start) as i32) != 0
        && !ContainsUnderscore(s.__Cr_substr_usize_usize_const_e5c3a(start, usize::MAX))
}

pub unsafe fn IsUpperCamelCase(s: string_view) -> bool {
    if s.__Cr_empty_const_babf4() {
        return false;
    }
    let mut start: usize = 0;
    if *s.__Cr_op_index_usize_const_7efc0(0) as u8 == b'_' {
        start = 1;
    }
    isupper(*s.__Cr_op_index_usize_const_7efc0(start) as i32) != 0
}

pub unsafe fn IsSnakeCase(s: *const string) -> bool {
    if string::empty(s) {
        return false;
    }
    !ContainsUpperCase(s)
}

pub unsafe fn IsValidNamespaceConstName(s: string_view) -> bool {
    if s.__Cr_empty_const_babf4() {
        return false;
    }
    if IsKeywordLikeName(s) {
        return true;
    }
    *s.__Cr_op_index_usize_const_7efc0(0) as u8 == b'k'
        && IsUpperCamelCase(s.__Cr_substr_usize_usize_const_e5c3a(1, usize::MAX))
}

pub unsafe fn IsValidTypeName(s: *const string) -> bool {
    if string::empty(s) {
        return false;
    }
    if IsMachineType(s) {
        return true;
    }
    IsUpperCamelCase(string::to_string_view(s))
}

pub unsafe fn CapifyStringWithUnderscores(ret: *mut string, camellified_string: *const string) {
    // Special case: JSAbc yields JS_ABC, not JSABC, for any Abc.
    let js_position = string::find_i8_ptr_usize_const(camellified_string, c"JS".as_ptr(), 0);
    string::ctor(ret);
    let _result = rt::guard(ret);
    let mut previousWasLowerOrDigit: bool = false;
    let mut index: usize = 0;
    while index < string::size(camellified_string) {
        'next: {
            let current = *string::op_index_const(camellified_string, index);
            if (previousWasLowerOrDigit && isupper(current as i32) != 0)
                || (js_position != usize::MAX && index == js_position.wrapping_add(2))
            {
                string::op_add_assign(ret, b'_' as i8);
            }
            if current as u8 == b'.' || current as u8 == b'-' {
                string::op_add_assign(ret, b'_' as i8);
                previousWasLowerOrDigit = false;
                break 'next;
            }
            string::op_add_assign(ret, toupper(current as i32) as i8);
            previousWasLowerOrDigit = islower(current as i32) != 0 || isdigit(current as i32) != 0;
        }
        index = index.wrapping_add(1);
    }
    _result.forget();
}

pub unsafe fn CamelifyString(ret: *mut string, underscore_string: *const string) {
    string::ctor(ret);
    let _result = rt::guard(ret);
    let mut word_beginning: bool = true;
    for mut current in
        rt::values(string::begin_const(underscore_string).__i_, string::end_const(underscore_string).__i_)
    {
        if current as u8 == b'_' || current as u8 == b'-' {
            word_beginning = true;
            continue;
        }
        if word_beginning {
            current = toupper(current as i32) as i8;
        }
        string::op_add_assign(ret, current);
        word_beginning = false;
    }
    _result.forget();
}

pub unsafe fn SnakeifyString(ret: *mut string, camel_string: *const string) {
    string::ctor(ret);
    let _result = rt::guard(ret);
    let mut previousWasLower: bool = false;
    for current in rt::values(string::begin_const(camel_string).__i_, string::end_const(camel_string).__i_) {
        if previousWasLower && isupper(current as i32) != 0 {
            string::op_add_assign(ret, b'_' as i8);
        }
        string::op_add_assign(ret, tolower(current as i32) as i8);
        previousWasLower = islower(current as i32) != 0;
    }
    _result.forget();
}

pub unsafe fn DashifyString(ret: *mut string, underscore_string: *const string) {
    string::__Cr_ctor_string_ref_366d5(ret, underscore_string);
    let _result = rt::guard(ret);
    replace___wrap_iter_i8_ptr_i8(string::begin(ret), string::end(ret), &(b'_' as i8), &(b'-' as i8));
    _result.forget();
}

pub unsafe fn UnderlinifyPath(ret: *mut string, path: *mut string) {
    replace___wrap_iter_i8_ptr_i8(string::begin(path), string::end(path), &(b'-' as i8), &(b'_' as i8));
    replace___wrap_iter_i8_ptr_i8(string::begin(path), string::end(path), &(b'/' as i8), &(b'_' as i8));
    replace___wrap_iter_i8_ptr_i8(string::begin(path), string::end(path), &92, &(b'_' as i8));
    replace___wrap_iter_i8_ptr_i8(string::begin(path), string::end(path), &(b'.' as i8), &(b'_' as i8));
    transform_df8c(string::begin(path), string::end(path), string::begin(path), Some(toupper));
    string::__Cr_ctor_string_ref_c350e(ret, path);
}

pub unsafe fn StartsWithSingleUnderscore(str_: *const string) -> bool {
    string::length(str_) >= 2
        && *string::op_index_const(str_, 0) as u8 == b'_'
        && *string::op_index_const(str_, 1) as u8 != b'_'
}

pub unsafe fn ReplaceFileContentsIfDifferent(file_path: *const string, contents: *const string) {
    rt::large!(old_contents_stream, ifstream);
    ifstream::ctor(old_contents_stream, string::c_str(file_path), ios_base::in_);
    let _old_contents_stream = rt::guard(old_contents_stream);
    let mut old_contents = rt::room!(string);
    string::ctor(&raw mut old_contents);
    let _old_contents = rt::guard(&raw mut old_contents);
    let mut file_exists: bool = false;
    if ios::good(rt::virtual_base_const::<ifstream, ios>(old_contents_stream, -3)) {
        file_exists = true;
        let eos = istreambuf_iterator_i8::__Cr_new_c0876();
        {
            rt::temp!(t_1, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut old_contents, {
                string::ctor_istreambuf_iterator_i8_0(
                    t_1.p(),
                    istreambuf_iterator_i8::__Cr_new_istream_ref_b0d17(old_contents_stream as *mut istream),
                    eos,
                    rt::zeroed!(allocator_i8),
                );
                t_1.live()
            })
        };
        ifstream::close(old_contents_stream);
    }
    if !file_exists || !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const old_contents, contents) {
        rt::large!(new_contents_stream, ofstream);
        ofstream::ctor(new_contents_stream);
        let _new_contents_stream = rt::guard(new_contents_stream);
        ofstream::open(new_contents_stream, string::c_str(file_path), ios_base::out);
        op_shl_i8_char_traits_i8_allocator_i8(new_contents_stream as *mut ostream, contents);
        ofstream::close(new_contents_stream);
    }
}

impl IfDefScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, d: *mut string) {
        (*this).os_ = os;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).d_, d);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#ifdef ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#endif  // ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
        string::dtor(&raw mut (*this).d_);
    }
}

impl NamespaceScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, namespaces: initializer_list_string) {
        (*this).os_ = os;
        vector_string::__Cr_ctor_initializer_list_string_bb016(&raw mut (*this).d_, namespaces);
        for s in rt::each(
            vector_string::__Cr_begin_723fd(&raw mut (*this).d_).__i_,
            vector_string::__Cr_end_98c2f(&raw mut (*this).d_).__i_,
        ) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"namespace ".as_ptr()),
                    s,
                ),
                c" {\n".as_ptr(),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        let range_1 = Reversed_vector_string(&raw mut (*this).d_);
        let mut begin_1: reverse_iterator___wrap_iter_string_ptr = range_1.begin();
        let end_1: reverse_iterator___wrap_iter_string_ptr = range_1.end();
        while op_ne_ce6a(begin_1, end_1) {
            let ns: *const string = begin_1.__Cr_op_deref_const_c21f4();
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"}  // namespace ".as_ptr()),
                    ns,
                ),
                c"\n".as_ptr(),
            );
            reverse_iterator___wrap_iter_string_ptr::op_inc(&raw mut begin_1);
        }
        vector_string::__Cr_dtor_81355(&raw mut (*this).d_);
    }
}

impl IncludeGuardScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, file_name: *mut string) {
        (*this).os_ = os;
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut (*this).d_,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"V8_GEN_TORQUE_GENERATED_".as_ptr(), {
                        CapifyStringWithUnderscores(t_2.p(), file_name);
                        t_2.live()
                    });
                    t_1.live()
                },
                c"_".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#ifndef ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#define ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n\n".as_ptr(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#endif  // ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
        string::dtor(&raw mut (*this).d_);
    }
}

impl IncludeObjectMacrosScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream) {
        (*this).os_ = os;
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n// Has to be the last include (doesn't have include guards):\n#include \"src/objects/object-macros.h\"\n".as_ptr());
    }

    pub unsafe fn dtor(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n#include \"src/objects/object-macros-undef.h\"\n".as_ptr());
    }
}

impl ResidueClass {
    pub unsafe fn AlignmentLog2(this: *const Self) -> usize {
        if (*this).value_ == 0 {
            return (*this).modulus_log_2_;
        }
        CountTrailingZeros_usize_64((*this).value_) as usize
    }
}

pub unsafe fn op_shl_ResidueClass_ref(os: *mut ostream, a: *const ResidueClass) -> *mut ostream {
    if ResidueClass::SingleValue(a).base.base.base.base.base.__Cr_has_value_const_ae4cb() {
        return ostream::op_shl_usize(os, *optional_usize::__Cr_op_deref_7f3d7(&mut ResidueClass::SingleValue(a)));
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), (*a).value_),
                c" mod 2^".as_ptr(),
            ),
            (*a).modulus_log_2_,
        ),
        c"]".as_ptr(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMessage {
    pub message: string,
    pub position: optional_SourcePosition,
    pub kind: TorqueMessage_Kind,
}

impl rt::Destroy for TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMessage) { TorqueMessage::dtor(this) }
}

impl TorqueMessage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).message);
        (*this).position = optional_SourcePosition::new();
    }

    #[inline]
    pub unsafe fn torque_ctor_TorqueMessage_ref_1fdcd(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
    }

    #[inline]
    pub unsafe fn torque_ctor_TorqueMessage_ref_49033(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, &raw mut (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
    }

    #[inline]
    pub unsafe fn torque_op_assign_TorqueMessage_ref_60102(this: *mut Self, p1: *const Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_TorqueMessage_ref_f0bb5(this: *mut Self, p1: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).message, &raw mut (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).message); }
}

pub type TorqueMessage_Kind = i32;
pub mod torque_message_kind {
    pub const kError: i32 = 0;
    pub const kLint: i32 = 1;
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_8d8af(ret: *mut string, args: *const [i8; 107]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_304c1(ret: *mut string, args: *const [i8; 109]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0eb9(
    ret: *mut string,
    args: *const [i8; 10],
    args_2: *const string,
    args_3: *const [i8; 11],
    args_4: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e513(
    ret: *mut string,
    args: *const [i8; 10],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3ccf(
    ret: *mut string,
    args: *const [i8; 10],
    args_2: *mut usize,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 8],
    args_6: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_783ab(
    ret: *mut string,
    args: *const [i8; 111],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_52e14(ret: *mut string, args: *const [i8; 112]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_95706(
    ret: *mut string,
    args: *const [i8; 115],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_9deb8(
    ret: *mut string,
    args: *const [i8; 116],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3634(
    ret: *mut string,
    args: *const [i8; 11],
    args_2: *const string,
    args_3: *const [i8; 2],
    args_4: *mut string,
    args_5: *const [i8; 3],
    args_6: *mut usize,
    args_7: *const [i8; 12],
    args_8: *mut usize,
    args_9: *const [i8; 10],
    args_10: *const i32,
    args_11: *const [i8; 5],
    args_12: *const i32,
    args_13: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 13] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_8)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_9 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_i32((stream as *mut u8).add(16) as *mut ostream, *args_10)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_11 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_i32((stream as *mut u8).add(16) as *mut ostream, *args_12)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_13 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9d65(
    ret: *mut string,
    args: *const [i8; 11],
    args_2: *mut isize,
    args_3: *const [i8; 17],
    args_4: *const Type,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_isize((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_cd54d(ret: *mut string, args: *const [i8; 120]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_99caf(ret: *mut string, args: *const [i8; 122]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_c084(
    ret: *mut string,
    args: *const [i8; 12],
    args_2: *const string,
    args_3: *const [i8; 44],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e45a(
    ret: *mut string,
    args: *const [i8; 12],
    args_2: *mut string,
    args_3: *mut *const i8,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_3)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_15b87(
    ret: *mut string,
    args: *const [i8; 131],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_255d2(ret: *mut string, args: *const [i8; 131]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_70af5(ret: *mut string, args: *const [i8; 133]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4ad1(
    ret: *mut string,
    args: *const [i8; 13],
    args_2: *mut *const i8,
    args_3: *const [i8; 8],
    args_4: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_daca(
    ret: *mut string,
    args: *const [i8; 13],
    args_2: *mut *const i8,
    args_3: *const [i8; 8],
    args_4: *const QualifiedName,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_QualifiedName_ref((stream as *mut u8).add(16) as *mut ostream, args_4)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4c9b(
    ret: *mut string,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *const *const i8,
    args_5: *const [i8; 2],
    args_6: *mut usize,
    args_7: *const [i8; 22],
    args_8: *const usize,
    args_9: *const [i8; 58],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_8)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_9 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_8e85(
    ret: *mut string,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_218c(
    ret: *mut string,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_8912(
    ret: *mut string,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 28],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_868a(
    ret: *mut string,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 40],
    args_4: *const i32,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_i32((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_bfe1(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *const string,
    args_5: *const [i8; 21],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_f021(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *const string,
    args_5: *const [i8; 22],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_a942(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 48],
    args_6: *mut string,
    args_7: *const [i8; 21],
    args_8: *mut string,
    args_9: *const string,
    args_10: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_9,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_10 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4947(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 26],
    args_8: *const string,
    args_9: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_9 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_8707(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_a666(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 25],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b253(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_63e6(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_59d8(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3da2(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 23],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0bd4(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 25],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_534d(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 25],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_5407(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 26],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_6cdd(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 27],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_aa6a(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 28],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_75c8(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 29],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b06c(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 2],
    args_4: *const string,
    args_5: *const [i8; 27],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_59c5(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 30],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_f2c5(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 32],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b918(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 33],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_6223(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 36],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0187(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 33],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_a7a4(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_1b76(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 21],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_7604(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 40],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_7445(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 46],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_6396(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 4],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_a471(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 52],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_303a(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 53],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4ec4(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 18],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_bb52(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_eb9e(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 32],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ef73(
    ret: *mut string,
    args: *const [i8; 14],
    args_2: *const QualifiedName,
    args_3: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_QualifiedName_ref((stream as *mut u8).add(16) as *mut ostream, args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_14130(ret: *mut string, args: *const [i8; 153]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_6666(
    ret: *mut string,
    args: *const [i8; 15],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_7d08(
    ret: *mut string,
    args: *const [i8; 15],
    args_2: *const Type,
    args_3: *const [i8; 12],
    args_4: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_617a(
    ret: *mut string,
    args: *const [i8; 15],
    args_2: *mut string,
    args_3: *const [i8; 27],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_99e5(
    ret: *mut string,
    args: *const [i8; 16],
    args_2: *const Type,
    args_3: *const [i8; 13],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_964b(
    ret: *mut string,
    args: *const [i8; 16],
    args_2: *const Type,
    args_3: *const [i8; 25],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_71ce(
    ret: *mut string,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *mut string,
    args_5: *const [i8; 27],
    args_6: *mut string,
    args_7: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_bfb7(
    ret: *mut string,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 15],
    args_4: *mut string,
    args_5: *const [i8; 7],
    args_6: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e3ac(
    ret: *mut string,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *mut usize,
    args_5: *const [i8; 16],
    args_6: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_698a(
    ret: *mut string,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 21],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_c367(
    ret: *mut string,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 62],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_f2be3(
    ret: *mut string,
    args: *const [i8; 17],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_da60(
    ret: *mut string,
    args: *const [i8; 17],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 22],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::ast::op_shl((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_595dc(ret: *mut string, args: *const [i8; 17]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_b4df6(ret: *mut string, args: *const [i8; 182]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_16e5(
    ret: *mut string,
    args: *const [i8; 18],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const i8,
    args_5: *mut *mut Scope,
    args_6: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(ostream::op_shl_void_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                *args_5 as *const rt::c_void,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b0d8(
    ret: *mut string,
    args: *const [i8; 18],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_d52a9(
    ret: *mut string,
    args: *const [i8; 19],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_af972(ret: *mut string, args: *const [i8; 20]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_50c2(
    ret: *mut string,
    args: *const [i8; 21],
    args_2: *const Type,
    args_3: *const [i8; 22],
    args_4: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_d539(
    ret: *mut string,
    args: *const [i8; 21],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 49],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::ast::op_shl((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_a4b84(ret: *mut string, args: *const [i8; 21]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e988(
    ret: *mut string,
    args: *const [i8; 22],
    args_2: *mut *const i8,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 43],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_6a58(
    ret: *mut string,
    args: *const [i8; 22],
    args_2: *const string,
    args_3: *const [i8; 15],
    args_4: *mut string,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_7aed(
    ret: *mut string,
    args: *const [i8; 22],
    args_2: *const string,
    args_3: *const [i8; 29],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_245ff(
    ret: *mut string,
    args: *const [i8; 22],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0f5c(
    ret: *mut string,
    args: *const [i8; 22],
    args_2: *mut usize,
    args_3: *const [i8; 18],
    args_4: *mut usize,
    args_5: *const [i8; 12],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_4457f(
    ret: *mut string,
    args: *const [i8; 23],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_70b06(ret: *mut string, args: *const [i8; 23]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4ff5(
    ret: *mut string,
    args: *const [i8; 24],
    args_2: *mut *const i8,
    args_3: *const [i8; 2],
    args_4: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b60a(
    ret: *mut string,
    args: *const [i8; 24],
    args_2: *mut *const i8,
    args_3: *const [i8; 2],
    args_4: *const QualifiedName,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_QualifiedName_ref((stream as *mut u8).add(16) as *mut ostream, args_4)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_7bf4(
    ret: *mut string,
    args: *const [i8; 24],
    args_2: *const string,
    args_3: *const [i8; 36],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4d8e(
    ret: *mut string,
    args: *const [i8; 24],
    args_2: *const string,
    args_3: *const [i8; 58],
    args_4: *mut SourcePosition,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::source_positions::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                *args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_ab9d0(
    ret: *mut string,
    args: *const [i8; 24],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_c628a(
    ret: *mut string,
    args: *const [i8; 24],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_c582f(ret: *mut string, args: *const [i8; 24]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Macro_ref(ret: *mut string, args: *const [i8; 25], args_2: *const Macro) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(op_shl_Callable_ref(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const Callable
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_167c(
    ret: *mut string,
    args: *const [i8; 25],
    args_2: *mut string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 11],
    args_6: *const string,
    args_7: *const [i8; 27],
    args_8: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b760(
    ret: *mut string,
    args: *const [i8; 25],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 28],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::ast::op_shl((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_955c(
    ret: *mut string,
    args: *const [i8; 26],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 27],
    args_6: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_4a5a3(
    ret: *mut string,
    args: *const [i8; 26],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_1660(
    ret: *mut string,
    args: *const [i8; 26],
    args_2: *mut string,
    args_3: *const [i8; 45],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_2133(
    ret: *mut string,
    args: *const [i8; 27],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 15],
    args_6: *mut SourcePosition,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(op_shl_vector_const_Type_ptr_ref(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::source_positions::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                *args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4e02(
    ret: *mut string,
    args: *const [i8; 27],
    args_2: *const string,
    args_3: *const [i8; 36],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_8324c(ret: *mut string, args: *const [i8; 27]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_e4ac0(
    ret: *mut string,
    args: *const [i8; 28],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_6e7f5(
    ret: *mut string,
    args: *const [i8; 28],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_02232(ret: *mut string, args: *const [i8; 28]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_8e4d8(
    ret: *mut string,
    args: *const [i8; 29],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_d461e(ret: *mut string, args: *const [i8; 29]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_9f7cd(
    ret: *mut string,
    args: *const [i8; 2],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4f76(
    ret: *mut string,
    args: *const [i8; 2],
    args_2: *mut string,
    args_3: *const [i8; 34],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_f1b80(
    ret: *mut string,
    args: *const [i8; 30],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_3effb(ret: *mut string, args: *const [i8; 30]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_438cb(
    ret: *mut string,
    args: *const [i8; 31],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_9d619(ret: *mut string, args: *const [i8; 31]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3575(
    ret: *mut string,
    args: *const [i8; 32],
    args_2: *const string,
    args_3: *const [i8; 94],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_d8a7(
    ret: *mut string,
    args: *const [i8; 32],
    args_2: *const Type,
    args_3: *const [i8; 12],
    args_4: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_2413(
    ret: *mut string,
    args: *const [i8; 32],
    args_2: *mut i32,
    args_3: *const [i8; 5],
    args_4: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_i32((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_bf6d3(ret: *mut string, args: *const [i8; 32]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_4eaef(
    ret: *mut string,
    args: *const [i8; 33],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_f49d8(ret: *mut string, args: *const [i8; 33]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0837(
    ret: *mut string,
    args: *const [i8; 34],
    args_2: *const string,
    args_3: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_e375a(
    ret: *mut string,
    args: *const [i8; 35],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_c3e65(ret: *mut string, args: *const [i8; 35]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4f26(
    ret: *mut string,
    args: *const [i8; 36],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(op_shl_vector_const_Type_ptr_ref(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b82e(
    ret: *mut string,
    args: *const [i8; 36],
    args_2: *const Type,
    args_3: *const [i8; 29],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_f3a98(ret: *mut string, args: *const [i8; 36]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_23ff4(
    ret: *mut string,
    args: *const [i8; 37],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4a36(
    ret: *mut string,
    args: *const [i8; 37],
    args_2: *mut AggregateType,
    args_3: *const [i8; 20],
    args_4: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const Type
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_63700(ret: *mut string, args: *const [i8; 37]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_051f1(
    ret: *mut string,
    args: *const [i8; 38],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_95ad2(
    ret: *mut string,
    args: *const [i8; 38],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_40_aa048(
    ret: *mut string,
    args: *const [i8; 38],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_b1a8b(ret: *mut string, args: *const [i8; 38]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_744f(
    ret: *mut string,
    args: *const [i8; 39],
    args_2: *const BuiltinPointerType,
    args_3: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const Type
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_752a0(ret: *mut string, args: *const [i8; 39]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_1d9d6(ret: *mut string, args: *const [i8; 40]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_4d6aa(
    ret: *mut string,
    args: *const [i8; 41],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_d52df(ret: *mut string, args: *const [i8; 41]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_46e1(
    ret: *mut string,
    args: *const [i8; 42],
    args_2: *const string,
    args_3: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_aea4(
    ret: *mut string,
    args: *const [i8; 42],
    args_2: *mut string,
    args_3: *const [i8; 33],
    args_4: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_8c043(
    ret: *mut string,
    args: *const [i8; 42],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_bf5d7(ret: *mut string, args: *const [i8; 42]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_2d44(
    ret: *mut string,
    args: *const [i8; 43],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_51731(
    ret: *mut string,
    args: *const [i8; 43],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_8289(
    ret: *mut string,
    args: *const [i8; 43],
    args_2: *const Type,
    args_3: *const [i8; 9],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9709(
    ret: *mut string,
    args: *const [i8; 43],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 18],
    args_4: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::ast::op_shl((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_ee2c7(ret: *mut string, args: *const [i8; 43]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e274(
    ret: *mut string,
    args: *const [i8; 44],
    args_2: *mut string,
    args_3: *const [i8; 22],
    args_4: *mut string,
    args_5: *const [i8; 3],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_40_2cc48(
    ret: *mut string,
    args: *const [i8; 44],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_90f49(ret: *mut string, args: *const [i8; 44]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3855(
    ret: *mut string,
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_b9e51(
    ret: *mut string,
    args: *const [i8; 45],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_834b0(ret: *mut string, args: *const [i8; 45]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Identifier_ptr_ref(
    ret: *mut string,
    args: *const [i8; 46],
    args_2: *mut *mut Identifier,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::ast::op_shl((stream as *mut u8).add(16) as *mut ostream, *args_2)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_ec69b(ret: *mut string, args: *const [i8; 46]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_88b78(ret: *mut string, args: *const [i8; 47]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_b7566(
    ret: *mut string,
    args: *const [i8; 48],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_0da32(
    ret: *mut string,
    args: *const [i8; 48],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_e68b2(ret: *mut string, args: *const [i8; 48]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_AbstractType_ref(
    ret: *mut string,
    args: *const [i8; 49],
    args_2: *const AbstractType,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const Type
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_0cfc1(ret: *mut string, args: *const [i8; 49]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_a3de3(
    ret: *mut string,
    args: *const [i8; 50],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_aa538(ret: *mut string, args: *const [i8; 50]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_612ea(ret: *mut string, args: *const [i8; 51]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_4bc60(ret: *mut string, args: *const [i8; 52]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_2e57c(ret: *mut string, args: *const [i8; 53]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_9eaf9(ret: *mut string, args: *const [i8; 54]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4b1a(
    ret: *mut string,
    args: *const [i8; 55],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 32],
    args_6: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_86aad(ret: *mut string, args: *const [i8; 55]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0861(
    ret: *mut string,
    args: *const [i8; 56],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 32],
    args_6: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_be1b0(ret: *mut string, args: *const [i8; 56]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_7a571(ret: *mut string, args: *const [i8; 57]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_0cca3(ret: *mut string, args: *const [i8; 58]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_173e(
    ret: *mut string,
    args: *const [i8; 59],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 11],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::ast::op_shl((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_71dcf(ret: *mut string, args: *const [i8; 59]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b716(
    ret: *mut string,
    args: *const [i8; 60],
    args_2: *mut usize,
    args_3: *const [i8; 8],
    args_4: *mut usize,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_2)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_13ad4(ret: *mut string, args: *const [i8; 60]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_f1244(ret: *mut string, args: *const [i8; 61]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_4715b(ret: *mut string, args: *const [i8; 62]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_fbdf0(
    ret: *mut string,
    args: *const [i8; 63],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_5b724(ret: *mut string, args: *const [i8; 63]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_64fd(
    ret: *mut string,
    args: *const [i8; 64],
    args_2: *const string,
    args_3: *const [i8; 15],
    args_4: *mut ListPrintAdaptor_vector_const_Type_ptr_Lambda,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_e0d1a(
    ret: *mut string,
    args: *const [i8; 64],
    args_2: *mut string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_ffee9(ret: *mut string, args: *const [i8; 64]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_e702c(ret: *mut string, args: *const [i8; 65]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_usize(ret: *mut string, args: *const [i8; 66], args_2: *mut usize) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_2)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_681a3(ret: *mut string, args: *const [i8; 66]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_5f058(ret: *mut string, args: *const [i8; 67]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_usize_ref_i8_array_ref_usize_ref_40_276a4(
    ret: *mut string,
    args: *const [i8; 69],
    args_2: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_2)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_2c9e9(ret: *mut string, args: *const [i8; 69]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_17da(
    ret: *mut string,
    args: *const [i8; 6],
    args_2: *const Type,
    args_3: *const [i8; 22],
    args_4: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_fefd(
    ret: *mut string,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut string,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9ddb(
    ret: *mut string,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 54],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_f8d7(
    ret: *mut string,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 6],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4d90(
    ret: *mut string,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 19],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut usize,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ab9a(
    ret: *mut string,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 60],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_04df4(
    ret: *mut string,
    args: *const [i8; 70],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_e061b(ret: *mut string, args: *const [i8; 70]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b7f9(
    ret: *mut string,
    args: *const [i8; 72],
    args_2: *const Type,
    args_3: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_d375a(
    ret: *mut string,
    args: *const [i8; 72],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_a8658(ret: *mut string, args: *const [i8; 72]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_d8add(ret: *mut string, args: *const [i8; 73]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_95a7b(
    ret: *mut string,
    args: *const [i8; 74],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_59d4(
    ret: *mut string,
    args: *const [i8; 74],
    args_2: *mut string,
    args_3: *const [i8; 10],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_0d52f(ret: *mut string, args: *const [i8; 74]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_befdc(ret: *mut string, args: *const [i8; 75]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_usize_ref_i8_array_ref_usize_ref_40_5b713(
    ret: *mut string,
    args: *const [i8; 79],
    args_2: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_2)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3e73(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 10],
    args_4: *const string,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 10],
    args_8: *mut string,
    args_9: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_9 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9108(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 115],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_99a9(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *mut ResidueClass,
    args_5: *const [i8; 9],
    args_6: *mut usize,
    args_7: *const [i8; 15],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_ResidueClass_ref((stream as *mut u8).add(16) as *mut ostream, args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_40c8(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut usize,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_8190(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *mut string,
    args_5: *const [i8; 27],
    args_6: *mut string,
    args_7: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_288c(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *const string,
    args_5: *const [i8; 50],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_c635(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *mut usize,
    args_5: *const [i8; 16],
    args_6: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_94e6(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *mut usize,
    args_5: *const [i8; 27],
    args_6: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4f93(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 17],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut string,
    args_7: *const [i8; 19],
    args_8: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_1c6a(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 18],
    args_4: *mut usize,
    args_5: *const [i8; 23],
    args_6: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_acfe(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 18],
    args_4: *mut usize,
    args_5: *const [i8; 50],
    args_6: *mut usize,
    args_7: *const [i8; 10],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_674e(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *mut *const i8,
    args_5: *const [i8; 9],
    args_6: *mut string,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4989(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *mut usize,
    args_5: *const [i8; 25],
    args_6: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_16aa(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
    args_5: *const [i8; 18],
    args_6: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_27af(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *mut string_view,
    args_5: *const [i8; 10],
    args_6: *mut string_view,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_1da3(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 23],
    args_4: *const string,
    args_5: *const [i8; 18],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0c71(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 30],
    args_4: *const string,
    args_5: *const [i8; 15],
    args_6: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_cf75(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 10],
    args_6: *mut *const i8,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ef3e(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut string_view,
    args_5: *const [i8; 38],
    args_6: *const Type,
    args_7: *const [i8; 5],
    args_8: *mut string_view,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8((stream as *mut u8).add(16) as *mut ostream, *args_8)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_80ff(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 42],
    args_4: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ebae(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 43],
    args_4: *mut bool,
    args_5: *const [i8; 15],
    args_6: *const bool,
    args_7: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_bool((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_bool((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_46bb(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 57],
    args_4: *mut vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_vector_const_Type_ptr_ref((stream as *mut u8).add(16) as *mut ostream, args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_5f6d(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 58],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_c21d(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 65],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut usize,
    args_7: *const [i8; 13],
    args_8: *mut usize,
    args_9: *const [i8; 5],
    args_10: *mut usize,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_8)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_9 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_10)),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0421(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut string,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_f40a(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 13],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_5eef(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 6],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_1519(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 29],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_77f8(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 32],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_bad6(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 38],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_be4a(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 3],
    args_4: *mut usize,
    args_5: *const [i8; 18],
    args_6: *mut usize,
    args_7: *const [i8; 11],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_c66c(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 52],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4f2e(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 6],
    args_4: *mut usize,
    args_5: *const [i8; 18],
    args_6: *mut usize,
    args_7: *const [i8; 12],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_08c1(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 6],
    args_4: *mut usize,
    args_5: *const [i8; 33],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args_4)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_40_5f9e6(
    ret: *mut string,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 38],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_bdd29(ret: *mut string, args: *const [i8; 83]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_const_string(ret: *mut string, args: *const [i8; 84], args_2: *const string) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_9f46c(ret: *mut string, args: *const [i8; 84]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_5bfdd(ret: *mut string, args: *const [i8; 85]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_11179(
    ret: *mut string,
    args: *const [i8; 86],
    args_2: *const string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b18d(
    ret: *mut string,
    args: *const [i8; 8],
    args_2: *const string,
    args_3: *const [i8; 17],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_8aa8e(
    ret: *mut string,
    args: *const [i8; 8],
    args_2: *const Type,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_511d(
    ret: *mut string,
    args: *const [i8; 8],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_f84a(
    ret: *mut string,
    args: *const [i8; 8],
    args_2: *mut string,
    args_3: *const [i8; 56],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9044(
    ret: *mut string,
    args: *const [i8; 8],
    args_2: *mut string,
    args_3: *const [i8; 63],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_c9bcd(ret: *mut string, args: *const [i8; 90]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_8af6e(ret: *mut string, args: *const [i8; 92]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_2683a(ret: *mut string, args: *const [i8; 93]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_i8_array_ref_40_532a1(ret: *mut string, args: *const [i8; 96]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_02c8(
    ret: *mut string,
    args: *const [i8; 9],
    args_2: *const string,
    args_3: *const [i8; 28],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ed27(
    ret: *mut string,
    args: *const [i8; 9],
    args_2: *const Type,
    args_3: *const [i8; 15],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9cc4(
    ret: *mut string,
    args: *const [i8; 9],
    args_2: *mut string,
    args_3: *const [i8; 60],
    args_4: *const Type,
    args_5: *const [i8; 15],
    args_6: *mut *mut Identifier,
    args_7: *const [i8; 176],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new_ostream_ref(crate::src::torque::ast::op_shl((stream as *mut u8).add(16) as *mut ostream, *args_6)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_ptr_ref_5502(
    ret: *mut string,
    args: *mut *const i8,
    args_2: *const [i8; 37],
    args_3: *mut *const i8,
    args_4: *const [i8; 12],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, *args_3)),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_0d53(
    ret: *mut string,
    args: *const string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 20],
    args_5: *const string,
    args_6: *const [i8; 21],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_usize_ref_usize_ref_40_c790d(ret: *mut string, args: *const usize) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_ClassType_ref_i8_array_ref(ret: *mut string, args: *const ClassType, args_2: *const [i8; 54]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args as *const Type
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_Type_ref_i8_array_ref(ret: *mut string, args: *const Type, args_2: *const [i8; 55]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new_ostream_ref(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(16) as *mut ostream,
                args
            ))),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_387b(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 35],
    args_5: *const string,
    args_6: *const [i8; 17],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_1ba5(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 35],
    args_5: *const string,
    args_6: *const [i8; 45],
    args_7: *const string,
    args_8: *const [i8; 2],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_5,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_6 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_7,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_8 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref(ret: *mut string, args: *mut string) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
            (stream as *mut u8).add(16) as *mut ostream,
            args,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_44cd(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 2],
    args_3: *const string,
    args_4: *const [i8; 54],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_6054(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 2],
    args_3: *const string,
    args_4: *const [i8; 57],
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(16) as *mut ostream,
                args_3,
            )),
            Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                args_4 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string(ret: *mut string, args: *mut string) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_i8_char_traits_i8_allocator_i8(
            (stream as *mut u8).add(16) as *mut ostream,
            args,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_usize_ref_usize_ref_40_9bf59(ret: *mut string, args: *mut usize) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_usize(ret: *mut string, args: *mut usize) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_ostream_ref(ostream::op_shl_usize((stream as *mut u8).add(16) as *mut ostream, *args))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_SourcePosition_ref(ret: *mut string, args: *mut SourcePosition) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(
            crate::src::torque::source_positions::op_shl((stream as *mut u8).add(16) as *mut ostream, *args),
        )];
    }
    stringstream::str__const(ret, stream);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageBuilder {
    pub message_: TorqueMessage,
    pub extra_messages_: vector_TorqueMessage,
}

impl rt::Destroy for MessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MessageBuilder) {
        let _hidden = rt::hide_thrown();
        MessageBuilder::dtor(this)
    }
}

impl MessageBuilder {
    #[inline]
    pub unsafe fn Position(this: *mut Self, mut position: SourcePosition) -> *mut Self {
        optional_SourcePosition::op_assign_SourcePosition_ref_0(&raw mut (*this).message_.position, &raw mut position);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // This will also get called in case the error is thrown.
        Self::Report(this);
        vector_TorqueMessage::dtor(&raw mut (*this).extra_messages_);
        TorqueMessage::dtor(&raw mut (*this).message_);
    }
}

// Used for throwing exceptions. Retrieve TorqueMessage from the contextual
// for specific error information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueAbortCompilation {
    pub _empty: u8,
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_a5ace(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 107],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_8d8af(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_8564a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 109],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_304c1(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_780f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 10],
    args_3: *const string,
    args_4: *const [i8; 11],
    args_5: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0eb9(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_aabc(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 10],
    args_3: *mut usize,
    args_4: *const [i8; 19],
    args_5: *const string,
    args_6: *const [i8; 8],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3ccf(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_52f87(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 111],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_783ab(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_07deb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 112],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_52e14(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_33d4e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 115],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_95706(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_f83d5(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 116],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_9deb8(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8aa8(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 11],
    args_3: *const string,
    args_4: *const [i8; 2],
    args_5: *mut string,
    args_6: *const [i8; 3],
    args_7: *mut usize,
    args_8: *const [i8; 12],
    args_9: *mut usize,
    args_10: *const [i8; 10],
    args_11: *const i32,
    args_12: *const [i8; 5],
    args_13: *const i32,
    args_14: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3634(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                    args_11,
                    args_12,
                    args_13,
                    args_14,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_158f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 11],
    args_3: *mut isize,
    args_4: *const [i8; 17],
    args_5: *const Type,
    args_6: *const [i8; 17],
    args_7: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_9d65(t_1.p(), args, args_3, args_4, args_5, args_6, args_7));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_72d33(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 120],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_cd54d(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_4657e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 122],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_99caf(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_d153(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 12],
    args_3: *const string,
    args_4: *const [i8; 44],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_c084(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_694e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 12],
    args_3: *mut string,
    args_4: *mut *const i8,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_e45a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_955e2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 131],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_15b87(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_90b6b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 131],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_255d2(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_dfd8f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 133],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_70af5(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e881(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *mut *const i8,
    args_4: *const [i8; 8],
    args_5: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4ad1(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_20a6(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *mut *const i8,
    args_4: *const [i8; 8],
    args_5: *const QualifiedName,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_daca(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b726(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *const string,
    args_4: *const [i8; 21],
    args_5: *const *const i8,
    args_6: *const [i8; 2],
    args_7: *mut usize,
    args_8: *const [i8; 22],
    args_9: *const usize,
    args_10: *const [i8; 58],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4c9b(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e5c3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *const string,
    args_4: *const [i8; 21],
    args_5: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_8e85(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b13e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *const string,
    args_4: *const [i8; 21],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_218c(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_336f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *const string,
    args_4: *const [i8; 28],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_8912(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_6169(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *const string,
    args_4: *const [i8; 40],
    args_5: *const i32,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_868a(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_d28d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 12],
    args_5: *const string,
    args_6: *const [i8; 21],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_bfe1(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_463d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 12],
    args_5: *const string,
    args_6: *const [i8; 22],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_f021(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e3f2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 14],
    args_5: *const string,
    args_6: *const [i8; 48],
    args_7: *mut string,
    args_8: *const [i8; 21],
    args_9: *mut string,
    args_10: *const string,
    args_11: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_a942(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                    args_11,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3170(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 14],
    args_5: *const string,
    args_6: *const [i8; 6],
    args_7: *mut usize,
    args_8: *const [i8; 26],
    args_9: *const string,
    args_10: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4947(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_2942(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 16],
    args_5: *const string,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_8707(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_d797(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 19],
    args_5: *const string,
    args_6: *const [i8; 25],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_a666(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a7ca(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 22],
    args_5: *const string,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_b253(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_6a72(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 22],
    args_5: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_63e6(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a30e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 22],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_59d8(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e07a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 23],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3da2(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f29e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 25],
    args_5: *const string,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0bd4(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_716c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 25],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_534d(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_d772(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 26],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_5407(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_c064(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 27],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_6cdd(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_cdef(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 28],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_aa6a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f42c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 29],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_75c8(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b6ae(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 2],
    args_5: *const string,
    args_6: *const [i8; 27],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_b06c(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3d10(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 30],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_59c5(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_37be(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 32],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_f2c5(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_66ff(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 33],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_b918(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_440a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 36],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_6223(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a426(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 3],
    args_5: *mut *const i8,
    args_6: *const [i8; 33],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0187(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_cde6(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 3],
    args_5: *const string,
    args_6: *const [i8; 19],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_a7a4(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_4d99(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 3],
    args_5: *const string,
    args_6: *const [i8; 21],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_1b76(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_11db(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 40],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_7604(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b153(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 46],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_7445(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_4c6f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 4],
    args_5: *const string,
    args_6: *const [i8; 19],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_6396(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_cf58(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 52],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_a471(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_c754(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 53],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_303a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_22f1(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 8],
    args_5: *const string,
    args_6: *const [i8; 18],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4ec4(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a8d8(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 8],
    args_5: *const string,
    args_6: *const [i8; 19],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_bb52(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_745b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const string,
    args_4: *const [i8; 8],
    args_5: *const string,
    args_6: *const [i8; 32],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_eb9e(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_ab0c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const QualifiedName,
    args_4: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_ef73(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_cd0d7(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 153],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_14130(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_936a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 15],
    args_3: *const string,
    args_4: *const [i8; 3],
    args_5: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_6666(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9060(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 15],
    args_3: *const Type,
    args_4: *const [i8; 12],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_7d08(t_1.p(), args, args_3, args_4, args_5));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3948(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 15],
    args_3: *mut string,
    args_4: *const [i8; 27],
    args_5: *const Type,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_617a(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f49a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 16],
    args_3: *const Type,
    args_4: *const [i8; 13],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_99e5(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_2dc7(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 16],
    args_3: *const Type,
    args_4: *const [i8; 25],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_964b(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b3d8(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *const string,
    args_4: *const [i8; 14],
    args_5: *mut string,
    args_6: *const [i8; 27],
    args_7: *mut string,
    args_8: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_71ce(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5e79(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *const string,
    args_4: *const [i8; 15],
    args_5: *mut string,
    args_6: *const [i8; 7],
    args_7: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_bfb7(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5a89(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *const string,
    args_4: *const [i8; 16],
    args_5: *mut usize,
    args_6: *const [i8; 16],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_e3ac(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_c074(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *const string,
    args_4: *const [i8; 21],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_698a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b157(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *const string,
    args_4: *const [i8; 62],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_c367(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_61d0f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_f2be3(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_fe98(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; 22],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_da60(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_a57cb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_595dc(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_3795e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 182],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_b4df6(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_1f9b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 18],
    args_3: *const string,
    args_4: *const [i8; 8],
    args_5: *const i8,
    args_6: *mut *mut Scope,
    args_7: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_16e5(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_1e9f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 18],
    args_3: *const Type,
    args_4: *const [i8; 21],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_b0d8(t_1.p(), args, args_3, args_4, args_5));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_983e3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 19],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_d52a9(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_f9ec6(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 20],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_af972(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_6165(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 21],
    args_3: *const Type,
    args_4: *const [i8; 22],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_50c2(t_1.p(), args, args_3, args_4, args_5));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_800f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 21],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; 49],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_d539(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_d2334(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 21],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_a4b84(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_c78c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 22],
    args_3: *mut *const i8,
    args_4: *const [i8; 3],
    args_5: *const string,
    args_6: *const [i8; 43],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_e988(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8fc4(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 22],
    args_3: *const string,
    args_4: *const [i8; 15],
    args_5: *mut string,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_6a58(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_1a19(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 22],
    args_3: *const string,
    args_4: *const [i8; 29],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_7aed(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_27839(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 22],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_245ff(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_981f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 22],
    args_3: *mut usize,
    args_4: *const [i8; 18],
    args_5: *mut usize,
    args_6: *const [i8; 12],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0f5c(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_78a4f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 23],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_4457f(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_0eea7(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 23],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_70b06(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_df99(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
    args_3: *mut *const i8,
    args_4: *const [i8; 2],
    args_5: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4ff5(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3714(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
    args_3: *mut *const i8,
    args_4: *const [i8; 2],
    args_5: *const QualifiedName,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_b60a(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_86ff(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
    args_3: *const string,
    args_4: *const [i8; 36],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_7bf4(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e702(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
    args_3: *const string,
    args_4: *const [i8; 58],
    args_5: *mut SourcePosition,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4d8e(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_8589c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_ab9d0(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_478a9(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_c628a(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_e4446(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_c582f(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_Macro_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 25],
    args_3: *const Macro,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_Macro_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_06d4(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 25],
    args_3: *mut string,
    args_4: *const [i8; 6],
    args_5: *const string,
    args_6: *const [i8; 11],
    args_7: *const string,
    args_8: *const [i8; 27],
    args_9: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_167c(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_7c21(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 25],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; 28],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_b760(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f37b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 26],
    args_3: *const string,
    args_4: *const [i8; 6],
    args_5: *const string,
    args_6: *const [i8; 27],
    args_7: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_955c(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_4b90c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 26],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_4a5a3(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e891(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 26],
    args_3: *mut string,
    args_4: *const [i8; 45],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_1660(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_466c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 27],
    args_3: *const string,
    args_4: *const [i8; 14],
    args_5: *const vector_const_Type_ptr,
    args_6: *const [i8; 15],
    args_7: *mut SourcePosition,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_2133(t_1.p(), args, args_3, args_4, args_5, args_6, args_7));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_bda6(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 27],
    args_3: *const string,
    args_4: *const [i8; 36],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4e02(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_f6044(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 27],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_8324c(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_2504e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 28],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_e4ac0(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_d4a3d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 28],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_6e7f5(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_bbcfd(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 28],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_02232(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_1b69b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 29],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_8e4d8(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_ae861(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 29],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_d461e(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_ffe2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 2],
    args_3: *mut string,
    args_4: *const [i8; 34],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4f76(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_01892(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 30],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_f1b80(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_fc2c4(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 30],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_3effb(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_8eb9e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 31],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_438cb(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_76a39(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 31],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_9d619(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_be87(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 32],
    args_3: *const string,
    args_4: *const [i8; 94],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3575(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_7860(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 32],
    args_3: *const Type,
    args_4: *const [i8; 12],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_d8a7(t_1.p(), args, args_3, args_4, args_5));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_277f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 32],
    args_3: *mut i32,
    args_4: *const [i8; 5],
    args_5: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_2413(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_e866d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 32],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_bf6d3(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_64abc(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 33],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_4eaef(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_0999b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 33],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_f49d8(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a8f9(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 34],
    args_3: *const string,
    args_4: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0837(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_c6a81(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 35],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_e375a(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_9b25c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 35],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_c3e65(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9411(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 36],
    args_3: *const string,
    args_4: *const [i8; 14],
    args_5: *const vector_const_Type_ptr,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_4f26(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_eb09(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 36],
    args_3: *const Type,
    args_4: *const [i8; 29],
    args_5: *const Type,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_b82e(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_871b5(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 36],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_f3a98(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_7de61(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 37],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_23ff4(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_55ed(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 37],
    args_3: *mut AggregateType,
    args_4: *const [i8; 20],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_4a36(t_1.p(), args, args_3, args_4, args_5));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_bf32c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 37],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_63700(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_01b9f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 38],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_051f1(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_53697(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 38],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_95ad2(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_i8_array_ref_Kind_i8_array_ref_string_ref_i8_array_ref_75_704ed(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 38],
    args_3: *mut string,
    args_4: *const [i8; 41],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_40_aa048(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_afb89(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 38],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_b1a8b(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_49b5(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 39],
    args_3: *const BuiltinPointerType,
    args_4: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_744f(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_bd1fa(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 39],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_752a0(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_d3c54(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 40],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_1d9d6(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_d60e7(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 41],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_4d6aa(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_b9959(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 41],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_d52df(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_281a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 42],
    args_3: *const string,
    args_4: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_46e1(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5719(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 42],
    args_3: *mut string,
    args_4: *const [i8; 33],
    args_5: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_aea4(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_d7fe3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 42],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_8c043(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_7fd88(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 42],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_bf5d7(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_2662(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 43],
    args_3: *const string,
    args_4: *const [i8; 6],
    args_5: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_2d44(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_ee23f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 43],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_51731(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_fe81(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 43],
    args_3: *const Type,
    args_4: *const [i8; 9],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_8289(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_76c3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 43],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; 18],
    args_5: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_9709(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_0ea33(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 43],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_ee2c7(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_911f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 44],
    args_3: *mut string,
    args_4: *const [i8; 22],
    args_5: *mut string,
    args_6: *const [i8; 3],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_e274(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_i8_array_ref_Kind_i8_array_ref_string_ref_i8_array_ref_75_8d88c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 44],
    args_3: *mut string,
    args_4: *const [i8; 41],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_40_2cc48(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_55e4b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 44],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_90f49(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_aeeb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 45],
    args_3: *const Type,
    args_4: *const [i8; 21],
    args_5: *const Type,
    args_6: *const [i8; 16],
    args_7: *mut usize,
    args_8: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_3855(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_a9bc8(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 45],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_b9e51(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_f4500(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 45],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_834b0(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_Identifier_ptr_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 46],
    args_3: *mut *mut Identifier,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_Identifier_ptr_ref(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_d6656(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 46],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_ec69b(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_1666d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 47],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_88b78(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_e9ece(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 48],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_b7566(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_70eb4(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 48],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_0da32(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_92c75(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 48],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_e68b2(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_AbstractType_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 49],
    args_3: *const AbstractType,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_AbstractType_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_ef6e0(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 49],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_0cfc1(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_a7f97(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 50],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_a3de3(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_adcf4(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 50],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_aa538(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_521e2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 51],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_612ea(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_e33db(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 52],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_4bc60(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_0c3b6(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 53],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_2e57c(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_a8836(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 54],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_9eaf9(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f950(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 55],
    args_3: *const string,
    args_4: *const [i8; 6],
    args_5: *const string,
    args_6: *const [i8; 32],
    args_7: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4b1a(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_9cc02(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 55],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_86aad(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_0444(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 56],
    args_3: *const string,
    args_4: *const [i8; 6],
    args_5: *const string,
    args_6: *const [i8; 32],
    args_7: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0861(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_4d3cf(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 56],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_be1b0(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_dfbd0(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 57],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_7a571(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_cf9e8(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 58],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_0cca3(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9be2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 59],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; 11],
    args_5: *const Type,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_173e(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_effbd(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 59],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_71dcf(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9214(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 60],
    args_3: *mut usize,
    args_4: *const [i8; 8],
    args_5: *mut usize,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_b716(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_d302c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 60],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_13ad4(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_a2577(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 61],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_f1244(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_1f247(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 62],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_4715b(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_974da(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 63],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_fbdf0(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_55240(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 63],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_5b724(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9e26(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 64],
    args_3: *const string,
    args_4: *const [i8; 15],
    args_5: *mut ListPrintAdaptor_vector_const_Type_ptr_Lambda,
    args_6: *const [i8; 17],
    args_7: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_64fd(t_1.p(), args, args_3, args_4, args_5, args_6, args_7));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_6f7ad(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 64],
    args_3: *mut string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_i8_array_ref_string_ref_40_e0d1a(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_c4e76(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 64],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_ffee9(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_7e6df(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 65],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_e702c(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_usize(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 66],
    args_3: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_usize(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_b22fb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 66],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_681a3(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_b70ef(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 67],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_5f058(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_usize_ref_Kind_i8_array_ref_usize_ref_75_98a03(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 69],
    args_3: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_usize_ref_i8_array_ref_usize_ref_40_276a4(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_3e92b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 69],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_2c9e9(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b718(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 6],
    args_3: *const Type,
    args_4: *const [i8; 22],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_17da(t_1.p(), args, args_3, args_4, args_5));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_0ba2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 6],
    args_3: *mut string,
    args_4: *const [i8; 13],
    args_5: *mut usize,
    args_6: *const [i8; 10],
    args_7: *mut string,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_fefd(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_557d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 6],
    args_3: *mut string,
    args_4: *const [i8; 14],
    args_5: *const string,
    args_6: *const [i8; 54],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_9ddb(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f22d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 6],
    args_3: *mut string,
    args_4: *const [i8; 19],
    args_5: *const string,
    args_6: *const [i8; 6],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_f8d7(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_53dd(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 6],
    args_3: *mut string,
    args_4: *const [i8; 19],
    args_5: *mut usize,
    args_6: *const [i8; 10],
    args_7: *mut usize,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4d90(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_0070(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 6],
    args_3: *mut string,
    args_4: *const [i8; 60],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_ab9a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_8a718(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 70],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_04df4(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_575ef(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 70],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_e061b(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_29fb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 72],
    args_3: *const Type,
    args_4: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_b7f9(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_7f491(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 72],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_d375a(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_fcef7(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 72],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_a8658(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_2d148(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 73],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_d8add(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_d60d0(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 74],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(torque_ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40_95a7b(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5926(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 74],
    args_3: *mut string,
    args_4: *const [i8; 10],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_59d4(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_63f20(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 74],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_0d52f(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_11452(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 75],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_befdc(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_usize_ref_Kind_i8_array_ref_usize_ref_75_c33a3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 79],
    args_3: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_usize_ref_i8_array_ref_usize_ref_40_5b713(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_477c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 10],
    args_5: *const string,
    args_6: *const [i8; 6],
    args_7: *mut usize,
    args_8: *const [i8; 10],
    args_9: *mut string,
    args_10: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3e73(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_01e9(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 115],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_9108(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8364(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 12],
    args_5: *mut ResidueClass,
    args_6: *const [i8; 9],
    args_7: *mut usize,
    args_8: *const [i8; 15],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_99a9(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_df9f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 13],
    args_5: *mut usize,
    args_6: *const [i8; 10],
    args_7: *mut usize,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_40c8(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3529(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 14],
    args_5: *mut string,
    args_6: *const [i8; 27],
    args_7: *mut string,
    args_8: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_8190(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a634(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 16],
    args_5: *const string,
    args_6: *const [i8; 50],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_288c(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_c585(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 16],
    args_5: *mut usize,
    args_6: *const [i8; 16],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_c635(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_76a5(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 16],
    args_5: *mut usize,
    args_6: *const [i8; 27],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_94e6(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_1a39(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 17],
    args_5: *mut usize,
    args_6: *const [i8; 5],
    args_7: *mut string,
    args_8: *const [i8; 19],
    args_9: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4f93(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_eabf(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 18],
    args_5: *mut usize,
    args_6: *const [i8; 23],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_1c6a(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_4f4d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 18],
    args_5: *mut usize,
    args_6: *const [i8; 50],
    args_7: *mut usize,
    args_8: *const [i8; 10],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_acfe(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_cb65(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 21],
    args_5: *mut *const i8,
    args_6: *const [i8; 9],
    args_7: *mut string,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_674e(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_6c9e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 21],
    args_5: *mut usize,
    args_6: *const [i8; 25],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4989(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e08f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 22],
    args_5: *const string,
    args_6: *const [i8; 18],
    args_7: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_16aa(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a417(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 22],
    args_5: *mut string_view,
    args_6: *const [i8; 10],
    args_7: *mut string_view,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_27af(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_37ff(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 23],
    args_5: *const string,
    args_6: *const [i8; 18],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_1da3(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_bca0(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 30],
    args_5: *const string,
    args_6: *const [i8; 15],
    args_7: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0c71(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3f17(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 3],
    args_5: *mut *const i8,
    args_6: *const [i8; 10],
    args_7: *mut *const i8,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_cf75(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3daa(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 3],
    args_5: *mut string_view,
    args_6: *const [i8; 38],
    args_7: *const Type,
    args_8: *const [i8; 5],
    args_9: *mut string_view,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_ef3e(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9
                ));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8d09(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 42],
    args_5: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_80ff(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_382a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 43],
    args_5: *mut bool,
    args_6: *const [i8; 15],
    args_7: *const bool,
    args_8: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_ebae(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8c5d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 57],
    args_5: *mut vector_const_Type_ptr,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_46bb(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_d22f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 58],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_5f6d(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_0401(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const string,
    args_4: *const [i8; 65],
    args_5: *mut usize,
    args_6: *const [i8; 5],
    args_7: *mut usize,
    args_8: *const [i8; 13],
    args_9: *mut usize,
    args_10: *const [i8; 5],
    args_11: *mut usize,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_c21d(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                    args_11,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_c8f0(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 13],
    args_5: *mut usize,
    args_6: *const [i8; 10],
    args_7: *mut string,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0421(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_83e6(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 13],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_f40a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_eab0(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 19],
    args_5: *const string,
    args_6: *const [i8; 6],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_5eef(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5ba5(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 29],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_1519(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_6e0a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 32],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_77f8(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_6023(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 38],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_bad6(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8acd(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 3],
    args_5: *mut usize,
    args_6: *const [i8; 18],
    args_7: *mut usize,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_be4a(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_4d78(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 52],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_c66c(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8404(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 6],
    args_5: *mut usize,
    args_6: *const [i8; 18],
    args_7: *mut usize,
    args_8: *const [i8; 12],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4f2e(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_2113(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 6],
    args_5: *mut usize,
    args_6: *const [i8; 33],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_08c1(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_i8_array_ref_Kind_i8_array_ref_string_ref_i8_array_ref_75_778ba(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut string,
    args_4: *const [i8; 38],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_40_5f9e6(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_52fcf(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 83],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_bdd29(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_const_string(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 84],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_const_string(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_7d213(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 84],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_9f46c(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_4aa35(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 85],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_5bfdd(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_b73b0(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 86],
    args_3: *const string,
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_40_11179(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_005c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 8],
    args_3: *const string,
    args_4: *const [i8; 17],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_b18d(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_4f97(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 8],
    args_3: *mut string,
    args_4: *const [i8; 41],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_511d(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f59d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 8],
    args_3: *mut string,
    args_4: *const [i8; 56],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_f84a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_ef82(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 8],
    args_3: *mut string,
    args_4: *const [i8; 63],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_9044(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_0472b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 90],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_c9bcd(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_ca379(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 92],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_8af6e(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_55c66(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 93],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_2683a(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_i8_array_ref_Kind_i8_array_ref_75_116a7(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 96],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_i8_array_ref_40_532a1(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_caf8(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 9],
    args_3: *const string,
    args_4: *const [i8; 28],
    args_5: *const string,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_02c8(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e7bf(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 9],
    args_3: *const Type,
    args_4: *const [i8; 15],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_ed27(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5104(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 9],
    args_3: *mut string,
    args_4: *const [i8; 60],
    args_5: *const Type,
    args_6: *const [i8; 15],
    args_7: *mut *mut Identifier,
    args_8: *const [i8; 176],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_9cc4(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_ptr_ref_cabc(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut *const i8,
    args_3: *const [i8; 37],
    args_4: *mut *const i8,
    args_5: *const [i8; 12],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_ptr_ref_5502(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_ref_b7f3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 20],
    args_6: *const string,
    args_7: *const [i8; 21],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_0d53(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_ClassType_ref_i8_array_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const ClassType,
    args_3: *const [i8; 54],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_ClassType_ref_i8_array_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Type_ref_i8_array_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const Type,
    args_3: *const [i8; 55],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_Type_ref_i8_array_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_ref_aa8c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 35],
    args_6: *const string,
    args_7: *const [i8; 17],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_387b(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_ref_086a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 35],
    args_6: *const string,
    args_7: *const [i8; 45],
    args_8: *const string,
    args_9: *const [i8; 2],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_1ba5(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_ref(ret: *mut MessageBuilder, kind: TorqueMessage_Kind, args: *mut string) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_dbbb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut string,
    args_3: *const [i8; 2],
    args_4: *const string,
    args_5: *const [i8; 54],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_44cd(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_f1eb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut string,
    args_3: *const [i8; 2],
    args_4: *const string,
    args_5: *const [i8; 57],
) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_6054(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string(ret: *mut MessageBuilder, kind: TorqueMessage_Kind, args: *mut string) {
    {
        rt::temp!(t_1, string);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_4892d(ret: *mut MessageBuilder, args: *const [i8; 107]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_a5ace(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_543bd(ret: *mut MessageBuilder, args: *const [i8; 109]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_8564a(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_86a8(
    ret: *mut MessageBuilder,
    args: *const [i8; 10],
    args_2: *const string,
    args_3: *const [i8; 11],
    args_4: *mut string,
) {
    Message_i8_array_ref_780f(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_4e72(
    ret: *mut MessageBuilder,
    args: *const [i8; 10],
    args_2: *mut usize,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 8],
    args_6: *mut usize,
) {
    Message_i8_array_ref_aabc(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_39f63(
    ret: *mut MessageBuilder,
    args: *const [i8; 111],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_52f87(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_fb028(ret: *mut MessageBuilder, args: *const [i8; 112]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_07deb(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_i8_array_ref_string_ref_80_0d36c(
    ret: *mut MessageBuilder,
    args: *const [i8; 115],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_33d4e(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_ef3fd(
    ret: *mut MessageBuilder,
    args: *const [i8; 116],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_f83d5(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn Error_i8_array_ref_7862(
    ret: *mut MessageBuilder,
    args: *const [i8; 11],
    args_2: *const string,
    args_3: *const [i8; 2],
    args_4: *mut string,
    args_5: *const [i8; 3],
    args_6: *mut usize,
    args_7: *const [i8; 12],
    args_8: *mut usize,
    args_9: *const [i8; 10],
    args_10: *const i32,
    args_11: *const [i8; 5],
    args_12: *const i32,
    args_13: *const [i8; 11],
) {
    Message_i8_array_ref_8aa8(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
        args_11,
        args_12,
        args_13,
    );
}

pub unsafe fn Error_i8_array_ref_99e4(
    ret: *mut MessageBuilder,
    args: *const [i8; 11],
    args_2: *mut isize,
    args_3: *const [i8; 17],
    args_4: *const Type,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::ok!(Message_i8_array_ref_158f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_7b998(ret: *mut MessageBuilder, args: *const [i8; 120]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_72d33(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_678d2(ret: *mut MessageBuilder, args: *const [i8; 122]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_4657e(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_dd16(
    ret: *mut MessageBuilder,
    args: *const [i8; 12],
    args_2: *const string,
    args_3: *const [i8; 44],
) {
    Message_i8_array_ref_d153(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_b82a3(
    ret: *mut MessageBuilder,
    args: *const [i8; 131],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_955e2(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_8989f(ret: *mut MessageBuilder, args: *const [i8; 131]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_90b6b(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_c44c4(ret: *mut MessageBuilder, args: *const [i8; 133]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_dfd8f(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_200e(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *mut *const i8,
    args_3: *const [i8; 8],
    args_4: *const string,
) {
    Message_i8_array_ref_e881(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_4063(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *mut *const i8,
    args_3: *const [i8; 8],
    args_4: *const QualifiedName,
) {
    Message_i8_array_ref_20a6(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_9dfb(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *const *const i8,
    args_5: *const [i8; 2],
    args_6: *mut usize,
    args_7: *const [i8; 22],
    args_8: *const usize,
    args_9: *const [i8; 58],
) {
    Message_i8_array_ref_b726(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
    );
}

pub unsafe fn Error_i8_array_ref_840a(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *mut string,
) {
    Message_i8_array_ref_e5c3(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_ced7(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
) {
    Message_i8_array_ref_b13e(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_82d9(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 28],
) {
    Message_i8_array_ref_336f(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_1433(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 40],
    args_4: *const i32,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_6169(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_e88b(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *const string,
    args_5: *const [i8; 21],
) {
    Message_i8_array_ref_d28d(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_cc2b(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *const string,
    args_5: *const [i8; 22],
) {
    Message_i8_array_ref_463d(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_c81d(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 48],
    args_6: *mut string,
    args_7: *const [i8; 21],
    args_8: *mut string,
    args_9: *const string,
    args_10: *const [i8; 2],
) {
    Message_i8_array_ref_e3f2(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
    );
}

pub unsafe fn Error_i8_array_ref_cddb(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 26],
    args_8: *const string,
    args_9: *const [i8; 2],
) {
    Message_i8_array_ref_3170(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
    );
}

pub unsafe fn Error_i8_array_ref_0b79(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_2942(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_a393(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 25],
) {
    Message_i8_array_ref_d797(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_7eaf(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_a7ca(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_bd10(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
) {
    Message_i8_array_ref_6a72(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_2364(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
) {
    Message_i8_array_ref_a30e(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_2c9c(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 23],
) {
    Message_i8_array_ref_e07a(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_d8ae(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 25],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_f29e(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_5e20(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 25],
) {
    Message_i8_array_ref_716c(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_64ca(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 26],
) {
    Message_i8_array_ref_d772(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_47c3(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 27],
) {
    Message_i8_array_ref_c064(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_e205(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 28],
) {
    Message_i8_array_ref_cdef(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_7f8f(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 29],
) {
    Message_i8_array_ref_f42c(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_c187(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 2],
    args_4: *const string,
    args_5: *const [i8; 27],
) {
    Message_i8_array_ref_b6ae(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_b7f8(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 30],
) {
    Message_i8_array_ref_3d10(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_b3ab(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 32],
) {
    Message_i8_array_ref_37be(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_33de(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 33],
) {
    Message_i8_array_ref_66ff(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_0b1c(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 36],
) {
    Message_i8_array_ref_440a(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_e1b6(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 33],
) {
    Message_i8_array_ref_a426(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_3e40(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    Message_i8_array_ref_cde6(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_f9e9(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 21],
) {
    Message_i8_array_ref_4d99(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_623b(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 40],
) {
    Message_i8_array_ref_11db(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_7e35(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 46],
) {
    Message_i8_array_ref_b153(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_12c0(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 4],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    Message_i8_array_ref_4c6f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_0611(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 52],
) {
    Message_i8_array_ref_cf58(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_c4b7(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 53],
) {
    Message_i8_array_ref_c754(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_2552(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 18],
) {
    Message_i8_array_ref_22f1(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_b62f(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    Message_i8_array_ref_a8d8(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_7de2(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 32],
) {
    Message_i8_array_ref_745b(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_7545(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const QualifiedName,
    args_3: *const [i8; 2],
) {
    Message_i8_array_ref_ab0c(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_3a3bc(ret: *mut MessageBuilder, args: *const [i8; 153]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_cd0d7(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_7a78(
    ret: *mut MessageBuilder,
    args: *const [i8; 15],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut string,
) {
    Message_i8_array_ref_936a(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_6df3(
    ret: *mut MessageBuilder,
    args: *const [i8; 15],
    args_2: *const Type,
    args_3: *const [i8; 12],
    args_4: *const Type,
) {
    rt::ok!(Message_i8_array_ref_9060(ret, torque_message_kind::kError, args, args_2, args_3, args_4));
}

pub unsafe fn Error_i8_array_ref_dd1c(
    ret: *mut MessageBuilder,
    args: *const [i8; 15],
    args_2: *mut string,
    args_3: *const [i8; 27],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_3948(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn Error_i8_array_ref_20c8(
    ret: *mut MessageBuilder,
    args: *const [i8; 16],
    args_2: *const Type,
    args_3: *const [i8; 13],
) {
    rt::ok!(Message_i8_array_ref_f49a(ret, torque_message_kind::kError, args, args_2, args_3));
}

pub unsafe fn Error_i8_array_ref_7a10(
    ret: *mut MessageBuilder,
    args: *const [i8; 16],
    args_2: *const Type,
    args_3: *const [i8; 25],
) {
    rt::ok!(Message_i8_array_ref_2dc7(ret, torque_message_kind::kError, args, args_2, args_3));
}

pub unsafe fn Error_i8_array_ref_8607(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *mut string,
    args_5: *const [i8; 27],
    args_6: *mut string,
    args_7: *const [i8; 2],
) {
    Message_i8_array_ref_b3d8(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_d2e9(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 15],
    args_4: *mut string,
    args_5: *const [i8; 7],
    args_6: *mut string,
) {
    Message_i8_array_ref_5e79(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_8386(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *mut usize,
    args_5: *const [i8; 16],
    args_6: *mut usize,
) {
    Message_i8_array_ref_5a89(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_d595(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 21],
) {
    Message_i8_array_ref_c074(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_7b2d(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *const string,
    args_3: *const [i8; 62],
) {
    Message_i8_array_ref_b157(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_be32c(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_61d0f(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn Error_i8_array_ref_d805(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 22],
) {
    Message_i8_array_ref_fe98(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_48040(ret: *mut MessageBuilder, args: *const [i8; 17]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_a57cb(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_09e88(ret: *mut MessageBuilder, args: *const [i8; 182]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_3795e(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_6184(
    ret: *mut MessageBuilder,
    args: *const [i8; 18],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const i8,
    args_5: *mut *mut Scope,
    args_6: *const [i8; 2],
) {
    Message_i8_array_ref_1f9b(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_fb40(
    ret: *mut MessageBuilder,
    args: *const [i8; 18],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
) {
    rt::ok!(Message_i8_array_ref_1e9f(ret, torque_message_kind::kError, args, args_2, args_3, args_4));
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_250f7(
    ret: *mut MessageBuilder,
    args: *const [i8; 19],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_983e3(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_945a6(ret: *mut MessageBuilder, args: *const [i8; 20]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_f9ec6(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_15df(
    ret: *mut MessageBuilder,
    args: *const [i8; 21],
    args_2: *const Type,
    args_3: *const [i8; 22],
    args_4: *const Type,
) {
    rt::ok!(Message_i8_array_ref_6165(ret, torque_message_kind::kError, args, args_2, args_3, args_4));
}

pub unsafe fn Error_i8_array_ref_3780(
    ret: *mut MessageBuilder,
    args: *const [i8; 21],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 49],
) {
    Message_i8_array_ref_800f(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_d33a4(ret: *mut MessageBuilder, args: *const [i8; 21]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_d2334(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_28dd(
    ret: *mut MessageBuilder,
    args: *const [i8; 22],
    args_2: *mut *const i8,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 43],
) {
    Message_i8_array_ref_c78c(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_ece4(
    ret: *mut MessageBuilder,
    args: *const [i8; 22],
    args_2: *const string,
    args_3: *const [i8; 15],
    args_4: *mut string,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_8fc4(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_5592(
    ret: *mut MessageBuilder,
    args: *const [i8; 22],
    args_2: *const string,
    args_3: *const [i8; 29],
) {
    Message_i8_array_ref_1a19(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_0eab(
    ret: *mut MessageBuilder,
    args: *const [i8; 22],
    args_2: *mut usize,
    args_3: *const [i8; 18],
    args_4: *mut usize,
    args_5: *const [i8; 12],
) {
    Message_i8_array_ref_981f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn torque_Error_i8_array_ref_string_i8_array_ref_string_ref_80_102a0(
    ret: *mut MessageBuilder,
    args: *const [i8; 23],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_78a4f(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_00137(ret: *mut MessageBuilder, args: *const [i8; 23]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_0eea7(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_d659(
    ret: *mut MessageBuilder,
    args: *const [i8; 24],
    args_2: *mut *const i8,
    args_3: *const [i8; 2],
    args_4: *const string,
) {
    Message_i8_array_ref_df99(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_e504(
    ret: *mut MessageBuilder,
    args: *const [i8; 24],
    args_2: *mut *const i8,
    args_3: *const [i8; 2],
    args_4: *const QualifiedName,
) {
    Message_i8_array_ref_3714(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_ee55(
    ret: *mut MessageBuilder,
    args: *const [i8; 24],
    args_2: *const string,
    args_3: *const [i8; 36],
) {
    Message_i8_array_ref_86ff(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_cad3(
    ret: *mut MessageBuilder,
    args: *const [i8; 24],
    args_2: *const string,
    args_3: *const [i8; 58],
    args_4: *mut SourcePosition,
) {
    Message_i8_array_ref_e702(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_c2ad5(
    ret: *mut MessageBuilder,
    args: *const [i8; 24],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_8589c(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_string_i8_array_ref_string_ref_80_ab818(
    ret: *mut MessageBuilder,
    args: *const [i8; 24],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_478a9(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_99ba4(ret: *mut MessageBuilder, args: *const [i8; 24]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_e4446(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_Macro_ref(ret: *mut MessageBuilder, args: *const [i8; 25], args_2: *const Macro) {
    rt::ok!(Message_i8_array_ref_Macro_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn Error_i8_array_ref_025a(
    ret: *mut MessageBuilder,
    args: *const [i8; 25],
    args_2: *mut string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 11],
    args_6: *const string,
    args_7: *const [i8; 27],
    args_8: *mut string,
) {
    Message_i8_array_ref_06d4(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn Error_i8_array_ref_05e5(
    ret: *mut MessageBuilder,
    args: *const [i8; 25],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 28],
) {
    Message_i8_array_ref_7c21(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_fc58(
    ret: *mut MessageBuilder,
    args: *const [i8; 26],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 27],
    args_6: *mut string,
) {
    Message_i8_array_ref_f37b(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_4ba2c(
    ret: *mut MessageBuilder,
    args: *const [i8; 26],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_4b90c(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn Error_i8_array_ref_8bb9(
    ret: *mut MessageBuilder,
    args: *const [i8; 26],
    args_2: *mut string,
    args_3: *const [i8; 45],
) {
    Message_i8_array_ref_e891(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_3390(
    ret: *mut MessageBuilder,
    args: *const [i8; 27],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 15],
    args_6: *mut SourcePosition,
) {
    rt::ok!(Message_i8_array_ref_466c(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6));
}

pub unsafe fn Error_i8_array_ref_185b(
    ret: *mut MessageBuilder,
    args: *const [i8; 27],
    args_2: *const string,
    args_3: *const [i8; 36],
) {
    Message_i8_array_ref_bda6(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_83e3a(ret: *mut MessageBuilder, args: *const [i8; 27]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_f6044(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_53ad9(
    ret: *mut MessageBuilder,
    args: *const [i8; 28],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_2504e(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_be3cf(
    ret: *mut MessageBuilder,
    args: *const [i8; 28],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_d4a3d(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_2d451(ret: *mut MessageBuilder, args: *const [i8; 28]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_bbcfd(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_28517(
    ret: *mut MessageBuilder,
    args: *const [i8; 29],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_1b69b(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_2adfe(ret: *mut MessageBuilder, args: *const [i8; 29]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_ae861(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_3898(
    ret: *mut MessageBuilder,
    args: *const [i8; 2],
    args_2: *mut string,
    args_3: *const [i8; 34],
) {
    Message_i8_array_ref_ffe2(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_2f9ee(
    ret: *mut MessageBuilder,
    args: *const [i8; 30],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_01892(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_0e351(ret: *mut MessageBuilder, args: *const [i8; 30]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_fc2c4(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_daab0(
    ret: *mut MessageBuilder,
    args: *const [i8; 31],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_8eb9e(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_13129(ret: *mut MessageBuilder, args: *const [i8; 31]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_76a39(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_dea4(
    ret: *mut MessageBuilder,
    args: *const [i8; 32],
    args_2: *const string,
    args_3: *const [i8; 94],
) {
    Message_i8_array_ref_be87(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_e431(
    ret: *mut MessageBuilder,
    args: *const [i8; 32],
    args_2: *const Type,
    args_3: *const [i8; 12],
    args_4: *const Type,
) {
    rt::ok!(Message_i8_array_ref_7860(ret, torque_message_kind::kError, args, args_2, args_3, args_4));
}

pub unsafe fn Error_i8_array_ref_5ceb(
    ret: *mut MessageBuilder,
    args: *const [i8; 32],
    args_2: *mut i32,
    args_3: *const [i8; 5],
    args_4: *const string,
) {
    Message_i8_array_ref_277f(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_c15c6(ret: *mut MessageBuilder, args: *const [i8; 32]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_e866d(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_e44b6(
    ret: *mut MessageBuilder,
    args: *const [i8; 33],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_64abc(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_63970(ret: *mut MessageBuilder, args: *const [i8; 33]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_0999b(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_3718(
    ret: *mut MessageBuilder,
    args: *const [i8; 34],
    args_2: *const string,
    args_3: *const [i8; 2],
) {
    Message_i8_array_ref_a8f9(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_0079f(
    ret: *mut MessageBuilder,
    args: *const [i8; 35],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_c6a81(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_4d246(ret: *mut MessageBuilder, args: *const [i8; 35]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_9b25c(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_a0c8(
    ret: *mut MessageBuilder,
    args: *const [i8; 36],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_9411(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn Error_i8_array_ref_9856(
    ret: *mut MessageBuilder,
    args: *const [i8; 36],
    args_2: *const Type,
    args_3: *const [i8; 29],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_eb09(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_b1e46(ret: *mut MessageBuilder, args: *const [i8; 36]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_871b5(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_d8a9e(
    ret: *mut MessageBuilder,
    args: *const [i8; 37],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_7de61(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn Error_i8_array_ref_19b6(
    ret: *mut MessageBuilder,
    args: *const [i8; 37],
    args_2: *mut AggregateType,
    args_3: *const [i8; 20],
    args_4: *const Type,
) {
    rt::ok!(Message_i8_array_ref_55ed(ret, torque_message_kind::kError, args, args_2, args_3, args_4));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_18ce5(ret: *mut MessageBuilder, args: *const [i8; 37]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_bf32c(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_67eb2(
    ret: *mut MessageBuilder,
    args: *const [i8; 38],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_01b9f(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_8a6f8(
    ret: *mut MessageBuilder,
    args: *const [i8; 38],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_53697(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_80_7ad13(
    ret: *mut MessageBuilder,
    args: *const [i8; 38],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    torque_Message_i8_array_ref_string_i8_array_ref_Kind_i8_array_ref_string_ref_i8_array_ref_75_704ed(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_2098d(ret: *mut MessageBuilder, args: *const [i8; 38]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_afb89(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_db0d(
    ret: *mut MessageBuilder,
    args: *const [i8; 39],
    args_2: *const BuiltinPointerType,
    args_3: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_49b5(ret, torque_message_kind::kError, args, args_2, args_3));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_9383d(ret: *mut MessageBuilder, args: *const [i8; 39]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_bd1fa(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_babc7(ret: *mut MessageBuilder, args: *const [i8; 40]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_d3c54(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_67d7c(ret: *mut MessageBuilder, args: *const [i8; 41]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_b9959(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_0d7e(
    ret: *mut MessageBuilder,
    args: *const [i8; 42],
    args_2: *const string,
    args_3: *const [i8; 2],
) {
    Message_i8_array_ref_281a(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_d3c6(
    ret: *mut MessageBuilder,
    args: *const [i8; 42],
    args_2: *mut string,
    args_3: *const [i8; 33],
    args_4: *mut string,
) {
    Message_i8_array_ref_5719(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_6497d(ret: *mut MessageBuilder, args: *const [i8; 42]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_7fd88(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_a652(
    ret: *mut MessageBuilder,
    args: *const [i8; 43],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
) {
    Message_i8_array_ref_2662(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_92692(
    ret: *mut MessageBuilder,
    args: *const [i8; 43],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_ee23f(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn Error_i8_array_ref_64de(
    ret: *mut MessageBuilder,
    args: *const [i8; 43],
    args_2: *const Type,
    args_3: *const [i8; 9],
) {
    rt::ok!(Message_i8_array_ref_fe81(ret, torque_message_kind::kError, args, args_2, args_3));
}

pub unsafe fn Error_i8_array_ref_bce2(
    ret: *mut MessageBuilder,
    args: *const [i8; 43],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 18],
    args_4: *const string,
) {
    Message_i8_array_ref_76c3(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_a81d1(ret: *mut MessageBuilder, args: *const [i8; 43]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_0ea33(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_fa46(
    ret: *mut MessageBuilder,
    args: *const [i8; 44],
    args_2: *mut string,
    args_3: *const [i8; 22],
    args_4: *mut string,
    args_5: *const [i8; 3],
) {
    Message_i8_array_ref_911f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn torque_Error_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_80_5590a(
    ret: *mut MessageBuilder,
    args: *const [i8; 44],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    torque_Message_i8_array_ref_string_i8_array_ref_Kind_i8_array_ref_string_ref_i8_array_ref_75_8d88c(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_bcb87(ret: *mut MessageBuilder, args: *const [i8; 44]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_55e4b(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_58f7(
    ret: *mut MessageBuilder,
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_aeeb(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7
    ));
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_d2bfa(
    ret: *mut MessageBuilder,
    args: *const [i8; 45],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_a9bc8(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_fe044(ret: *mut MessageBuilder, args: *const [i8; 45]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_f4500(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_Identifier_ptr_ref(
    ret: *mut MessageBuilder,
    args: *const [i8; 46],
    args_2: *mut *mut Identifier,
) {
    Message_i8_array_ref_Identifier_ptr_ref(ret, torque_message_kind::kError, args, args_2);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_401d0(ret: *mut MessageBuilder, args: *const [i8; 46]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_d6656(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_09a78(ret: *mut MessageBuilder, args: *const [i8; 47]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_1666d(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_ccf2a(
    ret: *mut MessageBuilder,
    args: *const [i8; 48],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_e9ece(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_7a13c(
    ret: *mut MessageBuilder,
    args: *const [i8; 48],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_70eb4(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_f7079(ret: *mut MessageBuilder, args: *const [i8; 48]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_92c75(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_AbstractType_ref(
    ret: *mut MessageBuilder,
    args: *const [i8; 49],
    args_2: *const AbstractType,
) {
    rt::ok!(Message_i8_array_ref_AbstractType_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_3fe3b(ret: *mut MessageBuilder, args: *const [i8; 49]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_ef6e0(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_a27d3(
    ret: *mut MessageBuilder,
    args: *const [i8; 50],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_a7f97(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_940e1(ret: *mut MessageBuilder, args: *const [i8; 50]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_adcf4(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_a0b68(ret: *mut MessageBuilder, args: *const [i8; 51]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_521e2(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_0d750(ret: *mut MessageBuilder, args: *const [i8; 52]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_e33db(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_d1fee(ret: *mut MessageBuilder, args: *const [i8; 53]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_0c3b6(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_46ce6(ret: *mut MessageBuilder, args: *const [i8; 54]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_a8836(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_869c(
    ret: *mut MessageBuilder,
    args: *const [i8; 55],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 32],
    args_6: *const string,
) {
    Message_i8_array_ref_f950(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_25414(ret: *mut MessageBuilder, args: *const [i8; 55]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_9cc02(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_5745(
    ret: *mut MessageBuilder,
    args: *const [i8; 56],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 32],
    args_6: *const string,
) {
    Message_i8_array_ref_0444(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_62b7e(ret: *mut MessageBuilder, args: *const [i8; 56]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_4d3cf(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_4f065(ret: *mut MessageBuilder, args: *const [i8; 57]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_dfbd0(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_14618(ret: *mut MessageBuilder, args: *const [i8; 58]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_cf9e8(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_1cbd(
    ret: *mut MessageBuilder,
    args: *const [i8; 59],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 11],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_9be2(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_7c798(ret: *mut MessageBuilder, args: *const [i8; 59]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_effbd(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_280f(
    ret: *mut MessageBuilder,
    args: *const [i8; 60],
    args_2: *mut usize,
    args_3: *const [i8; 8],
    args_4: *mut usize,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_9214(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_0ae3a(ret: *mut MessageBuilder, args: *const [i8; 60]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_d302c(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_aa7f9(ret: *mut MessageBuilder, args: *const [i8; 61]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_a2577(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_1c13a(ret: *mut MessageBuilder, args: *const [i8; 62]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_1f247(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_27a71(
    ret: *mut MessageBuilder,
    args: *const [i8; 63],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_974da(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_3c2c1(ret: *mut MessageBuilder, args: *const [i8; 63]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_55240(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_6b3f(
    ret: *mut MessageBuilder,
    args: *const [i8; 64],
    args_2: *const string,
    args_3: *const [i8; 15],
    args_4: *mut ListPrintAdaptor_vector_const_Type_ptr_Lambda,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::ok!(Message_i8_array_ref_9e26(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6));
}

pub unsafe fn torque_Error_i8_array_ref_string_i8_array_ref_string_ref_80_b26bd(
    ret: *mut MessageBuilder,
    args: *const [i8; 64],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_Kind_i8_array_ref_string_ref_75_6f7ad(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_3cb60(ret: *mut MessageBuilder, args: *const [i8; 64]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_c4e76(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_6b50d(ret: *mut MessageBuilder, args: *const [i8; 65]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_7e6df(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_usize(ret: *mut MessageBuilder, args: *const [i8; 66], args_2: *mut usize) {
    Message_i8_array_ref_usize(ret, torque_message_kind::kError, args, args_2);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_39baa(ret: *mut MessageBuilder, args: *const [i8; 66]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_b22fb(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_a46cd(ret: *mut MessageBuilder, args: *const [i8; 67]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_b70ef(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_usize_ref_i8_array_ref_usize_ref_80_fffb7(
    ret: *mut MessageBuilder,
    args: *const [i8; 69],
    args_2: *mut usize,
) {
    torque_Message_i8_array_ref_usize_ref_Kind_i8_array_ref_usize_ref_75_98a03(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_522a9(ret: *mut MessageBuilder, args: *const [i8; 69]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_3e92b(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_3e59(
    ret: *mut MessageBuilder,
    args: *const [i8; 6],
    args_2: *const Type,
    args_3: *const [i8; 22],
    args_4: *const Type,
) {
    rt::ok!(Message_i8_array_ref_b718(ret, torque_message_kind::kError, args, args_2, args_3, args_4));
}

pub unsafe fn Error_i8_array_ref_d8e5(
    ret: *mut MessageBuilder,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut string,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_0ba2(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_23c5(
    ret: *mut MessageBuilder,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 54],
) {
    Message_i8_array_ref_557d(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_9010(
    ret: *mut MessageBuilder,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 6],
) {
    Message_i8_array_ref_f22d(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_dd9c(
    ret: *mut MessageBuilder,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 19],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut usize,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_53dd(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_415c(
    ret: *mut MessageBuilder,
    args: *const [i8; 6],
    args_2: *mut string,
    args_3: *const [i8; 60],
) {
    Message_i8_array_ref_0070(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_50013(
    ret: *mut MessageBuilder,
    args: *const [i8; 70],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_8a718(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_bb40d(ret: *mut MessageBuilder, args: *const [i8; 70]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_575ef(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_6f2b(
    ret: *mut MessageBuilder,
    args: *const [i8; 72],
    args_2: *const Type,
    args_3: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_29fb(ret, torque_message_kind::kError, args, args_2, args_3));
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_687d9(
    ret: *mut MessageBuilder,
    args: *const [i8; 72],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_7f491(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_4bb47(ret: *mut MessageBuilder, args: *const [i8; 73]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_2d148(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_9a1ee(
    ret: *mut MessageBuilder,
    args: *const [i8; 74],
    args_2: *const Type,
) {
    rt::ok!(torque_Message_i8_array_ref_Type_ref_Kind_i8_array_ref_Type_ref_75_d60d0(
        ret,
        torque_message_kind::kError,
        args,
        args_2
    ));
}

pub unsafe fn Error_i8_array_ref_81bb(
    ret: *mut MessageBuilder,
    args: *const [i8; 74],
    args_2: *mut string,
    args_3: *const [i8; 10],
) {
    Message_i8_array_ref_5926(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_9872c(ret: *mut MessageBuilder, args: *const [i8; 74]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_63f20(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_4779a(ret: *mut MessageBuilder, args: *const [i8; 75]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_11452(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_usize_ref_i8_array_ref_usize_ref_80_13e8b(
    ret: *mut MessageBuilder,
    args: *const [i8; 79],
    args_2: *mut usize,
) {
    torque_Message_i8_array_ref_usize_ref_Kind_i8_array_ref_usize_ref_75_c33a3(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn Error_i8_array_ref_903d(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 10],
    args_4: *const string,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 10],
    args_8: *mut string,
    args_9: *const [i8; 11],
) {
    Message_i8_array_ref_477c(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
    );
}

pub unsafe fn Error_i8_array_ref_2b81(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 115],
) {
    Message_i8_array_ref_01e9(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_0a74(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *mut ResidueClass,
    args_5: *const [i8; 9],
    args_6: *mut usize,
    args_7: *const [i8; 15],
) {
    Message_i8_array_ref_8364(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_ccbc(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut usize,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_df9f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_04a9(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *mut string,
    args_5: *const [i8; 27],
    args_6: *mut string,
    args_7: *const [i8; 2],
) {
    Message_i8_array_ref_3529(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_71c6(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *const string,
    args_5: *const [i8; 50],
) {
    Message_i8_array_ref_a634(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_ca6e(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *mut usize,
    args_5: *const [i8; 16],
    args_6: *mut usize,
) {
    Message_i8_array_ref_c585(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_b246(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *mut usize,
    args_5: *const [i8; 27],
    args_6: *mut usize,
) {
    Message_i8_array_ref_76a5(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_cdf8(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 17],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut string,
    args_7: *const [i8; 19],
    args_8: *const string,
) {
    Message_i8_array_ref_1a39(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn Error_i8_array_ref_396b(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 18],
    args_4: *mut usize,
    args_5: *const [i8; 23],
    args_6: *mut usize,
) {
    Message_i8_array_ref_eabf(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_109e(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 18],
    args_4: *mut usize,
    args_5: *const [i8; 50],
    args_6: *mut usize,
    args_7: *const [i8; 10],
) {
    Message_i8_array_ref_4f4d(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_b0cc(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *mut *const i8,
    args_5: *const [i8; 9],
    args_6: *mut string,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_cb65(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_2433(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *mut usize,
    args_5: *const [i8; 25],
    args_6: *mut usize,
) {
    Message_i8_array_ref_6c9e(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_db8e(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
    args_5: *const [i8; 18],
    args_6: *const string,
) {
    Message_i8_array_ref_e08f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_4133(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *mut string_view,
    args_5: *const [i8; 10],
    args_6: *mut string_view,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_a417(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_b1d8(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 23],
    args_4: *const string,
    args_5: *const [i8; 18],
) {
    Message_i8_array_ref_37ff(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_1ee2(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 30],
    args_4: *const string,
    args_5: *const [i8; 15],
    args_6: *const string,
) {
    Message_i8_array_ref_bca0(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_5d56(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 10],
    args_6: *mut *const i8,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_3f17(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_6268(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut string_view,
    args_5: *const [i8; 38],
    args_6: *const Type,
    args_7: *const [i8; 5],
    args_8: *mut string_view,
) {
    rt::ok!(Message_i8_array_ref_3daa(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8
    ));
}

pub unsafe fn Error_i8_array_ref_8cac(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 42],
    args_4: *const string,
) {
    Message_i8_array_ref_8d09(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_5bd3(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 43],
    args_4: *mut bool,
    args_5: *const [i8; 15],
    args_6: *const bool,
    args_7: *const [i8; 2],
) {
    Message_i8_array_ref_382a(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_687c(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 57],
    args_4: *mut vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_8c5d(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_f1b7(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 58],
) {
    Message_i8_array_ref_d22f(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_3226(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 65],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut usize,
    args_7: *const [i8; 13],
    args_8: *mut usize,
    args_9: *const [i8; 5],
    args_10: *mut usize,
) {
    Message_i8_array_ref_0401(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
    );
}

pub unsafe fn Error_i8_array_ref_d07a(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut string,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_c8f0(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_9ac6(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 13],
) {
    Message_i8_array_ref_83e6(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_b584(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 6],
) {
    Message_i8_array_ref_eab0(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_f9e6(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 29],
) {
    Message_i8_array_ref_5ba5(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_4ab4(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 32],
) {
    Message_i8_array_ref_6e0a(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_a8cc(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 38],
) {
    Message_i8_array_ref_6023(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_8c35(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 3],
    args_4: *mut usize,
    args_5: *const [i8; 18],
    args_6: *mut usize,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_8acd(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_57c6(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 52],
) {
    Message_i8_array_ref_4d78(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_24b5(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 6],
    args_4: *mut usize,
    args_5: *const [i8; 18],
    args_6: *mut usize,
    args_7: *const [i8; 12],
) {
    Message_i8_array_ref_8404(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_ca7b(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 6],
    args_4: *mut usize,
    args_5: *const [i8; 33],
) {
    Message_i8_array_ref_2113(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn torque_Error_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_80_18e9e(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut string,
    args_3: *const [i8; 38],
) {
    torque_Message_i8_array_ref_string_i8_array_ref_Kind_i8_array_ref_string_ref_i8_array_ref_75_778ba(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_eb001(ret: *mut MessageBuilder, args: *const [i8; 83]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_52fcf(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_const_string(ret: *mut MessageBuilder, args: *const [i8; 84], args_2: *const string) {
    Message_i8_array_ref_const_string(ret, torque_message_kind::kError, args, args_2);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_b5359(ret: *mut MessageBuilder, args: *const [i8; 84]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_7d213(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_20320(ret: *mut MessageBuilder, args: *const [i8; 85]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_4aa35(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_a98b1(
    ret: *mut MessageBuilder,
    args: *const [i8; 86],
    args_2: *const string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_b73b0(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
    );
}

pub unsafe fn Error_i8_array_ref_ea4e(
    ret: *mut MessageBuilder,
    args: *const [i8; 8],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    Message_i8_array_ref_4f97(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_c334(
    ret: *mut MessageBuilder,
    args: *const [i8; 8],
    args_2: *mut string,
    args_3: *const [i8; 56],
) {
    Message_i8_array_ref_f59d(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_6f4a(
    ret: *mut MessageBuilder,
    args: *const [i8; 8],
    args_2: *mut string,
    args_3: *const [i8; 63],
) {
    Message_i8_array_ref_ef82(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_bc2b4(ret: *mut MessageBuilder, args: *const [i8; 90]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_0472b(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_f4869(ret: *mut MessageBuilder, args: *const [i8; 92]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_ca379(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_6b86e(ret: *mut MessageBuilder, args: *const [i8; 93]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_55c66(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_i8_array_ref_80_55bb0(ret: *mut MessageBuilder, args: *const [i8; 96]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_116a7(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_i8_array_ref_f7fb(
    ret: *mut MessageBuilder,
    args: *const [i8; 9],
    args_2: *const string,
    args_3: *const [i8; 28],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_caf8(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_96dd(
    ret: *mut MessageBuilder,
    args: *const [i8; 9],
    args_2: *const Type,
    args_3: *const [i8; 15],
) {
    rt::ok!(Message_i8_array_ref_e7bf(ret, torque_message_kind::kError, args, args_2, args_3));
}

pub unsafe fn Error_i8_array_ref_1f99(
    ret: *mut MessageBuilder,
    args: *const [i8; 9],
    args_2: *mut string,
    args_3: *const [i8; 60],
    args_4: *const Type,
    args_5: *const [i8; 15],
    args_6: *mut *mut Identifier,
    args_7: *const [i8; 176],
) {
    rt::ok!(Message_i8_array_ref_5104(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7
    ));
}

pub unsafe fn Error_i8_ptr_ref_f894(
    ret: *mut MessageBuilder,
    args: *mut *const i8,
    args_2: *const [i8; 37],
    args_3: *mut *const i8,
    args_4: *const [i8; 12],
) {
    Message_i8_ptr_ref_cabc(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_ClassType_ref_i8_array_ref(
    ret: *mut MessageBuilder,
    args: *const ClassType,
    args_2: *const [i8; 54],
) {
    rt::ok!(Message_ClassType_ref_i8_array_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn Error_Type_ref_i8_array_ref(ret: *mut MessageBuilder, args: *const Type, args_2: *const [i8; 55]) {
    rt::ok!(Message_Type_ref_i8_array_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn Error_string_ref_dca7(
    ret: *mut MessageBuilder,
    args: *mut string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 35],
    args_5: *const string,
    args_6: *const [i8; 17],
) {
    Message_string_ref_aa8c(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_string_ref_4487(
    ret: *mut MessageBuilder,
    args: *mut string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 35],
    args_5: *const string,
    args_6: *const [i8; 45],
    args_7: *const string,
    args_8: *const [i8; 2],
) {
    Message_string_ref_086a(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn Error_string_ref(ret: *mut MessageBuilder, args: *mut string) {
    Message_string_ref(ret, torque_message_kind::kError, args);
}

pub unsafe fn Error_string(ret: *mut MessageBuilder, args: *mut string) {
    Message_string(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Lint_i8_array_ref_i8_array_ref_84_2b12d(ret: *mut MessageBuilder, args: *const [i8; 107]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_a5ace(ret, torque_message_kind::kLint, args);
}

pub unsafe fn Lint_i8_array_ref_3734(
    ret: *mut MessageBuilder,
    args: *const [i8; 12],
    args_2: *mut string,
    args_3: *mut *const i8,
) {
    Message_i8_array_ref_694e(ret, torque_message_kind::kLint, args, args_2, args_3);
}

pub unsafe fn torque_Lint_i8_array_ref_string_ref_i8_array_ref_string_ref_84_2ea2b(
    ret: *mut MessageBuilder,
    args: *const [i8; 22],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_27839(
        ret,
        torque_message_kind::kLint,
        args,
        args_2,
    );
}

pub unsafe fn torque_Lint_i8_array_ref_string_ref_i8_array_ref_string_ref_84_bd279(
    ret: *mut MessageBuilder,
    args: *const [i8; 41],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_d60e7(
        ret,
        torque_message_kind::kLint,
        args,
        args_2,
    );
}

pub unsafe fn torque_Lint_i8_array_ref_string_ref_i8_array_ref_string_ref_84_2ee3f(
    ret: *mut MessageBuilder,
    args: *const [i8; 42],
    args_2: *mut string,
) {
    torque_Message_i8_array_ref_string_ref_Kind_i8_array_ref_string_ref_75_d7fe3(
        ret,
        torque_message_kind::kLint,
        args,
        args_2,
    );
}

pub unsafe fn torque_Lint_i8_array_ref_i8_array_ref_84_2fc9b(ret: *mut MessageBuilder, args: *const [i8; 48]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_92c75(ret, torque_message_kind::kLint, args);
}

pub unsafe fn torque_Lint_i8_array_ref_i8_array_ref_84_aac68(ret: *mut MessageBuilder, args: *const [i8; 72]) {
    torque_Message_i8_array_ref_Kind_i8_array_ref_75_fcef7(ret, torque_message_kind::kLint, args);
}

pub unsafe fn Lint_i8_array_ref_87a3(
    ret: *mut MessageBuilder,
    args: *const [i8; 8],
    args_2: *const string,
    args_3: *const [i8; 17],
) {
    Message_i8_array_ref_005c(ret, torque_message_kind::kLint, args, args_2, args_3);
}

pub unsafe fn Lint_string_ref_ec03(
    ret: *mut MessageBuilder,
    args: *const string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 20],
    args_5: *const string,
    args_6: *const [i8; 21],
) {
    Message_string_ref_b7f3(ret, torque_message_kind::kLint, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Lint_string_3e02(
    ret: *mut MessageBuilder,
    args: *mut string,
    args_2: *const [i8; 2],
    args_3: *const string,
    args_4: *const [i8; 54],
) {
    Message_string_dbbb(ret, torque_message_kind::kLint, args, args_2, args_3, args_4);
}

pub unsafe fn Lint_string_ebb1(
    ret: *mut MessageBuilder,
    args: *mut string,
    args_2: *const [i8; 2],
    args_3: *const string,
    args_4: *const [i8; 57],
) {
    Message_string_f1eb(ret, torque_message_kind::kLint, args, args_2, args_3, args_4);
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_6ad30(args: *const [i8; 107]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_4892d(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_c4516(args: *const [i8; 109]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_543bd(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_05cf(
    args: *const [i8; 10],
    args_2: *const string,
    args_3: *const [i8; 11],
    args_4: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_86a8(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_1b08(
    args: *const [i8; 10],
    args_2: *mut usize,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 8],
    args_6: *mut usize,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_4e72(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_7dc0c(
    args: *const [i8; 111],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_39f63(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_30570(
    args: *const [i8; 115],
    args_2: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_i8_array_ref_string_ref_80_0d36c(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_f983b(
    args: *const [i8; 116],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_ef3fd(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_c6b9(
    args: *const [i8; 11],
    args_2: *mut isize,
    args_3: *const [i8; 17],
    args_4: *const Type,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_99e4(t_1.p(), args, args_2, args_3, args_4, args_5, args_6));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_141ed(
    args: *const [i8; 131],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_b82a3(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_2374b(args: *const [i8; 131]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_8989f(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_67e4(
    args: *const [i8; 13],
    args_2: *mut *const i8,
    args_3: *const [i8; 8],
    args_4: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_200e(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_7c34(
    args: *const [i8; 13],
    args_2: *mut *const i8,
    args_3: *const [i8; 8],
    args_4: *const QualifiedName,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_4063(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_fc27(
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *const *const i8,
    args_5: *const [i8; 2],
    args_6: *mut usize,
    args_7: *const [i8; 22],
    args_8: *const usize,
    args_9: *const [i8; 58],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_9dfb(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_763a(
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 21],
    args_4: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_840a(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_fb14(args: *const [i8; 13], args_2: *const string, args_3: *const [i8; 21]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_ced7(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_2600(args: *const [i8; 13], args_2: *const string, args_3: *const [i8; 28]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_82d9(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_8f2d(
    args: *const [i8; 13],
    args_2: *const string,
    args_3: *const [i8; 40],
    args_4: *const i32,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_1433(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_9b26(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *const string,
    args_5: *const [i8; 21],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_e88b(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_d1b0(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 12],
    args_4: *const string,
    args_5: *const [i8; 22],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_cc2b(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_2e55(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 48],
    args_6: *mut string,
    args_7: *const [i8; 21],
    args_8: *mut string,
    args_9: *const string,
    args_10: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_c81d(
                t_1.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_5cbd(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const string,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 26],
    args_8: *const string,
    args_9: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_cddb(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_10d1(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 16],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_0b79(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_d68e(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 19],
    args_4: *const string,
    args_5: *const [i8; 25],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_a393(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_f54f(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_7eaf(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_4dd3(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 22],
    args_4: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_bd10(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_15ac(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 22]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_2364(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_e669(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 23]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_2c9c(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_35ca(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 25],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_d8ae(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_fc6a(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 25]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_5e20(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_1465(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 26]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_64ca(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_9c23(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 27]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_47c3(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_4a30(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 28]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_e205(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_9a0b(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 29]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_7f8f(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_b68d(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 2],
    args_4: *const string,
    args_5: *const [i8; 27],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_c187(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_fb9a(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 30]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_b7f8(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_dab9(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 32]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_b3ab(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_3269(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 33]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_33de(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_7ab3(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 36]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_0b1c(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_93bd(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 33],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_e1b6(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_0290(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_3e40(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_7e6d(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 21],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_f9e9(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_1a4f(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 40]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_623b(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_1e44(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 46]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_7e35(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_9a15(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 4],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_12c0(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_02bb(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 52]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_0611(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_daca(args: *const [i8; 14], args_2: *const string, args_3: *const [i8; 53]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_c4b7(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_9082(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 18],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_2552(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_3e1e(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 19],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_b62f(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_5c99(
    args: *const [i8; 14],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const string,
    args_5: *const [i8; 32],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_7de2(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_5891(
    args: *const [i8; 14],
    args_2: *const QualifiedName,
    args_3: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_7545(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_8e42(
    args: *const [i8; 15],
    args_2: *const Type,
    args_3: *const [i8; 12],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_6df3(t_1.p(), args, args_2, args_3, args_4));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_ee7d(
    args: *const [i8; 15],
    args_2: *mut string,
    args_3: *const [i8; 27],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_dd1c(t_1.p(), args, args_2, args_3, args_4, args_5));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_53c1(args: *const [i8; 16], args_2: *const Type, args_3: *const [i8; 13]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_20c8(t_1.p(), args, args_2, args_3));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_1bf5(args: *const [i8; 17], args_2: *const string, args_3: *const [i8; 21]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_d595(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_dd97(args: *const [i8; 17], args_2: *const string, args_3: *const [i8; 62]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_7b2d(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_f9f8(
    args: *const [i8; 17],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 22],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_d805(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_3c1d7(args: *const [i8; 17]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_48040(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_082e(
    args: *const [i8; 18],
    args_2: *const string,
    args_3: *const [i8; 8],
    args_4: *const i8,
    args_5: *mut *mut Scope,
    args_6: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_6184(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_8738(
    args: *const [i8; 18],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_fb40(t_1.p(), args, args_2, args_3, args_4));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_20b0e(
    args: *const [i8; 19],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_250f7(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_d404(
    args: *const [i8; 21],
    args_2: *const Type,
    args_3: *const [i8; 22],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_15df(t_1.p(), args, args_2, args_3, args_4));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_4f984(args: *const [i8; 21]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_d33a4(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_d26d(
    args: *const [i8; 22],
    args_2: *mut *const i8,
    args_3: *const [i8; 3],
    args_4: *const string,
    args_5: *const [i8; 43],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_28dd(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_ccb7(
    args: *const [i8; 22],
    args_2: *mut usize,
    args_3: *const [i8; 18],
    args_4: *mut usize,
    args_5: *const [i8; 12],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_0eab(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_6abc8(
    args: *const [i8; 23],
    args_2: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_i8_array_ref_string_ref_80_102a0(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_800bb(args: *const [i8; 23]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_00137(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_63bb(
    args: *const [i8; 24],
    args_2: *mut *const i8,
    args_3: *const [i8; 2],
    args_4: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_d659(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_0023(
    args: *const [i8; 24],
    args_2: *mut *const i8,
    args_3: *const [i8; 2],
    args_4: *const QualifiedName,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_e504(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_8383(args: *const [i8; 24], args_2: *const string, args_3: *const [i8; 36]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_ee55(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_95f3(
    args: *const [i8; 24],
    args_2: *const string,
    args_3: *const [i8; 58],
    args_4: *mut SourcePosition,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_cad3(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_92022(
    args: *const [i8; 24],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_c2ad5(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_1a318(args: *const [i8; 24]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_99ba4(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_Macro_ref(args: *const [i8; 25], args_2: *const Macro) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_Macro_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_cb4a(
    args: *const [i8; 25],
    args_2: *mut string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 11],
    args_6: *const string,
    args_7: *const [i8; 27],
    args_8: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_025a(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_fcc7(
    args: *const [i8; 26],
    args_2: *const string,
    args_3: *const [i8; 6],
    args_4: *const string,
    args_5: *const [i8; 27],
    args_6: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_fc58(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_79859(
    args: *const [i8; 26],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_4ba2c(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_78d3(args: *const [i8; 26], args_2: *mut string, args_3: *const [i8; 45]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_8bb9(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_66da(
    args: *const [i8; 27],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 15],
    args_6: *mut SourcePosition,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_3390(t_1.p(), args, args_2, args_3, args_4, args_5, args_6));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_f7f8(args: *const [i8; 27], args_2: *const string, args_3: *const [i8; 36]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_185b(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_c1b5f(args: *const [i8; 27]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_83e3a(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_4c457(
    args: *const [i8; 28],
    args_2: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_be3cf(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_3c866(
    args: *const [i8; 29],
    args_2: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_28517(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_feafb(args: *const [i8; 29]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_2adfe(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_60128(
    args: *const [i8; 30],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_2f9ee(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_bfce3(args: *const [i8; 30]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_0e351(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_af42e(
    args: *const [i8; 31],
    args_2: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_daab0(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_9e329(args: *const [i8; 31]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_13129(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_c0bf(
    args: *const [i8; 32],
    args_2: *const Type,
    args_3: *const [i8; 12],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_e431(t_1.p(), args, args_2, args_3, args_4));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_99680(args: *const [i8; 32]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_c15c6(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_eadb9(
    args: *const [i8; 33],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_e44b6(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_57db1(args: *const [i8; 33]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_63970(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_beed(args: *const [i8; 34], args_2: *const string, args_3: *const [i8; 2]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_3718(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_e643f(
    args: *const [i8; 35],
    args_2: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_0079f(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_9d5df(args: *const [i8; 35]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_4d246(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_7f49(
    args: *const [i8; 36],
    args_2: *const string,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_a0c8(t_1.p(), args, args_2, args_3, args_4, args_5));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_b8671(args: *const [i8; 36]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_b1e46(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_b068(
    args: *const [i8; 37],
    args_2: *mut AggregateType,
    args_3: *const [i8; 20],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_19b6(t_1.p(), args, args_2, args_3, args_4));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_6c044(
    args: *const [i8; 38],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_67eb2(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_95_2e69d(
    args: *const [i8; 38],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_80_7ad13(
                t_1.p(),
                args,
                args_2,
                args_3,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_b411e(args: *const [i8; 38]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_2098d(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_61e3(
    args: *const [i8; 39],
    args_2: *const BuiltinPointerType,
    args_3: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_db0d(t_1.p(), args, args_2, args_3));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_9b3e9(args: *const [i8; 39]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_9383d(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_ad178(args: *const [i8; 40]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_babc7(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_5fe0b(args: *const [i8; 41]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_67d7c(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_938d(args: *const [i8; 42], args_2: *const string, args_3: *const [i8; 2]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_0d7e(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_a0d5(
    args: *const [i8; 42],
    args_2: *mut string,
    args_3: *const [i8; 33],
    args_4: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_d3c6(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_8d569(args: *const [i8; 42]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_6497d(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_95160(
    args: *const [i8; 43],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_92692(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_f581(args: *const [i8; 43], args_2: *const Type, args_3: *const [i8; 9]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_64de(t_1.p(), args, args_2, args_3));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_7f9b(
    args: *const [i8; 43],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 18],
    args_4: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_bce2(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_db34d(args: *const [i8; 43]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_a81d1(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_95_ed6c6(
    args: *const [i8; 44],
    args_2: *mut string,
    args_3: *const [i8; 41],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_i8_array_ref_i8_array_ref_string_ref_i8_array_ref_80_5590a(
                t_1.p(),
                args,
                args_2,
                args_3,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_0de66(args: *const [i8; 44]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_bcb87(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_a16c(
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_58f7(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_23373(
    args: *const [i8; 45],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_d2bfa(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_Identifier_ptr_ref(args: *const [i8; 46], args_2: *mut *mut Identifier) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_Identifier_ptr_ref(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_8adac(args: *const [i8; 46]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_401d0(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_ca03d(args: *const [i8; 47]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_09a78(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_8011b(
    args: *const [i8; 48],
    args_2: *const string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_ccf2a(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_29a04(
    args: *const [i8; 48],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_7a13c(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_44917(args: *const [i8; 48]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_f7079(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_AbstractType_ref(args: *const [i8; 49], args_2: *const AbstractType) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_AbstractType_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_dd1ac(args: *const [i8; 49]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_3fe3b(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_15ea6(args: *const [i8; 50]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_940e1(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae(args: *const [i8; 51]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_a0b68(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_79d31(args: *const [i8; 53]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_d1fee(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_6771a(args: *const [i8; 54]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_46ce6(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_83fca(args: *const [i8; 55]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_25414(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_7c001(args: *const [i8; 56]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_62b7e(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_38e02(args: *const [i8; 57]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_4f065(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_afacd(args: *const [i8; 58]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_14618(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_de191(args: *const [i8; 59]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_7c798(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_540f(
    args: *const [i8; 60],
    args_2: *mut usize,
    args_3: *const [i8; 8],
    args_4: *mut usize,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_280f(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_d3c89(args: *const [i8; 61]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_aa7f9(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_c2b4e(args: *const [i8; 62]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_1c13a(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_984ff(args: *const [i8; 63]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_3c2c1(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_57833(
    args: *const [i8; 64],
    args_2: *mut string,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_i8_array_ref_string_ref_80_b26bd(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_99fc4(args: *const [i8; 64]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_3cb60(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_2c2b3(args: *const [i8; 65]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_6b50d(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_usize(args: *const [i8; 66], args_2: *mut usize) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_usize(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_65e9e(args: *const [i8; 67]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_a46cd(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_usize_ref_i8_array_ref_usize_ref_95_238d5(
    args: *const [i8; 69],
    args_2: *mut usize,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_usize_ref_i8_array_ref_usize_ref_80_fffb7(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_b4cb(
    args: *const [i8; 6],
    args_2: *const Type,
    args_3: *const [i8; 22],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_3e59(t_1.p(), args, args_2, args_3, args_4));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_44a79(
    args: *const [i8; 70],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_50013(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_5c0d1(args: *const [i8; 70]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_bb40d(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_aea4f(
    args: *const [i8; 72],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_687d9(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_024da(
    args: *const [i8; 74],
    args_2: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_9a1ee(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_235b(args: *const [i8; 74], args_2: *mut string, args_3: *const [i8; 10]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_81bb(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_57d06(args: *const [i8; 74]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_9872c(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_usize_ref_i8_array_ref_usize_ref_95_d0308(
    args: *const [i8; 79],
    args_2: *mut usize,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_usize_ref_i8_array_ref_usize_ref_80_13e8b(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_d0be(
    args: *const [i8; 7],
    args_2: *const string,
    args_3: *const [i8; 57],
    args_4: *mut vector_const_Type_ptr,
    args_5: *const [i8; 2],
) -> ! {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_687c(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_dd16(args: *const [i8; 7], args_2: *mut string, args_3: *const [i8; 29]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_f9e6(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_eef64(args: *const [i8; 83]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_eb001(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_const_string(args: *const [i8; 84], args_2: *const string) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_const_string(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_e97a0(args: *const [i8; 84]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_b5359(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_0ed79(args: *const [i8; 85]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_20320(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_c272(args: *const [i8; 8], args_2: *mut string, args_3: *const [i8; 63]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_6f4a(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_i8_array_ref_95_a3216(args: *const [i8; 96]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_i8_array_ref_80_55bb0(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_3dd2(
    args: *const [i8; 9],
    args_2: *const string,
    args_3: *const [i8; 28],
    args_4: *const string,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_f7fb(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_ClassType_ref_i8_array_ref(args: *const ClassType, args_2: *const [i8; 54]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_ClassType_ref_i8_array_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_Type_ref_i8_array_ref(args: *const Type, args_2: *const [i8; 55]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_Type_ref_i8_array_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_string_ref_5b24(
    args: *mut string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 35],
    args_5: *const string,
    args_6: *const [i8; 17],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_string_ref_dca7(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_string_ref_96b2(
    args: *mut string,
    args_2: *const [i8; 3],
    args_3: *const string,
    args_4: *const [i8; 35],
    args_5: *const string,
    args_6: *const [i8; 45],
    args_7: *const string,
    args_8: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_string_ref_4487(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_string(args: *mut string) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_string(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deduplicator_BuiltinPointerType {
    pub storage_: unordered_set_2d68,
}

impl rt::Destroy for Deduplicator_BuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Deduplicator_BuiltinPointerType) { Deduplicator_BuiltinPointerType::dtor(this) }
}

impl Deduplicator_BuiltinPointerType {
    #[inline]
    pub unsafe fn new() -> Self { Self { storage_: unordered_set_2d68::new() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        unordered_set_2d68::ctor(&raw mut (*this).storage_, &raw mut (*p1).storage_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_set_2d68::dtor(&raw mut (*this).storage_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deduplicator_UnionType {
    pub storage_: unordered_set_UnionType_hash_UnionType,
}

impl rt::Destroy for Deduplicator_UnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Deduplicator_UnionType) { Deduplicator_UnionType::dtor(this) }
}

impl Deduplicator_UnionType {
    #[inline]
    pub unsafe fn new() -> Self { Self { storage_: unordered_set_UnionType_hash_UnionType::new() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        unordered_set_UnionType_hash_UnionType::ctor(&raw mut (*this).storage_, &raw mut (*p1).storage_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_set_UnionType_hash_UnionType::dtor(&raw mut (*this).storage_); }
}

impl Deduplicator_BuiltinPointerType {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: *mut BuiltinPointerType) -> *const BuiltinPointerType {
        unordered_set_2d68::insert(&raw mut (*this).storage_, x).first.op_deref()
    }
}

impl Deduplicator_UnionType {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: *mut UnionType) -> *const UnionType {
        unordered_set_UnionType_hash_UnionType::insert(&raw mut (*this).storage_, x).first.op_deref()
    }
}

pub unsafe fn DereferenceIfPointer_const_Type(x: *const Type) -> *const Type { x }

pub unsafe fn DereferenceIfPointer_Type_ref(x: *const Type) -> *const Type { x }

pub unsafe fn DereferenceIfPointer_string(x: *mut string) -> *mut string { x }

pub unsafe fn DereferenceIfPointer_usize(x: *mut usize) -> *mut usize { x }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref {
    pub list: *const vector_const_Type_ptr,
    pub separator: *const string,
    pub transformer: *mut op_shl_Lambda_199,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_vector_const_Type_ptr_Lambda {
    pub list: *const vector_const_Type_ptr,
    pub separator: *const string,
    pub transformer: PrintList_vector_const_Type_ptr_Lambda_151,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_vector_const_Type_ptr_fn_ref {
    pub list: *const vector_const_Type_ptr,
    pub separator: *const string,
    pub transformer: Option<unsafe fn(*mut string, *const Type)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_fa98 {
    pub list: *const vector_pair_string_string,
    pub separator: *const string,
    pub transformer: *mut WriteFunctionHead_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_vector_string_Lambda_ref {
    pub list: *const vector_string,
    pub separator: *const string,
    pub transformer: *mut RustGenerator_EmitBlockWithDeclarations_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_vector_string_Lambda {
    pub list: *const vector_string,
    pub separator: *const string,
    pub transformer: PrintList_vector_string_Lambda_151,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_vector_Block_ptr_Lambda_ref {
    pub list: *const vector_Block_ptr,
    pub separator: *const string,
    pub transformer: *mut op_shl_Lambda_412,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor_GenericParameters_Lambda_ref {
    pub list: *const GenericParameters,
    pub separator: *const string,
    pub transformer: *mut op_shl_Lambda,
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_const_Type_ptr_Lambda,
) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const vector_const_Type_ptr = (*l).list;
    for e in rt::each(vector_const_Type_ptr::begin_const(range_1).__i_, vector_const_Type_ptr::end_const(range_1).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        rt::ok!(crate::src::torque::types::op_shl(
            os,
            DereferenceIfPointer_const_Type(PrintList_vector_const_Type_ptr_Lambda_151::call(
                &raw const (*l).transformer,
                *e
            ))
        ));
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_GenericParameters_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_GenericParameters_Lambda_ref,
) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const GenericParameters = (*l).list;
    for e in rt::each(GenericParameters::begin(range_1).__i_, GenericParameters::end_const(range_1).__i_) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                os,
                DereferenceIfPointer_string({
                    op_shl_Lambda::call(t_1.p(), (*l).transformer, e);
                    t_1.live()
                }),
            )
        };
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_const_Type_ptr_fn_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_const_Type_ptr_fn_ref,
) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const vector_const_Type_ptr = (*l).list;
    for e in rt::each(vector_const_Type_ptr::begin_const(range_1).__i_, vector_const_Type_ptr::end_const(range_1).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                os,
                DereferenceIfPointer_string({
                    rt::ok!(rt::known((*l).transformer)(t_1.p(), *e));
                    t_1.live()
                }),
            )
        };
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_Block_ptr_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_Block_ptr_Lambda_ref,
) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const vector_Block_ptr = (*l).list;
    for e in rt::each(vector_Block_ptr::begin_const(range_1).__i_, vector_Block_ptr::end_const(range_1).__i_) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        ostream::op_shl_usize(os, *DereferenceIfPointer_usize(&mut op_shl_Lambda_412::call((*l).transformer, *e)));
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref,
) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const vector_const_Type_ptr = (*l).list;
    for e in rt::each(vector_const_Type_ptr::begin_const(range_1).__i_, vector_const_Type_ptr::end_const(range_1).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        rt::ok!(crate::src::torque::types::op_shl(
            os,
            DereferenceIfPointer_Type_ref(op_shl_Lambda_199::call((*l).transformer, *e))
        ));
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_string_Lambda_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_string_Lambda,
) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const vector_string = (*l).list;
    for e in
        rt::each(vector_string::__Cr_begin_const_b3197(range_1).__i_, vector_string::__Cr_end_const_54b6e(range_1).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                os,
                DereferenceIfPointer_string({
                    PrintList_vector_string_Lambda_151::call(t_1.p(), &raw const (*l).transformer, e);
                    t_1.live()
                }),
            )
        };
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_string_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_string_Lambda_ref,
) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const vector_string = (*l).list;
    for e in
        rt::each(vector_string::__Cr_begin_const_b3197(range_1).__i_, vector_string::__Cr_end_const_54b6e(range_1).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                os,
                DereferenceIfPointer_string({
                    RustGenerator_EmitBlockWithDeclarations_Lambda::call(t_1.p(), (*l).transformer, e);
                    t_1.live()
                }),
            )
        };
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_fa98_ref(os: *mut ostream, l: *const ListPrintAdaptor_fa98) -> *mut ostream {
    let mut first: bool = true;
    let range_1: *const vector_pair_string_string = (*l).list;
    for e in rt::each(
        vector_pair_string_string::__Cr_begin_const_c428a(range_1).__i_,
        vector_pair_string_string::__Cr_end_const_76847(range_1).__i_,
    ) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                os,
                DereferenceIfPointer_string({
                    WriteFunctionHead_Lambda::call_pair_string_string(t_1.p(), (*l).transformer, e);
                    t_1.live()
                }),
            )
        };
    }
    os
}

pub unsafe fn PrintList_vector_const_Type_ptr(
    list: *const vector_const_Type_ptr,
    separator: *const string,
) -> ListPrintAdaptor_vector_const_Type_ptr_Lambda {
    let id = PrintList_vector_const_Type_ptr_Lambda_151 { _empty: 0 };
    ListPrintAdaptor_vector_const_Type_ptr_Lambda { list, separator, transformer: id }
}

pub unsafe fn PrintList_vector_string(
    list: *const vector_string,
    separator: *const string,
) -> ListPrintAdaptor_vector_string_Lambda {
    let id = PrintList_vector_string_Lambda_151 { _empty: 0 };
    ListPrintAdaptor_vector_string_Lambda { list, separator, transformer: id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintList_vector_string_Lambda_151 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintList_vector_const_Type_ptr_Lambda_151 {
    pub _empty: u8,
}

impl PrintList_vector_const_Type_ptr_Lambda_151 {
    #[inline]
    pub unsafe fn call(this: *const Self, el: *const Type) -> *const Type { el }
}

impl PrintList_vector_string_Lambda_151 {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, el: *const string) {
        string::__Cr_ctor_string_ref_366d5(ret, el);
    }
}

pub unsafe fn PrintList_vector_const_Type_ptr_Lambda_vector_const_Type_ptr_ref_string_ref_Lambda_ref(
    list: *const vector_const_Type_ptr,
    separator: *const string,
    transformer: *mut op_shl_Lambda_199,
) -> ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref {
    ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref { list, separator, transformer }
}

pub unsafe fn PrintList_vector_const_Type_ptr_fn_ref(
    list: *const vector_const_Type_ptr,
    separator: *const string,
    transformer: Option<unsafe fn(*mut string, *const Type)>,
) -> ListPrintAdaptor_vector_const_Type_ptr_fn_ref {
    ListPrintAdaptor_vector_const_Type_ptr_fn_ref { list, separator, transformer }
}

pub unsafe fn PrintList_vector_pair_string_string_Lambda(
    list: *const vector_pair_string_string,
    separator: *const string,
    transformer: *mut WriteFunctionHead_Lambda,
) -> ListPrintAdaptor_fa98 {
    ListPrintAdaptor_fa98 { list, separator, transformer }
}

pub unsafe fn PrintList_vector_string_Lambda_vector_string_ref_string_ref_Lambda_ref_156(
    list: *const vector_string,
    separator: *const string,
    transformer: *mut RustGenerator_EmitBlockWithDeclarations_Lambda,
) -> ListPrintAdaptor_vector_string_Lambda_ref {
    ListPrintAdaptor_vector_string_Lambda_ref { list, separator, transformer }
}

pub unsafe fn PrintList_vector_Block_ptr_Lambda(
    list: *const vector_Block_ptr,
    separator: *const string,
    transformer: *mut op_shl_Lambda_412,
) -> ListPrintAdaptor_vector_Block_ptr_Lambda_ref {
    ListPrintAdaptor_vector_Block_ptr_Lambda_ref { list, separator, transformer }
}

pub unsafe fn PrintList_GenericParameters_Lambda(
    list: *const GenericParameters,
    separator: *const string,
    transformer: *mut op_shl_Lambda,
) -> ListPrintAdaptor_GenericParameters_Lambda_ref {
    ListPrintAdaptor_GenericParameters_Lambda_ref { list, separator, transformer }
}

pub unsafe fn PrintCommaSeparatedList_Lambda_GenericParameters(
    os: *mut ostream,
    list: *const GenericParameters,
    transform: *mut op_shl_Lambda,
) {
    {
        rt::temp!(t_1, string);
        op_shl_ListPrintAdaptor_GenericParameters_Lambda_ref_ref(
            os,
            &PrintList_GenericParameters_Lambda(
                list,
                {
                    string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                transform,
            ),
        )
    };
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_const_Type_ptr(
    os: *mut ostream,
    list: *const vector_const_Type_ptr,
    transform: *mut op_shl_Lambda_199,
) {
    {
        rt::temp!(t_1, string);
        rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref_ref(
            os,
            &PrintList_vector_const_Type_ptr_Lambda_vector_const_Type_ptr_ref_string_ref_Lambda_ref(
                list,
                {
                    string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                transform
            )
        ))
    };
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_Block_ptr(
    os: *mut ostream,
    list: *const vector_Block_ptr,
    transform: *mut op_shl_Lambda_412,
) {
    {
        rt::temp!(t_1, string);
        op_shl_ListPrintAdaptor_vector_Block_ptr_Lambda_ref_ref(
            os,
            &PrintList_vector_Block_ptr_Lambda(
                list,
                {
                    string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                transform,
            ),
        )
    };
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_pair_string_string(
    os: *mut ostream,
    list: *const vector_pair_string_string,
    transform: *mut WriteFunctionHead_Lambda,
) {
    {
        rt::temp!(t_1, string);
        op_shl_ListPrintAdaptor_fa98_ref(
            os,
            &PrintList_vector_pair_string_string_Lambda(
                list,
                {
                    string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                transform,
            ),
        )
    };
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_string(
    os: *mut ostream,
    list: *const vector_string,
    transform: *mut RustGenerator_EmitBlockWithDeclarations_Lambda,
) {
    {
        rt::temp!(t_1, string);
        op_shl_ListPrintAdaptor_vector_string_Lambda_ref_ref(
            os,
            &PrintList_vector_string_Lambda_vector_string_ref_string_ref_Lambda_ref_156(
                list,
                {
                    string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                transform,
            ),
        )
    };
}

pub unsafe fn PrintCommaSeparatedList_fn_ref_vector_const_Type_ptr(
    os: *mut ostream,
    list: *const vector_const_Type_ptr,
    transform: Option<unsafe fn(*mut string, *const Type)>,
) {
    {
        rt::temp!(t_1, string);
        rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_fn_ref_ref(
            os,
            &PrintList_vector_const_Type_ptr_fn_ref(
                list,
                {
                    string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                transform
            )
        ))
    };
}

pub unsafe fn PrintCommaSeparatedList_vector_const_Type_ptr(os: *mut ostream, list: *const vector_const_Type_ptr) {
    {
        rt::temp!(t_1, string);
        rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref(
            os,
            &PrintList_vector_const_Type_ptr(list, {
                string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        ))
    };
}

pub unsafe fn PrintCommaSeparatedList_vector_string(os: *mut ostream, list: *const vector_string) {
    {
        rt::temp!(t_1, string);
        op_shl_ListPrintAdaptor_vector_string_Lambda_ref(
            os,
            &PrintList_vector_string(list, {
                string::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            }),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BottomOffset {
    pub offset: usize,
}

impl BottomOffset {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).offset = (*this).offset.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_add(self, x: usize) -> Self { Self { offset: self.offset.wrapping_add(x) } }

    #[inline]
    pub unsafe fn op_sub(self, x: usize) -> Self { Self { offset: self.offset.wrapping_sub(x) } }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.offset < other.offset }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.offset == other.offset }
}

#[inline]
pub unsafe fn op_shl_BottomOffset(out: *mut ostream, from_bottom: BottomOffset) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(out, c"BottomOffset{".as_ptr()), from_bottom.offset),
        c"}".as_ptr(),
    )
}

// An iterator-style range of stack slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackRange {
    pub begin_: BottomOffset,
    pub end_: BottomOffset,
}

impl StackRange {
    #[inline]
    pub unsafe fn new(begin: BottomOffset, end: BottomOffset) -> Self { Self { begin_: begin, end_: end } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.begin_.op_eq(other.begin_) && self.end_.op_eq(other.end_) }

    #[inline]
    pub unsafe fn Extend(this: *mut Self, adjacent: Self) { (*this).end_ = adjacent.end_; }

    #[inline]
    pub unsafe fn Size(self) -> usize { self.end_.offset.wrapping_sub(self.begin_.offset) }

    #[inline]
    pub unsafe fn begin(self) -> BottomOffset { self.begin_ }

    #[inline]
    pub unsafe fn end(self) -> BottomOffset { self.end_ }
}

#[inline]
pub unsafe fn op_shl(out: *mut ostream, range: StackRange) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_BottomOffset(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_BottomOffset(op_shl_char_traits_i8_i8_ptr(out, c"StackRange{".as_ptr()), range.begin()),
                c", ".as_ptr(),
            ),
            range.end(),
        ),
        c"}".as_ptr(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_const_Type_ptr {
    pub elements_: vector_const_Type_ptr,
}

impl rt::Destroy for Stack_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack_const_Type_ptr) { Stack_const_Type_ptr::dtor(this) }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn new_Stack_const_Type_ptr_ref(p1: *mut Self) -> Self {
        Self { elements_: vector_const_Type_ptr::new_vector_const_Type_ptr_ref(&raw mut (*p1).elements_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(&raw mut (*this).elements_, &raw const (*p1).elements_);
    }

    #[inline]
    pub unsafe fn torque_op_assign_Stack_const_Type_ptr_ref_7d576(this: *mut Self, p1: *const Self) -> *mut Self {
        vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_1ab75(
            &raw mut (*this).elements_,
            &raw const (*p1).elements_,
        );
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_Stack_const_Type_ptr_ref_f0075(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_72ad9(
            &raw mut (*this).elements_,
            &raw mut (*p1).elements_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_const_Type_ptr::dtor(&raw mut (*this).elements_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_string {
    pub elements_: vector_string,
}

impl rt::Destroy for Stack_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack_string) { Stack_string::dtor(this) }
}

impl Stack_string {
    #[inline]
    pub unsafe fn new_Stack_string_ref(p1: *mut Self) -> Self {
        Self { elements_: vector_string::__Cr_new_vector_string_ref_06d32(&raw mut (*p1).elements_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_string::__Cr_ctor_vector_string_ref_d842b(&raw mut (*this).elements_, &raw const (*p1).elements_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_string::__Cr_op_assign_vector_string_ref_837b1(&raw mut (*this).elements_, &raw mut (*p1).elements_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_81355(&raw mut (*this).elements_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_DefinitionLocation {
    pub elements_: vector_DefinitionLocation,
}

impl rt::Destroy for Stack_DefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack_DefinitionLocation) { Stack_DefinitionLocation::dtor(this) }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_DefinitionLocation::ctor(&raw mut (*this).elements_, &raw const (*p1).elements_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        vector_DefinitionLocation::op_assign(&raw mut (*this).elements_, &raw const (*p1).elements_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DefinitionLocation::dtor(&raw mut (*this).elements_); }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: vector_const_Type_ptr::new() } }
}

impl Stack_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: vector_string::__Cr_new_47bef() } }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: vector_DefinitionLocation::new() } }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_const_Type_ptr::size(&raw const (*this).elements_) }
}

impl Stack_string {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        vector_string::__Cr_size_const_63bba(&raw const (*this).elements_)
    }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_DefinitionLocation::size(&raw const (*this).elements_) }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn Peek(this: *const Self, from_bottom: BottomOffset) -> *const *const Type {
        vector_const_Type_ptr::at_const(&raw const (*this).elements_, from_bottom.offset)
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn Peek(this: *const Self, from_bottom: BottomOffset) -> *const string {
        vector_string::at_const(&raw const (*this).elements_, from_bottom.offset)
    }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn Peek(this: *const Self, from_bottom: BottomOffset) -> *const DefinitionLocation {
        vector_DefinitionLocation::at_const(&raw const (*this).elements_, from_bottom.offset)
    }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn Poke(this: *mut Self, from_bottom: BottomOffset, x: *const Type) {
        *vector_const_Type_ptr::at(&raw mut (*this).elements_, from_bottom.offset) = x;
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn Poke(this: *mut Self, from_bottom: BottomOffset, x: *mut string) {
        string::__Cr_op_assign_string_ref_7549b(
            vector_string::__Cr_at_usize_16508(&raw mut (*this).elements_, from_bottom.offset),
            x,
        );
    }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn Poke(this: *mut Self, from_bottom: BottomOffset, x: DefinitionLocation) {
        *vector_DefinitionLocation::at(&raw mut (*this).elements_, from_bottom.offset) = x;
    }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn Push(this: *mut Self, mut x: *const Type) {
        vector_const_Type_ptr::__Cr_push_back_Type_ptr_ref_9538b(&raw mut (*this).elements_, &raw mut x);
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn Push(this: *mut Self, x: *mut string) {
        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut (*this).elements_, x);
    }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn Push(this: *mut Self, mut x: DefinitionLocation) {
        vector_DefinitionLocation::push_back(&raw mut (*this).elements_, &raw mut x);
    }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn TopRange(this: *const Self, slot_count: usize) -> StackRange {
        StackRange::new(Self::AboveTop(this).op_sub(slot_count), Self::AboveTop(this))
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn TopRange(this: *const Self, slot_count: usize) -> StackRange {
        StackRange::new(Self::AboveTop(this).op_sub(slot_count), Self::AboveTop(this))
    }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn PushMany(this: *mut Self, v: *const vector_const_Type_ptr) -> StackRange {
        for x in rt::each(vector_const_Type_ptr::begin_const(v).__i_, vector_const_Type_ptr::end_const(v).__i_) {
            Self::Push(this, *x);
        }
        Self::TopRange(this, vector_const_Type_ptr::size(v))
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn PushMany(this: *mut Self, v: *const vector_string) -> StackRange {
        for x in rt::each(vector_string::__Cr_begin_const_b3197(v).__i_, vector_string::__Cr_end_const_54b6e(v).__i_) {
            {
                rt::temp!(t_1, string);
                Self::Push(this, {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), x);
                    t_1.live()
                });
            }
        }
        Self::TopRange(this, vector_string::__Cr_size_const_63bba(v))
    }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn Top(this: *const Self) -> *const *const Type { Self::Peek(this, Self::AboveTop(this).op_sub(1)) }
}

impl Stack_string {
    #[inline]
    pub unsafe fn Top(this: *const Self) -> *const string { Self::Peek(this, Self::AboveTop(this).op_sub(1)) }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn Pop(this: *mut Self) -> *const Type {
        let result = *vector_const_Type_ptr::back(&raw mut (*this).elements_);
        vector_const_Type_ptr::pop_back(&raw mut (*this).elements_);
        result
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn Pop(ret: *mut string, this: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(ret, vector_string::__Cr_back_1f0c5(&raw mut (*this).elements_));
        let _result = rt::guard(ret);
        vector_string::__Cr_pop_back_2b21e(&raw mut (*this).elements_);
        _result.forget();
    }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn Pop(this: *mut Self) -> DefinitionLocation {
        let result = *vector_DefinitionLocation::back(&raw mut (*this).elements_);
        vector_DefinitionLocation::pop_back(&raw mut (*this).elements_);
        result
    }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn PopMany(ret: *mut vector_const_Type_ptr, this: *mut Self, count: usize) {
        *ret = vector_const_Type_ptr::new();
        let _result = rt::guard(ret);
        vector_const_Type_ptr::reserve(ret, count);
        let mut it: __wrap_iter_Type_ptr_ptr =
            vector_const_Type_ptr::end(&raw mut (*this).elements_).op_sub(count as isize);
        while !{
            let a_2 = vector_const_Type_ptr::end(&raw mut (*this).elements_);
            op_eq___wrap_iter_Type_ptr_ptr_ref(it, a_2)
        } {
            vector_const_Type_ptr::__Cr_push_back_Type_ptr_ref_9538b(ret, it.op_deref());
            __wrap_iter_Type_ptr_ptr::op_inc(&raw mut it);
        }
        vector_const_Type_ptr::resize(
            &raw mut (*this).elements_,
            vector_const_Type_ptr::size(&raw const (*this).elements_).wrapping_sub(count),
        );
        _result.forget();
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn PopMany(ret: *mut vector_string, this: *mut Self, count: usize) {
        *ret = vector_string::__Cr_new_47bef();
        let _result = rt::guard(ret);
        vector_string::__Cr_reserve_usize_f58ed(ret, count);
        let mut it: __wrap_iter_string_ptr =
            vector_string::__Cr_end_98c2f(&raw mut (*this).elements_).__Cr_op_sub_isize_const_786ca(count as isize);
        while !{
            let a_2 = vector_string::__Cr_end_98c2f(&raw mut (*this).elements_);
            op_eq___wrap_iter_string_ptr_ref(it, a_2)
        } {
            vector_string::__Cr_push_back_string_ref_dcb97(ret, it.__Cr_op_deref_const_bbf0b());
            __wrap_iter_string_ptr::__Cr_op_inc_5d77f(&raw mut it);
        }
        vector_string::__Cr_resize_usize_45194(
            &raw mut (*this).elements_,
            vector_string::__Cr_size_const_63bba(&raw const (*this).elements_).wrapping_sub(count),
        );
        _result.forget();
    }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn PopMany(ret: *mut vector_DefinitionLocation, this: *mut Self, count: usize) {
        *ret = vector_DefinitionLocation::new();
        let _result = rt::guard(ret);
        vector_DefinitionLocation::reserve(ret, count);
        let mut it: __wrap_iter_DefinitionLocation_ptr =
            vector_DefinitionLocation::end(&raw mut (*this).elements_).op_sub(count as isize);
        while !{
            let a_2 = vector_DefinitionLocation::end(&raw mut (*this).elements_);
            op_eq___wrap_iter_DefinitionLocation_ptr_ref(it, a_2)
        } {
            vector_DefinitionLocation::push_back(ret, it.op_deref());
            __wrap_iter_DefinitionLocation_ptr::op_inc(&raw mut it);
        }
        vector_DefinitionLocation::resize(
            &raw mut (*this).elements_,
            vector_DefinitionLocation::size(&raw const (*this).elements_).wrapping_sub(count),
        );
        _result.forget();
    }
}

impl Stack_const_Type_ptr {
    // The invalid offset above the top element. This is useful for StackRange.
    #[inline]
    pub unsafe fn AboveTop(this: *const Self) -> BottomOffset { BottomOffset { offset: Self::Size(this) } }
}

impl Stack_string {
    #[inline]
    pub unsafe fn AboveTop(this: *const Self) -> BottomOffset { BottomOffset { offset: Self::Size(this) } }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn AboveTop(this: *const Self) -> BottomOffset { BottomOffset { offset: Self::Size(this) } }
}

impl Stack_const_Type_ptr {
    // Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn DeleteRange(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            *vector_const_Type_ptr::op_index(&raw mut (*this).elements_, i.offset.wrapping_sub(range.Size())) =
                *vector_const_Type_ptr::op_index(&raw mut (*this).elements_, i.offset);
            BottomOffset::op_inc(&raw mut i);
        }
        vector_const_Type_ptr::resize(
            &raw mut (*this).elements_,
            vector_const_Type_ptr::size(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn DeleteRange(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            string::__Cr_op_assign_string_ref_7549b(
                vector_string::__Cr_op_index_usize_17402(
                    &raw mut (*this).elements_,
                    i.offset.wrapping_sub(range.Size()),
                ),
                vector_string::__Cr_op_index_usize_17402(&raw mut (*this).elements_, i.offset),
            );
            BottomOffset::op_inc(&raw mut i);
        }
        vector_string::__Cr_resize_usize_45194(
            &raw mut (*this).elements_,
            vector_string::__Cr_size_const_63bba(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }
}

impl Stack_DefinitionLocation {
    #[inline]
    pub unsafe fn DeleteRange(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            *vector_DefinitionLocation::op_index(&raw mut (*this).elements_, i.offset.wrapping_sub(range.Size())) =
                *vector_DefinitionLocation::op_index(&raw mut (*this).elements_, i.offset);
            BottomOffset::op_inc(&raw mut i);
        }
        vector_DefinitionLocation::resize(
            &raw mut (*this).elements_,
            vector_DefinitionLocation::size(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }
}

impl Stack_const_Type_ptr {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_const_Type_ptr_2185(&raw const (*this).elements_, &raw const (*other).elements_)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Type { vector_const_Type_ptr::data(&raw mut (*this).elements_) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Type {
        Self::begin(this).add(vector_const_Type_ptr::size(&raw const (*this).elements_))
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *const Type {
        vector_const_Type_ptr::data_const(&raw const (*this).elements_)
    }
}

impl Stack_string {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const string {
        vector_string::__Cr_data_const_c1394(&raw const (*this).elements_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const string {
        Self::begin(this).add(vector_string::__Cr_size_const_63bba(&raw const (*this).elements_))
    }
}

pub static kBaseNamespaceName: rt::Const<*const i8> = rt::Const::new(c"base".as_ptr());

pub static kTestNamespaceName: rt::Const<*const i8> = rt::Const::new(c"test".as_ptr());

// Erase elements of a container that has a constant-time erase function, like
// std::set or std::list. Calling this on std::vector would have quadratic
// complexity.
pub unsafe fn EraseIf_7d0e(container: *mut set_const_Type_ptr_TypeLess, f: UnionType_Extend_Lambda) {
    let mut it = set_const_Type_ptr_TypeLess::begin(container);
    while op_ne___tree_const_iterator_const_Type_ptr_01d5_ref(it, set_const_Type_ptr_TypeLess::end(container)) {
        if UnionType_Extend_Lambda::call(
            &raw const f,
            *__tree_const_iterator_const_Type_ptr_01d5::op_deref(&raw const it),
        ) {
            it = set_const_Type_ptr_TypeLess::erase(container, it);
        } else {
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut it);
        }
    }
}

pub static NullStreambuf_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque13NullStreambufE", streambuf_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambuf {
    pub base: streambuf,
    pub buffer_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambuf_vtable {
    pub destroy: unsafe extern "C" fn(*mut NullStreambuf),
    pub delete: unsafe extern "C" fn(*mut NullStreambuf),
    pub imbue: unsafe extern "C" fn(*mut NullStreambuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut NullStreambuf, *mut i8, isize) -> *mut streambuf,
    pub seekoff: unsafe extern "C" fn(*mut NullStreambuf, i64, ios_base_seekdir, u32) -> streampos,
    pub seekpos: unsafe extern "C" fn(*mut NullStreambuf, streampos, u32) -> streampos,
    pub sync: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut NullStreambuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut NullStreambuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut NullStreambuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut NullStreambuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut NullStreambuf, i32) -> i32,
}

impl rt::Destroy for NullStreambuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullStreambuf) { NullStreambuf::dtor(this) }
}

unsafe extern "C" fn NullStreambuf_VTABLE_0(p0: *mut NullStreambuf) { NullStreambuf::dtor(p0) }
unsafe extern "C" fn NullStreambuf_VTABLE_1(p0: *mut NullStreambuf) {
    NullStreambuf::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn NullStreambuf_VTABLE_2(p0: *mut NullStreambuf, p1: *const locale) {
    streambuf::imbue(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn NullStreambuf_VTABLE_3(p0: *mut NullStreambuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    streambuf::setbuf(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_4(
    p0: *mut NullStreambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    streambuf::seekoff(p0 as *mut streambuf, p1, p2, p3)
}
unsafe extern "C" fn NullStreambuf_VTABLE_5(p0: *mut NullStreambuf, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_6(p0: *mut NullStreambuf) -> i32 { streambuf::sync(p0 as *mut streambuf) }
unsafe extern "C" fn NullStreambuf_VTABLE_7(p0: *mut NullStreambuf) -> isize {
    streambuf::showmanyc(p0 as *mut streambuf)
}
unsafe extern "C" fn NullStreambuf_VTABLE_8(p0: *mut NullStreambuf, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_9(p0: *mut NullStreambuf) -> i32 {
    streambuf::underflow(p0 as *mut streambuf)
}
unsafe extern "C" fn NullStreambuf_VTABLE_10(p0: *mut NullStreambuf) -> i32 { streambuf::uflow(p0 as *mut streambuf) }
unsafe extern "C" fn NullStreambuf_VTABLE_11(p0: *mut NullStreambuf, p1: i32) -> i32 {
    streambuf::pbackfail(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn NullStreambuf_VTABLE_12(p0: *mut NullStreambuf, p1: *const i8, p2: isize) -> isize {
    streambuf::xsputn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_13(p0: *mut NullStreambuf, p1: i32) -> i32 { NullStreambuf::overflow(p0, p1) }
pub static NullStreambuf_VTABLE: rt::Const<(rt::VTable<NullStreambuf_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NullStreambuf_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: NullStreambuf_vtable {
        destroy: NullStreambuf_VTABLE_0,
        delete: NullStreambuf_VTABLE_1,
        imbue: NullStreambuf_VTABLE_2,
        setbuf: NullStreambuf_VTABLE_3,
        seekoff: NullStreambuf_VTABLE_4,
        seekpos: NullStreambuf_VTABLE_5,
        sync: NullStreambuf_VTABLE_6,
        showmanyc: NullStreambuf_VTABLE_7,
        xsgetn: NullStreambuf_VTABLE_8,
        underflow: NullStreambuf_VTABLE_9,
        uflow: NullStreambuf_VTABLE_10,
        pbackfail: NullStreambuf_VTABLE_11,
        xsputn: NullStreambuf_VTABLE_12,
        overflow: NullStreambuf_VTABLE_13,
    },
},));

impl NullStreambuf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        streambuf::ctor(this as *mut streambuf);
        (*this).base.vptr = &raw const NullStreambuf_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { streambuf::dtor(this as *mut streambuf); }

    #[inline]
    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 {
        streambuf::setp(
            this as *mut streambuf,
            &raw mut (*this).buffer_ as *mut i8,
            (&raw mut (*this).buffer_ as *mut i8).add(size_of::<[i8; 64]>()),
        );
        if c == char_traits_i8::__Cr_eof_28de6() { 0 } else { c }
    }
}

pub static NullOStream_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11NullOStreamE", ostream_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullOStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut NullOStream),
    pub delete: unsafe extern "C" fn(*mut NullOStream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullOStream {
    pub vptr: *const rt::Table,
    pub buffer_: NullStreambuf,
    pub base: ios,
}

impl rt::Destroy for NullOStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullOStream) { NullOStream::dtor(this) }
}

unsafe extern "C" fn NullOStream_VTT_0(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn NullOStream_VTT_1(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn NullOStream_VTT_2(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(136) as *mut ostream) }
unsafe extern "C" fn NullOStream_VTT_3(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(136) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(136) as *mut rt::c_void);
}
static NullOStream_VTT_TABLES: rt::Const<(rt::VTableOf<ostream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [136],
            offset_to_top: 0,
            type_info: ostream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: ostream_vtable { destroy: NullOStream_VTT_0, delete: NullOStream_VTT_1 },
        },
        rt::VTableOf {
            offsets: [-136],
            offset_to_top: -136,
            type_info: ostream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: ios_vtable { destroy: NullOStream_VTT_2, delete: NullOStream_VTT_3 },
        },
    ));
pub static NullOStream_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const NullOStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const NullOStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const NullOStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const NullOStream_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn NullOStream_VTABLE_0(p0: *mut NullOStream) { NullOStream::dtor(p0) }
unsafe extern "C" fn NullOStream_VTABLE_1(p0: *mut NullOStream) {
    NullOStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn NullOStream_VTABLE_2(p0: *mut ios) {
    NullOStream::dtor((p0 as *mut u8).sub(136) as *mut NullOStream)
}
unsafe extern "C" fn NullOStream_VTABLE_3(p0: *mut ios) {
    NullOStream::dtor((p0 as *mut u8).sub(136) as *mut NullOStream);
    rt::operator_delete((p0 as *mut u8).sub(136) as *mut rt::c_void);
}
pub static NullOStream_VTABLE: rt::Const<(rt::VTableOf<NullOStream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [136],
            offset_to_top: 0,
            type_info: NullOStream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: NullOStream_vtable { destroy: NullOStream_VTABLE_0, delete: NullOStream_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-136],
            offset_to_top: -136,
            type_info: NullOStream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: ios_vtable { destroy: NullOStream_VTABLE_2, delete: NullOStream_VTABLE_3 },
        },
    ));

impl NullOStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, NullOStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(136) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        NullStreambuf::dtor(&raw mut (*this).buffer_);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(136) as *mut ios);
        Self::ctor_base(this, NullOStream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).buffer_ as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        NullStreambuf::ctor(&raw mut (*this).buffer_);
    }
}

#[inline]
pub unsafe fn StringStartsWith(s: *const string, prefix: *const string) -> bool {
    if string::size(s) < string::size(prefix) {
        return false;
    }
    {
        rt::temp!(t_1, string);
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            {
                string::substr(t_1.p(), s, 0, string::size(prefix));
                t_1.live()
            },
            prefix,
        )
    }
}

#[inline]
pub unsafe fn StringEndsWith(s: *const string, suffix: *const string) -> bool {
    if string::size(s) < string::size(suffix) {
        return false;
    }
    {
        rt::temp!(t_1, string);
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            {
                string::substr(t_1.p(), s, string::size(s).wrapping_sub(string::size(suffix)), usize::MAX);
                t_1.live()
            },
            suffix,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfDefScope {
    pub os_: *mut ostream,
    pub d_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceScope {
    pub os_: *mut ostream,
    pub d_: vector_string,
}

impl rt::Destroy for NamespaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamespaceScope) {
        let _hidden = rt::hide_thrown();
        NamespaceScope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub os_: *mut ostream,
    pub d_: string,
}

impl rt::Destroy for IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        IncludeGuardScope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeObjectMacrosScope {
    pub os_: *mut ostream,
}

// A value of ResidueClass is a congruence class of integers modulo a power
// of 2.
// In contrast to common modulo arithmetic, we also allow addition and
// multiplication of congruence classes with different modulus. In this case, we
// do an abstract-interpretation style approximation to produce an as small as
// possible congruence class. ResidueClass is used to represent partial
// knowledge about offsets and sizes to validate alignment constraints.
// ResidueClass(x,m) = {y \in Z | x == y mod 2^m} = {x+k2^m | k \in Z} where Z
// is the set of all integers.
// Notation: 2^x is 2 to the power of x.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResidueClass {
    // The value is the representative of the congruence class. It's always
    // smaller than 2^modulus_log_2_.
    pub value_: usize,
    // Base 2 logarithm of the modulus.
    pub modulus_log_2_: usize,
}

impl ResidueClass {
    #[inline]
    pub unsafe fn new(value: usize, modulus_log_2: usize) -> Self {
        let mut this = Self { value_: value, modulus_log_2_: modulus_log_2.min(Self::kMaxModulusLog2) };
        if this.modulus_log_2_ < Self::kMaxModulusLog2 {
            this.value_ = rt::rem(this.value_, 1usize.wrapping_shl(this.modulus_log_2_ as u32));
        }
        this
    }

    // 0 modulo 1, in other words, the class of all integers.
    #[inline]
    pub unsafe fn Unknown() -> Self { Self::new(0, 0) }

    // If the modulus corresponds to the size of size_t, it represents a concrete
    // value.
    #[inline]
    pub unsafe fn SingleValue(this: *const Self) -> optional_usize {
        if (*this).modulus_log_2_ == Self::kMaxModulusLog2 {
            return optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b1b4((*this).value_);
        }
        optional_usize::__Cr_new_nullopt_t_8d86b(nullopt)
    }
}

#[inline]
pub unsafe fn op_add(a: *const ResidueClass, b: *const ResidueClass) -> ResidueClass {
    ResidueClass::new((*a).value_.wrapping_add((*b).value_), (*a).modulus_log_2_.min((*b).modulus_log_2_))
}

// Reasoning for the choice of the new modulus:
// {x+k2^a | k \in Z} * {y+l2^b | l \in Z}
// = {xy + xl2^b + yk2^a + kl2^(a+b)| k,l \in Z},
// which is a subset of {xy + k2^c | k \in Z}
// if 2^c is a common divisor of x2^b, y2^a and hence also of 2^(a+b) since
// x<2^a and y<2^b.
// So we use the gcd of x2^b and y2^a as the new modulus.
#[inline]
pub unsafe fn op_mul(a: *const ResidueClass, b: *const ResidueClass) -> ResidueClass {
    ResidueClass::new(
        (*a).value_.wrapping_mul((*b).value_),
        (*a).modulus_log_2_
            .wrapping_add(ResidueClass::AlignmentLog2(b))
            .min((*b).modulus_log_2_.wrapping_add(ResidueClass::AlignmentLog2(a))),
    )
}

impl ResidueClass {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        *this = op_add(this, other);
        this
    }

    #[inline]
    pub unsafe fn op_mul_assign(this: *mut Self, other: *const Self) -> *mut Self {
        *this = op_mul(this, other);
        this
    }

    // size_t values are modulo 2^kMaxModulusLog2, so we don't consider larger
    // modulus.
    pub const kMaxModulusLog2: usize = 8 * size_of::<usize>();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Block_ptr {
    pub queue_: queue_Block_ptr,
    pub contained_: unordered_set_Block_ptr,
}

impl rt::Destroy for Worklist_Block_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Block_ptr) { Worklist_Block_ptr::dtor(this) }
}

impl Worklist_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { queue_: queue_Block_ptr::new(), contained_: unordered_set_Block_ptr::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_Block_ptr::dtor(&raw mut (*this).contained_);
        queue_Block_ptr::dtor(&raw mut (*this).queue_);
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { queue_Block_ptr::empty(&raw const (*this).queue_) }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, value: *mut Block) -> bool {
        if op_ne___hash_const_iterator_ed97_ref(
            unordered_set_Block_ptr::find(&raw mut (*this).contained_, &raw const value),
            unordered_set_Block_ptr::end(&raw mut (*this).contained_),
        ) {
            return false;
        }
        queue_Block_ptr::push(&raw mut (*this).queue_, &raw const value);
        unordered_set_Block_ptr::insert(&raw mut (*this).contained_, &raw const value);
        true
    }

    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> *mut Block {
        let value = *queue_Block_ptr::front(&raw mut (*this).queue_);
        queue_Block_ptr::pop(&raw mut (*this).queue_);
        unordered_set_Block_ptr::erase(&raw mut (*this).contained_, &raw const value);
        value
    }
}

pub unsafe fn TransformVector_03a4(
    ret: *mut vector_optional_const_Type_ptr,
    v: *const vector_const_Type_ptr,
    f: TransformVector_204f_Lambda,
) {
    *ret = vector_optional_const_Type_ptr::new();
    let _result = rt::guard(ret);
    transform_3741(
        vector_const_Type_ptr::begin_const(v),
        vector_const_Type_ptr::end_const(v),
        back_inserter_vector_optional_const_Type_ptr(ret),
        f,
    );
    _result.forget();
}

pub unsafe fn TransformVector_204f(ret: *mut vector_optional_const_Type_ptr, v: *const vector_const_Type_ptr) {
    TransformVector_03a4(ret, v, TransformVector_204f_Lambda { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformVector_204f_Lambda {
    pub _empty: u8,
}

impl TransformVector_204f_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, x: *const Type) -> optional_const_Type_ptr {
        optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_62f6c(x)
    }
}
