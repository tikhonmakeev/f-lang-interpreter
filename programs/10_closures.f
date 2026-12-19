// funcs as values  lambda makes a function without name
((lambda (x) (times x x)) 9)  // call it right away: 81
(setq double (lambda (x) (times x 2)))  // store it
(double 21)  // 42

// closure: the returned lambda remembers n.
(func makeAdder (n) (lambda (x) (plus x n)))
(setq add10 (makeAdder 10))
(add10 5)     // 5 + 10 = 15
