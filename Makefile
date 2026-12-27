COMPOSE ?= docker compose

.PHONY: neo4j-up neo4j-test neo4j-down cassandra-up cassandra-test cassandra-down down

neo4j-up:
	cd 01-neo4j && $(COMPOSE) up -d --build
neo4j-test:
	cd 01-neo4j && ./test.sh
neo4j-down:
	cd 01-neo4j && $(COMPOSE) down -v

cassandra-up:
	cd 02-cassandra && $(COMPOSE) up -d --build
cassandra-test:
	cd 02-cassandra && ./test.sh
cassandra-down:
	cd 02-cassandra && $(COMPOSE) down -v

down: neo4j-down cassandra-down
