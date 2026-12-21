//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::imports::getloc;
use crate::lib::bitset::{__bitset_1, bitset};
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::ostreambuf_iterator;
use crate::lib::locale_dir::{locale, num_put, use_facet_ctype, use_facet_num_put};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::ostream::{basic_ostream_sentry, ostream, print_str, print_string};
use crate::lib::string::string;
use crate::src::compiler::heap_refs::{
    ContextRef, FeedbackCellRef, FeedbackVectorRef, FunctionTemplateInfoRef, JSObjectRef, MapRef, NameRef,
    PropertyCellRef, SharedFunctionInfoRef, StringRef, print_object_ref,
};
use crate::src::copies::lib::type_traits::__to_unsigned_like;
use crate::src::objects::objects::print_object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::utils::ostreams::StdoutStream;
use rt::{Place as _, Ptr, Text as _};

impl ostream {
    #[inline]
    pub unsafe fn __put_num_integer_promote_i16(&self, __value: i16) -> Ptr<Self> {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
        if s.to_bool() {
            let flags = rt::virtual_base::<Self, ios_base>(self.p(), -3).flags() & ios_base::BASEFIELD;
            let facet: Ptr<num_put> = {
                rt::temp!(t, locale);
                getloc(t.p().raw(), rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
                use_facet_num_put(t.live())
            };
            if facet
                .put_isize(
                    ostreambuf_iterator::new(self.p()),
                    rt::virtual_base::<Self, ios_base>(self.p(), -3),
                    rt::virtual_base::<Self, ios>(self.p(), -3).fill(),
                    if flags == ios_base::OCT || flags == ios_base::HEX {
                        __to_unsigned_like(__value) as isize
                    } else {
                        __value as isize
                    },
                )
                .failed()
            {
                rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_u16(&self, __value: u16) -> Ptr<Self> {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
        if s.to_bool() {
            let flags = rt::virtual_base::<Self, ios_base>(self.p(), -3).flags() & ios_base::BASEFIELD;
            let facet: Ptr<num_put> = {
                rt::temp!(t, locale);
                getloc(t.p().raw(), rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
                use_facet_num_put(t.live())
            };
            if facet
                .put_usize(
                    ostreambuf_iterator::new(self.p()),
                    rt::virtual_base::<Self, ios_base>(self.p(), -3),
                    rt::virtual_base::<Self, ios>(self.p(), -3).fill(),
                    if flags == ios_base::OCT || flags == ios_base::HEX { __value as usize } else { __value as usize },
                )
                .failed()
            {
                rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
            }
        }
        self.p()
    }

    pub unsafe fn shl_i16(&self, __n: i16) -> Ptr<Self> { self.__put_num_integer_promote_i16(__n) }

    pub unsafe fn shl_u16(&self, __n: u16) -> Ptr<Self> { self.__put_num_integer_promote_u16(__n) }

    pub unsafe fn shl_f32(&self, __n: f32) -> Ptr<Self> { self.shl_f64(__n as f64) }

    /// 27.7.2.7 Unformatted output:
    pub unsafe fn put(&self, __c: i8) -> Ptr<Self> {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
        if s.to_bool() {
            let o = ostreambuf_iterator::new(self.p());
            o.deref().assign(__c);
            if o.failed() {
                rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT);
            }
        }
        self.p()
    }

    pub unsafe fn write(&self, __s: Ptr<i8>, __n: isize) -> Ptr<Self> {
        rt::scoped!(basic_ostream_sentry, sen = basic_ostream_sentry::new(self.p()));
        if sen.to_bool() && __n != 0 {
            if rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().sputn(__s, __n) != __n {
                rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT);
            }
        }
        self.p()
    }
}

#[inline]
pub unsafe fn endl(__os: Ptr<ostream>) -> Ptr<ostream> {
    __os.put(rt::virtual_base::<ostream, ios>(__os, -3).widen(b'\n' as i8));
    __os.flush();
    __os
}

pub unsafe fn endl_plain(p0: *mut ostream) -> *mut ostream { endl(Ptr::new(p0)).raw() }

pub unsafe fn shl_string_2(__os: Ptr<StdoutStream>, __x: Ptr<string>) -> Ptr<StdoutStream> {
    print_string(__os.cast(), __x);
    __os
}

pub unsafe fn shl_heap_object(__os: Ptr<StdoutStream>, __x: TaggedHeapObject) -> Ptr<StdoutStream> {
    print_object(__os.cast(), TaggedObject::from_tagged_impl(__x.base));
    __os
}

pub unsafe fn shl_string(__os: Ptr<StdoutStream>, __x: Tagged<String>) -> Ptr<StdoutStream> {
    print_object(__os.cast(), TaggedObject::from_tagged_impl(__x.base.base));
    __os
}

pub unsafe fn shl_context_ref(__os: Ptr<StdoutStream>, __x: ContextRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_feedback_cell_ref(__os: Ptr<StdoutStream>, __x: FeedbackCellRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_feedback_vector_ref(__os: Ptr<StdoutStream>, __x: FeedbackVectorRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_function_template_info_ref(
    __os: Ptr<StdoutStream>,
    __x: FunctionTemplateInfoRef,
) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_js_object_ref(__os: Ptr<StdoutStream>, __x: JSObjectRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base.base);
    __os
}

pub unsafe fn shl_map_ref(__os: Ptr<StdoutStream>, __x: MapRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_name_ref(__os: Ptr<StdoutStream>, __x: NameRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_property_cell_ref(__os: Ptr<StdoutStream>, __x: PropertyCellRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_shared_function_info_ref(__os: Ptr<StdoutStream>, __x: SharedFunctionInfoRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base);
    __os
}

pub unsafe fn shl_string_ref(__os: Ptr<StdoutStream>, __x: StringRef) -> Ptr<StdoutStream> {
    print_object_ref(__os.cast(), __x.base.base.base);
    __os
}

#[inline]
pub unsafe fn print_i8(__os: Ptr<ostream>, __p: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>) -> Ptr<ostream> {
    print_str(__os, __p.get())
}

pub unsafe fn print_bitset(__os: Ptr<ostream>, __x: Ptr<bitset<8, __bitset_1<8>>>) -> Ptr<ostream> {
    rt::temp!(t, locale);
    rt::temp!(t_2, locale);
    rt::object!(
        string,
        t_3 = __x.to_string_2(
            use_facet_ctype({
                getloc(t.p().raw(), rt::virtual_base::<ostream, ios_base>(__os, -3).raw());
                t.live()
            })
            .widen(b'0' as i8),
            use_facet_ctype({
                getloc(t_2.p().raw(), rt::virtual_base::<ostream, ios_base>(__os, -3).raw());
                t_2.live()
            })
            .widen(b'1' as i8)
        )
    );
    print_string(__os, t_3)
}
