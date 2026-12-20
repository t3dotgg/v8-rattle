// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/flags.cc, experimental/redline/base/flags.h

use crate::experimental::redline::base::log::fatal;
use crate::imports::{__errno_location, strtod, strtoll};
use crate::lib::{string_view, tree};
use crate::lib::map::{MapStringBasicStringConst, __map_const_iterator, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::set::SetStringVoid;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorStringValueTypeStringBasicStringConst, TreeNodeI8CharTraitsString, __tree_node};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::VectorStringAllocator;
use crate::opaque::ValueTypeStringBasicStringConst;

/// A deliberately small command line parser. Every redline command accepts
/// flags of the form "--name=value", "--name" (boolean true) and "--no-name"
/// (boolean false). Everything else is a positional argument. "--" ends flag
/// parsing. Flags are recorded as strings and converted on access, so a
/// command can report unknown flags via unused_flags() after it has queried
/// everything it understands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags {
    pub values: MapStringBasicStringConst,
    pub queried: SetStringVoid,
    pub positional: VectorStringAllocator,
}

impl Flags {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        MapStringBasicStringConst::assign_move(&raw mut (*this).values, &raw mut (*p1).values);
        SetStringVoid::assign_move_string(&raw mut (*this).queried, &raw mut (*p1).queried);
        VectorStringAllocator::assign_move_move(&raw mut (*this).positional, &raw mut (*p1).positional);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringAllocator::destroy_2(&raw mut (*this).positional);
        SetStringVoid::destroy_3(&raw mut (*this).queried);
        MapStringBasicStringConst::destroy_3(&raw mut (*this).values);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapStringBasicStringConst::construct(&raw mut (*this).values);
        SetStringVoid::construct(&raw mut (*this).queried);
        (*this).positional = VectorStringAllocator::new();
    }

    #[inline]
    pub unsafe fn positional(this: *const Self) -> *const VectorStringAllocator { &raw const (*this).positional }
}

impl rt::Destroy for Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flags) { Flags::destroy(this) }
}

/// Parses an integer with an optional size suffix (k, m, g). Returns false
/// on malformed input.
pub unsafe fn parse_int64(text: basic_string_view<i8, CharTraitsI8>, out: *mut isize) -> bool {
    if text.empty() {
        return false;
    }
    rt::object!(basic_string<i8>, buffer = <basic_string<i8>>::construct_with_t(text, rt::zeroed!(allocator<i8>)));
    let mut multiplier: isize = 1;
    let last = *<basic_string<i8>>::back(buffer);
    if last as u8 == b'k' || last as u8 == b'K' {
        multiplier = 1024;
    } else if last as u8 == b'm' || last as u8 == b'M' {
        multiplier = 1024 * 1024;
    } else if last as u8 == b'g' || last as u8 == b'G' {
        multiplier = 1024 * 1024 * 1024;
    }
    if multiplier != 1 {
        <basic_string<i8>>::pop_back(buffer);
    }
    if <basic_string<i8>>::empty(buffer) {
        return false;
    }
    *__errno_location() = 0;
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
    let value = strtoll(<basic_string<i8>>::c_str(buffer), &raw mut end, 0);
    if *__errno_location() != 0 || end.is_null() || *end != 0 {
        return false;
    }
    *out = (value as isize).wrapping_mul(multiplier);
    true
}

