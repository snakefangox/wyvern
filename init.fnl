(fn on-key [key] (trace-info key))

(listen-for "key" on-key)

(fn on-key-reg [key] (listen-for "key" on-key))
(listen-for "key" on-key-reg)
