// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerCheckedNode};
use crate::src::objects::objects::Object;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl CodeAssemblerCheckedNode<Object, false> {
    #[inline]
    pub unsafe fn to_swiss_name_dictionary_t_node(this: *mut Self) -> TNode<SwissNameDictionary> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn parameter_swiss_name_dictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<SwissNameDictionary> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_swiss_name_dictionary_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }
}
