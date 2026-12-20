// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerCheckedNode};
use crate::src::objects::objects::Object;
use crate::src::objects::transitions::TransitionArray;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl CodeAssembler {
    #[inline]
    pub unsafe fn parameter_transition_array(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<TransitionArray> {
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_transition_array_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }
}
