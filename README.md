# Smart Pantry
A 


# Dependencies


You will need PostreSQL
```
sudo apt update
sudo apt install postgresql postgresql-contrib
```
You'll need to start the PostreSQL service and create a database

# Setup
1. You'll need to start the PostreSQL service and create a database

```
sudo service postgresql start
```
2. You'll need to log in as a postgres admin user 
```
sudo -u postgres psql
```

3. Then create the user and assign it a 
```
CREATE DATABASE smart_pantry;
CREATE USER smart_pantry_admin WITH PASSWORD 'PASSWORD';
GRANT ALL PRIVILEGES ON DATABASE smart_pantry TO smart_pantry_admin;
```

4. Install the tools to create tables
```
cargo install sqlx-cli --version 0.8.6 --no-default-features --features rustls,postgres
```
5. Run the following to create tables and database
```
sqlx database create
sqlx migrate run
```

