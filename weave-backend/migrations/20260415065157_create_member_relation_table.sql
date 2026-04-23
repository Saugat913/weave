CREATE TABLE IF NOT EXISTS member(
    user_id UUID NOT NULL,
    network_id UUID NOT NULL,

    PRIMARY KEY (user_id,network_id),

    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (network_id) REFERENCES network(id) ON  DELETE CASCADE
);