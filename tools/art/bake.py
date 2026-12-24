import atlas
import heroes
import house
import items
import login
import monsters
import world

if __name__ == "__main__":
    for part in (heroes, monsters, items, world, house, login):
        part.bake()
    print(atlas.write_table())
