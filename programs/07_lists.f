// lists: the quote sign ' keeps a list as data instead of calculating and running
(setq nums '(10 20 30))  // (10 20 30)
(head nums)  // first element: 10
(tail nums)  // everything except the first: (20 30)
(cons 5 nums)  // add 5 to the front: (5 10 20 30)

// list can be runed by `eveal`
(setq expr '(plus 2 3))  // just raw data: (plus 2 3)
(eval expr)  // run it: 5
