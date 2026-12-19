// types predicates (bool calc) answer
(isint 42)  // true
(isreal 42)  // false, 42 is an integer
(isreal 3.14)  // true
(isbool false)  // true
(isnull null)  // true
(isatom 'hello)  // true: 'hello is the name itself not  value
(islist '(1 2 3))  // true
