// Copyright 1999-2005 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/util/strutil.cc

use crate::lib::string::string;

pub unsafe fn PrefixSuccessor(prefix: *mut string) {
    // We can increment the last character in the string and be done
    // unless that character is 255, in which case we have to erase the
    // last character and increment the previous character, unless that
    // is 255, etc. If the string is empty or consists entirely of
    // 255's, we just return the empty string.
    while !string::__Cr_empty_const_672c8(prefix) {
        let c = string::back(prefix);
        if *c == -1 {
            // char literal avoids signed/unsigned.
            string::pop_back(prefix);
        } else {
            *c = (*c).wrapping_add(1);
            break;
        }
    }
}
