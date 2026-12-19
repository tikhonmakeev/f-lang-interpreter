// logic comparisons give true or false
(equal 2 2)  // true
(nonequal 2 3)  // true
(and true false)  // false
(or true false)  // true
(xor true true)   // false
(not false)  // true

// x between 1 and 10?
(func inRange (x) (and (greatereq x 1) (lesseq x 10)))
(inRange 5)   // true
(inRange 15)   // false