impl Flags {
    /// Parses argv[start_index..argc).
    pub unsafe fn parse(ret: *mut Self, argc: i32, argv: *const *const i8, start_index: i32) {
        Self::construct(ret);
        let _flags = rt::guard(ret);
        let mut only_positional = false;
        for i in start_index..argc {
            let mut arg = basic_string_view::<i8, CharTraitsI8>::from_s(*argv.offset(i as isize));
            if only_positional || !arg.starts_with_str_2(c"--".as_ptr()) {
                VectorStringAllocator::emplace_back_18::<basic_string_view<i8, CharTraitsI8>>(
                    &raw mut (*ret).positional,
                    &raw mut arg,
                );
                continue;
            }
            if string_view::eq(
                arg,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"--".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ) {
                only_positional = true;
                continue;
            }
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut arg, 2);
            let eq = arg.find_i8(b'=' as i8, 0);
            if eq != usize::MAX {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        arg.substr_i8(eq + 1, usize::MAX),
                        rt::zeroed!(allocator<i8>),
                    );
                    let a = t.live();
                    <basic_string<i8>>::construct_with_t(t_2.p(), arg.substr_i8(0, eq), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::assign_move(
                        MapStringBasicStringConst::index_move_string(&raw mut (*ret).values, t_2.live()),
                        a,
                    );
                }
            } else if arg.size() > 3 && arg.starts_with_str_2(c"no-".as_ptr()) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        arg.substr_i8(3, usize::MAX),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::assign_str_2(
                        MapStringBasicStringConst::index_move_string(&raw mut (*ret).values, t.live()),
                        c"false".as_ptr(),
                    );
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_t(t.p(), arg, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::assign_str_2(
                        MapStringBasicStringConst::index_move_string(&raw mut (*ret).values, t.live()),
                        c"true".as_ptr(),
                    );
                }
            }
        }
        core::mem::forget(_flags);
    }

    pub unsafe fn has(this: *const Self, mut name: basic_string_view<i8, CharTraitsI8>) -> bool {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        ne_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(
            MapStringBasicStringConst::find_const_less::<basic_string_view<i8, CharTraitsI8>>(
                &raw const (*this).values,
                &raw const name,
            ),
            MapStringBasicStringConst::end_const_4(&raw const (*this).values),
        )
    }

    pub unsafe fn get_string(
        ret: *mut basic_string<i8>,
        this: *const Self,
        mut name: basic_string_view<i8, CharTraitsI8>,
        default_value: *mut basic_string<i8>,
    ) {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringBasicStringConst::find_const_less::<basic_string_view<i8, CharTraitsI8>>(
            &raw const (*this).values,
            &raw const name,
        );
        if eq_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(it, MapStringBasicStringConst::end_const_4(&raw const (*this).values))
        {
            <basic_string<i8>>::construct_move(ret, default_value);
            return;
        }
        <basic_string<i8>>::construct_copy(
            ret,
            &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(
                &raw const it,
            ))
            .second,
        );
    }

    pub unsafe fn get_int(
        this: *const Self,
        mut name: basic_string_view<i8, CharTraitsI8>,
        default_value: isize,
    ) -> isize {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringBasicStringConst::find_const_less::<basic_string_view<i8, CharTraitsI8>>(
            &raw const (*this).values,
            &raw const name,
        );
        if eq_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(it, MapStringBasicStringConst::end_const_4(&raw const (*this).values))
        {
            return default_value;
        }
        let mut value: isize = 0;
        if !parse_int64(
            <basic_string<i8>>::to_string_view(
                &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(
                    &raw const it,
                ))
                .second,
            ),
            &raw mut value,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                fatal(c"Flag --%s expects an integer, got '%s'".as_ptr(), rt::va!(<basic_string<i8>>::c_str({
                    <basic_string<i8>>::construct_with_t(t.p(), name, rt::zeroed!(allocator<i8>));
                    t.live()
                }), <basic_string<i8>>::c_str(&raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(&raw const it)).second)))
            }
        }
        value
    }

    pub unsafe fn get_double(
        this: *const Self,
        mut name: basic_string_view<i8, CharTraitsI8>,
        default_value: f64,
    ) -> f64 {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringBasicStringConst::find_const_less::<basic_string_view<i8, CharTraitsI8>>(
            &raw const (*this).values,
            &raw const name,
        );
        if eq_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(it, MapStringBasicStringConst::end_const_4(&raw const (*this).values))
        {
            return default_value;
        }
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        let value = strtod(
            <basic_string<i8>>::c_str(
                &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(
                    &raw const it,
                ))
                .second,
            ),
            &raw mut end,
        );
        if end.is_null()
            || *end != 0
            || <basic_string<i8>>::empty(
                &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(
                    &raw const it,
                ))
                .second,
            )
        {
            {
                rt::temp!(t, basic_string<i8>);
                fatal(c"Flag --%s expects a number, got '%s'".as_ptr(), rt::va!(<basic_string<i8>>::c_str({
                    <basic_string<i8>>::construct_with_t(t.p(), name, rt::zeroed!(allocator<i8>));
                    t.live()
                }), <basic_string<i8>>::c_str(&raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(&raw const it)).second)))
            }
        }
        value
    }

    pub unsafe fn get_bool(
        this: *const Self,
        mut name: basic_string_view<i8, CharTraitsI8>,
        default_value: bool,
    ) -> bool {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringBasicStringConst::find_const_less::<basic_string_view<i8, CharTraitsI8>>(
            &raw const (*this).values,
            &raw const name,
        );
        if eq_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(it, MapStringBasicStringConst::end_const_4(&raw const (*this).values))
        {
            return default_value;
        }
        let v = &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(
            &raw const it,
        ))
        .second;
        if eq_str(v, c"true".as_ptr())
            || eq_str(v, c"1".as_ptr())
            || eq_str(v, c"yes".as_ptr())
            || eq_str(v, c"on".as_ptr())
        {
            return true;
        }
        if eq_str(v, c"false".as_ptr())
            || eq_str(v, c"0".as_ptr())
            || eq_str(v, c"no".as_ptr())
            || eq_str(v, c"off".as_ptr())
        {
            return false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            fatal(
                c"Flag --%s expects a boolean, got '%s'".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str({
                        <basic_string<i8>>::construct_with_t(t.p(), name, rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    <basic_string<i8>>::c_str(v)
                ),
            )
        }
    }

    /// Splits a flag value on `separator`, dropping empty pieces.
    pub unsafe fn get_list(
        ret: *mut VectorStringAllocator,
        this: *const Self,
        name: basic_string_view<i8, CharTraitsI8>,
        separator: i8,
    ) {
        *ret = VectorStringAllocator::new();
        let _result = rt::guard(ret);
        rt::local!(value, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            Self::get_string(value, this, name, t.live());
        }
        let _value = rt::guard(value);
        let mut start: usize = 0;
        while start <= <basic_string<i8>>::size(value) {
            let mut end = <basic_string<i8>>::find_2(value, separator, start);
            if end == usize::MAX {
                end = <basic_string<i8>>::size(value);
            }
            if end > start {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::substr(t.p(), value, start, end.wrapping_sub(start));
                    VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
                }
            }
            start = end.wrapping_add(1);
        }
        core::mem::forget(_result);
    }

    /// Flags that were given but never queried through one of the getters.
    pub unsafe fn unused_flags(ret: *mut VectorStringAllocator, this: *const Self) {
        *ret = VectorStringAllocator::new();
        let _unused = rt::guard(ret);
        let mut begin = MapStringBasicStringConst::begin_const_string(&raw const (*this).values);
        let end = MapStringBasicStringConst::end_const_4(&raw const (*this).values);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(begin, end)
        {
            let parts =
                __map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::deref(&raw const begin);
            let name = &raw const (*parts).first;
            if tree::eq_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                SetStringVoid::find::<TreeNodeI8CharTraitsString, (), ()>(
                    &raw mut (*(this as *mut Self)).queried,
                    name,
                ),
                SetStringVoid::end(&raw mut (*(this as *mut Self)).queried),
            ) {
                VectorStringAllocator::push_back_string_basic_string_2(ret, name);
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::inc(&raw mut begin);
        }
        core::mem::forget(_unused);
    }

    /// Human readable rendering of all flags (for logs and event files).
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _result = rt::guard(ret);
        let mut begin = MapStringBasicStringConst::begin_const_string(&raw const (*this).values);
        let end = MapStringBasicStringConst::end_const_4(&raw const (*this).values);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(begin, end)
        {
            let parts =
                __map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::deref(&raw const begin);
            let name = &raw const (*parts).first;
            let value = &raw const (*parts).second;
            if !<basic_string<i8>>::empty(ret) {
                <basic_string<i8>>::add_assign_i8(ret, b' ' as i8);
            }
            <basic_string<i8>>::add_assign_2(ret, c"--".as_ptr());
            <basic_string<i8>>::add_assign(ret, name);
            <basic_string<i8>>::add_assign_i8(ret, b'=' as i8);
            <basic_string<i8>>::add_assign(ret, value);
            __map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::inc(&raw mut begin);
        }
        for p in rt::each(
            VectorStringAllocator::begin_const(&raw const (*this).positional).__i,
            VectorStringAllocator::end_const(&raw const (*this).positional).__i,
        ) {
            if !<basic_string<i8>>::empty(ret) {
                <basic_string<i8>>::add_assign_i8(ret, b' ' as i8);
            }
            <basic_string<i8>>::add_assign(ret, p);
        }
        core::mem::forget(_result);
    }
}
